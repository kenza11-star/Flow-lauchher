use std::collections::{HashMap, HashSet};

pub const DAYS: usize = 7;

const EV_RESUMED: i32 = 1;
const EV_PAUSED: i32 = 2;
const EV_SCREEN_OFF: i32 = 16;
const EV_KEYGUARD_SHOWN: i32 = 17;
const EV_STOPPED: i32 = 23;
const EV_SHUTDOWN: i32 = 26;
const MAX_SEGMENT: i64 = 12 * 3_600_000;
const REOPEN_GAP: i64 = 2000;

#[derive(Clone, Copy)]
pub struct Event {
    pub kind: i32,
    pub time: i64,
    pub pkg: usize,
    pub class: i32,
}

pub struct Window {
    pub bounds: [i64; DAYS + 1],
    /// Bit i set: hari ke-i harus dihitung.
    pub need: u32,
    pub from: i64,
    pub now: i64,
}

#[derive(Debug, PartialEq)]
pub struct Totals {
    pub duration: Vec<[i64; DAYS]>,
    pub opens: Vec<[i64; DAYS]>,
}

struct Open {
    start: i64,
    classes: HashSet<i32>,
}

struct State<'a> {
    window: &'a Window,
    countable: &'a [bool],
    totals: Totals,
    open: HashMap<usize, Open>,
}

impl State<'_> {
    fn countable(&self, pkg: usize) -> bool {
        self.countable.get(pkg).copied().unwrap_or(false)
    }

    fn needed(&self, day: usize) -> bool {
        self.window.need & (1 << day) != 0
    }

    fn add(&mut self, pkg: usize, start: i64, end: i64) {
        let end = end.min(start.saturating_add(MAX_SEGMENT)).min(self.window.now);
        let start = start.max(self.window.from);
        if end <= start || !self.countable(pkg) {
            return;
        }
        for day in 0..DAYS {
            let low = start.max(self.window.bounds[day]);
            let high = end.min(self.window.bounds[day + 1]);
            if high > low && self.needed(day) {
                self.totals.duration[pkg][day] += high - low;
            }
        }
    }

    fn close_all(&mut self, time: i64, except: Option<usize>) {
        let closing: Vec<(usize, i64)> = self
            .open
            .iter()
            .filter(|(pkg, _)| Some(**pkg) != except)
            .map(|(pkg, open)| (*pkg, open.start))
            .collect();
        for (pkg, start) in closing {
            self.add(pkg, start, time);
            self.open.remove(&pkg);
        }
    }

    fn count_open(&mut self, pkg: usize, time: i64) {
        if time < self.window.from || !self.countable(pkg) {
            return;
        }
        for day in 0..DAYS {
            if time >= self.window.bounds[day]
                && time < self.window.bounds[day + 1]
                && self.needed(day)
            {
                self.totals.opens[pkg][day] += 1;
            }
        }
    }
}

pub fn aggregate(events: &[Event], countable: &[bool], window: &Window) -> Totals {
    let mut state = State {
        window,
        countable,
        totals: Totals {
            duration: vec![[0; DAYS]; countable.len()],
            opens: vec![[0; DAYS]; countable.len()],
        },
        open: HashMap::new(),
    };
    let mut last: Option<(usize, i64)> = None;

    for event in events.iter().filter(|e| e.pkg < countable.len()) {
        let Event { kind, time, pkg, class } = *event;
        match kind {
            EV_RESUMED => {
                state.close_all(time, Some(pkg));
                let again = matches!(last, Some((p, end)) if p == pkg && time - end < REOPEN_GAP);
                last = None;
                let idle = state.open.get(&pkg).map_or(true, |o| o.classes.is_empty());
                if !again && idle {
                    state.count_open(pkg, time);
                }
                let open = state.open.entry(pkg).or_insert_with(|| Open {
                    start: time,
                    classes: HashSet::new(),
                });
                if open.classes.is_empty() {
                    open.start = time;
                }
                open.classes.insert(class);
            }
            EV_PAUSED | EV_STOPPED => {
                let finished = state.open.get_mut(&pkg).and_then(|o| {
                    (o.classes.remove(&class) && o.classes.is_empty()).then_some(o.start)
                });
                if let Some(start) = finished {
                    state.add(pkg, start, time);
                    state.open.remove(&pkg);
                    last = Some((pkg, time));
                }
            }
            EV_SCREEN_OFF | EV_KEYGUARD_SHOWN | EV_SHUTDOWN => {
                state.close_all(time, None);
                last = None;
            }
            _ => {}
        }
    }
    state.close_all(window.now, None);
    state.totals
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400_000;

    fn window() -> Window {
        let mut bounds = [0; DAYS + 1];
        for (i, b) in bounds.iter_mut().enumerate() {
            *b = i as i64 * DAY;
        }
        Window { bounds, need: 0x7f, from: 0, now: 7 * DAY }
    }

    fn ev(kind: i32, time: i64, pkg: usize, class: i32) -> Event {
        Event { kind, time, pkg, class }
    }

    #[test]
    fn splits_session_across_midnight() {
        let t = aggregate(
            &[ev(1, DAY - 1000, 0, 0), ev(2, DAY + 2000, 0, 0)],
            &[true],
            &window(),
        );
        assert_eq!(&t.duration[0][..2], &[1000, 2000]);
        assert_eq!(&t.opens[0][..2], &[1, 0]);
    }

    #[test]
    fn switching_app_closes_previous() {
        let t = aggregate(
            &[ev(1, 0, 0, 0), ev(1, 5000, 1, 0), ev(16, 8000, 1, 0)],
            &[true, true],
            &window(),
        );
        assert_eq!(t.duration[0][0], 5000);
        assert_eq!(t.duration[1][0], 3000);
    }

    #[test]
    fn quick_activity_change_is_one_open() {
        let t = aggregate(
            &[ev(1, 0, 0, 0), ev(2, 1000, 0, 0), ev(1, 1500, 0, 1), ev(23, 4000, 0, 1)],
            &[true],
            &window(),
        );
        assert_eq!(t.opens[0][0], 1);
        assert_eq!(t.duration[0][0], 3500);
    }

    #[test]
    fn caps_session_and_skips_uncountable_and_unneeded() {
        let mut w = window();
        let t = aggregate(&[ev(1, 0, 0, 0)], &[true], &w);
        assert_eq!(t.duration[0][0], MAX_SEGMENT);
        let t = aggregate(&[ev(1, 0, 0, 0), ev(2, 5000, 0, 0)], &[false], &w);
        assert_eq!((t.duration[0][0], t.opens[0][0]), (0, 0));
        w.need = 0b10;
        let t = aggregate(&[ev(1, 0, 0, 0), ev(2, 5000, 0, 0)], &[true], &w);
        assert_eq!((t.duration[0][0], t.opens[0][0]), (0, 0));
    }

    #[test]
    fn ignores_out_of_range_package() {
        let t = aggregate(&[ev(1, 0, 9, 0)], &[true], &window());
        assert_eq!(t.duration[0], [0; DAYS]);
    }
}
