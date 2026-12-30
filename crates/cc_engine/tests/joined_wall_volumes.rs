//! Issue 805: a wall joined to an element that cuts it loses the volume they
//! share, wherever they stand in the project and whichever of its ends the
//! element covers, and its layers lose it too.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// The volume of `wall` and the sum of its layers'.
fn volumes(s: &mut Session, wall: u64) -> (f64, f64) {
    let d = run(s, "element_get", json!({"id": wall}))["derived"].clone();
    let layers = d["layers"].as_array().unwrap().iter().map(|l| l["volume"].as_f64().unwrap()).sum();
    (d["volume"].as_f64().unwrap(), layers)
}

/// The volume `wall` loses when `cutter` is joined to it; its layers must add up before and after.
fn removed(s: &mut Session, wall: u64, cutter: u64) -> f64 {
    let (before, layers) = volumes(s, wall);
    assert!((before - layers).abs() < 1e-6, "{before} {layers}");
    run(s, "geometry_join", json!({"first": cutter, "second": wall}));
    let (after, layers) = volumes(s, wall);
    assert!((after - layers).abs() < 1e-6, "the layers add up to {layers}, the wall to {after}");
    run(s, "elements_delete", json!({"ids": [cutter, wall]}));
    before - after
}

fn wall(s: &mut Session, x: f64, end: [f64; 2], bulge: f64) -> u64 {
    let args = json!({"height": 3.0, "start": [x, 0.0], "end": [x + end[0], end[1]], "bulge": bulge});
    id(&run(s, "wall_create", args))
}

fn beam(s: &mut Session, start: [f64; 2], end: [f64; 2], bulge: f64) -> u64 {
    id(&run(s, "beam_create", json!({"top_offset": 2.0, "start": start, "end": end, "bulge": bulge})))
}

#[test]
fn a_join_takes_the_shared_volume_wherever_the_wall_is() {
    let mut s = Session::default();
    let mut found: Vec<Vec<f64>> = Vec::new();
    for x in [0.0, 5.0, 10.0, 100.0, -100.0] {
        let mut row = Vec::new();
        for at in [0.0, 4.0] {
            let w = wall(&mut s, x, [4.0, 0.0], 0.0);
            let half = s.geometry().walls[&cc_core::ElementId(w)].half;
            let c = id(&run(&mut s, "column_create", json!({"position": [x + at, 0.0], "height": 3.0})));
            let size = run(&mut s, "element_get", json!({"id": c}))["derived"]["volume"].as_f64().unwrap();
            // A square column centered on the end of the wall: half of it is
            // in the wall, or less when the wall is thinner than it.
            let side = (size / 3.0).sqrt();
            let shared = side / 2.0 * side.min(2.0 * half) * 3.0;
            let lost = removed(&mut s, w, c);
            assert!((lost - shared).abs() < 1e-6, "x {x}, column at {at}: {lost} instead of {shared}");
            row.push(lost);
        }
        // A beam past both ends of the wall, and one with the very ends of an arc wall.
        let w = wall(&mut s, x, [4.0, 0.0], 0.0);
        let same = beam(&mut s, [x, 0.0], [x + 4.0, 0.0], 0.0);
        let ends = removed(&mut s, w, same);
        let w = wall(&mut s, x, [4.0, 0.0], 0.0);
        let long = beam(&mut s, [x - 0.1, 0.0], [x + 4.1, 0.0], 0.0);
        let past = removed(&mut s, w, long);
        assert!((ends - past).abs() < 1e-6 && ends > 0.1, "x {x}: {ends} {past}");
        let bulge = std::f64::consts::FRAC_PI_8.tan();
        let w = wall(&mut s, x, [2.0, -2.0], bulge);
        let arc = beam(&mut s, [x, 0.0], [x + 2.0, -2.0], bulge);
        let curved = removed(&mut s, w, arc);
        // The same section along the arc's own length, pi, instead of 4 m.
        assert!((curved - ends * std::f64::consts::PI / 4.0).abs() < 2e-3, "x {x}: {curved} for {ends}");
        row.extend([ends, past, curved]);
        found.push(row);
    }
    for row in &found {
        assert!(row.iter().zip(&found[0]).all(|(a, b)| (a - b).abs() < 1e-6), "{found:?}");
    }
}
