pub struct Grid<'a> {
    /// Kelipatan 4: x, y, lebar, tinggi.
    pub rects: &'a [i32],
    pub cols: i32,
    pub rows: i32,
}

impl Grid<'_> {
    pub fn is_free(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        if x < 0 || y < 0 || x.saturating_add(w) > self.cols || y.saturating_add(h) > self.rows {
            return false;
        }
        !self
            .rects
            .chunks_exact(4)
            .any(|r| x < r[0] + r[2] && x + w > r[0] && y < r[1] + r[3] && y + h > r[1])
    }

    pub fn find_spot(&self, w: i32, h: i32, near_x: i32, near_y: i32, step: i32) -> Option<(i32, i32)> {
        let step = usize::try_from(step).ok().filter(|s| *s > 0)?;
        let mut best: Option<(i32, i32, i32)> = None;
        for y in (0..=self.rows.saturating_sub(h)).step_by(step) {
            for x in (0..=self.cols.saturating_sub(w)).step_by(step) {
                if !self.is_free(x, y, w, h) {
                    continue;
                }
                let (dx, dy) = (x.saturating_sub(near_x), y.saturating_sub(near_y));
                let d = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
                if best.map_or(true, |b| d < b.0) {
                    best = Some((d, x, y));
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_overlap_and_out_of_bounds() {
        let g = Grid { rects: &[0, 0, 2, 2], cols: 8, rows: 12 };
        assert!(!g.is_free(1, 1, 2, 2));
        assert!(g.is_free(2, 0, 2, 2));
        assert!(!g.is_free(7, 0, 2, 2));
        assert!(!g.is_free(-1, 0, 2, 2));
    }

    #[test]
    fn finds_nearest_and_reports_full() {
        let g = Grid { rects: &[0, 0, 2, 2], cols: 8, rows: 12 };
        assert_eq!(g.find_spot(2, 2, 0, 0, 2), Some((2, 0)));
        let full = Grid { rects: &[0, 0, 8, 12], cols: 8, rows: 12 };
        assert_eq!(full.find_spot(1, 1, 0, 0, 1), None);
        assert_eq!(g.find_spot(9, 1, 0, 0, 1), None);
    }
}
