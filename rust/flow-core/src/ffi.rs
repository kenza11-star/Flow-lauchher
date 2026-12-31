use jni::objects::{JBooleanArray, JIntArray, JLongArray, JObject};
use jni::sys::{jboolean, jint, jlong, jlongArray};
use jni::JNIEnv;

use crate::grid::Grid;
use crate::screentime::{aggregate, Event, Window, DAYS};

fn ints(env: &mut JNIEnv, array: &JIntArray) -> jni::errors::Result<Vec<i32>> {
    let mut out = vec![0; env.get_array_length(array)? as usize];
    env.get_int_array_region(array, 0, &mut out)?;
    Ok(out)
}

fn longs(env: &mut JNIEnv, array: &JLongArray) -> jni::errors::Result<Vec<i64>> {
    let mut out = vec![0; env.get_array_length(array)? as usize];
    env.get_long_array_region(array, 0, &mut out)?;
    Ok(out)
}

/// Hasil: [durasi per paket x 7 hari][jumlah dibuka per paket x 7 hari]; null bila input tidak valid.
#[no_mangle]
pub extern "system" fn Java_app_timeflow_FlowCore_aggregate<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    kinds: JIntArray<'local>,
    times: JLongArray<'local>,
    pkgs: JIntArray<'local>,
    classes: JIntArray<'local>,
    countable: JBooleanArray<'local>,
    bounds: JLongArray<'local>,
    need: jint,
    from: jlong,
    now: jlong,
) -> jlongArray {
    let mut run = || -> jni::errors::Result<Option<jlongArray>> {
        let kinds = ints(&mut env, &kinds)?;
        let times = longs(&mut env, &times)?;
        let pkgs = ints(&mut env, &pkgs)?;
        let classes = ints(&mut env, &classes)?;
        let mut flags = vec![0u8; env.get_array_length(&countable)? as usize];
        env.get_boolean_array_region(&countable, 0, &mut flags)?;
        let Ok(bounds) = <[i64; DAYS + 1]>::try_from(longs(&mut env, &bounds)?) else {
            return Ok(None);
        };
        let n = kinds.len();
        if times.len() != n || pkgs.len() != n || classes.len() != n {
            return Ok(None);
        }
        let events: Vec<Event> = (0..n)
            .map(|i| Event {
                kind: kinds[i],
                time: times[i],
                pkg: pkgs[i] as usize,
                class: classes[i],
            })
            .collect();
        let flags: Vec<bool> = flags.iter().map(|&f| f != 0).collect();
        let window = Window { bounds, need: need as u32, from, now };
        let totals = aggregate(&events, &flags, &window);
        let flat: Vec<i64> = totals
            .duration
            .iter()
            .chain(totals.opens.iter())
            .flatten()
            .copied()
            .collect();
        let out = env.new_long_array(flat.len() as i32)?;
        env.set_long_array_region(&out, 0, &flat)?;
        Ok(Some(out.into_raw()))
    };
    run().ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_app_timeflow_FlowCore_cellFree<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    rects: JIntArray<'local>,
    cols: jint,
    rows: jint,
    x: jint,
    y: jint,
    w: jint,
    h: jint,
) -> jboolean {
    ints(&mut env, &rects).map_or(false, |rects| {
        Grid { rects: &rects, cols, rows }.is_free(x, y, w, h)
    }) as jboolean
}

#[no_mangle]
pub extern "system" fn Java_app_timeflow_FlowCore_findSpot<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    rects: JIntArray<'local>,
    cols: jint,
    rows: jint,
    w: jint,
    h: jint,
    x: jint,
    y: jint,
    step: jint,
) -> jint {
    ints(&mut env, &rects)
        .ok()
        .and_then(|rects| Grid { rects: &rects, cols, rows }.find_spot(w, h, x, y, step))
        .map_or(-1, |(x, y)| y * cols + x)
}
