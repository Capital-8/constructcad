//! Pipes laid at a cover depth under a terrain (issue #691).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, ElementKind, MepSegment};
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// A terrain 20 × 10 m with a ridge `top` high along x = 10.
fn ridge(s: &mut Session, top: f64) -> u64 {
    let points = json!([[0, 0, 0], [0, 10, 0], [10, 0, top], [10, 10, top], [20, 0, 0], [20, 10, 0]]);
    let boundary = json!([[0, 0], [10, 0], [20, 0], [20, 10], [10, 10], [0, 10]]);
    id(&run(s, "topography_create", json!({"points": points, "boundary": boundary})))
}

/// The pipes of the project along X, and the radius of the first.
fn pipes(s: &Session) -> (Vec<(u64, MepSegment)>, f64) {
    let p = s.project();
    let mut out: Vec<(u64, MepSegment)> = Vec::new();
    let mut radius = 0.0;
    for e in p.elements.values() {
        if let ElementKind::Pipe(seg) = &e.kind {
            radius = p.element_type(e.type_id).unwrap().diameter().unwrap() / 2.0;
            out.push((e.id.0, seg.clone()));
        }
    }
    out.sort_by(|a, b| a.1.start.x.total_cmp(&b.1.start.x));
    (out, radius)
}

/// The top of each pipe at its ends.
fn tops(s: &Session) -> Vec<[f64; 2]> {
    let (all, r) = pipes(s);
    all.iter().map(|(_, p)| [p.start_offset + r, p.end_offset + r]).collect()
}

fn near(got: &[[f64; 2]], want: &[[f64; 2]]) {
    let same =
        got.len() == want.len() && got.iter().flatten().zip(want.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(same, "{got:?} instead of {want:?}");
}

#[test]
fn a_buried_pipe_is_split_at_the_ridge_and_follows_the_ground() {
    let mut s = Session::default();
    let terrain = ridge(&mut s, 2.0);
    let pipe = id(&run(&mut s, "pipe_create", json!({"start": [5, 5], "end": [15, 5]})));
    run(&mut s, "pipe_bury", json!({"pipes": [pipe], "cover": 0.6}));
    // 1 m of ground at both ends, 2 m at the ridge.
    near(&tops(&s), &[[0.4, 1.4], [1.4, 0.4]]);
    assert_eq!(pipes(&s).0[0].0, pipe, "the pipe itself keeps the first piece");
    // The ridge raised: the pipes go with it, in the same undo step.
    let points = json!([{"index": 2, "z": 3}, {"index": 3, "z": 3}]);
    run(&mut s, "topography_points_set", json!({"id": terrain, "set": points}));
    near(&tops(&s), &[[0.9, 2.4], [2.4, 0.9]]);
    run(&mut s, "undo", json!({}));
    near(&tops(&s), &[[0.4, 1.4], [1.4, 0.4]]);
    // An end moved is laid at its new place.
    run(&mut s, "element_set", json!({"id": pipe, "params": {"start": [0, 5]}}));
    near(&tops(&s), &[[-0.6, 1.4], [1.4, 0.4]]);
    // Elevations given by hand are kept, and the ground no longer moves the pipe.
    run(&mut s, "element_set", json!({"id": pipe, "params": {"start_offset": -2}}));
    assert!(pipes(&s).0[0].1.buried.is_none());
    assert!(pipes(&s).0[1].1.buried.is_some());
    // Without its terrain it stays where it was.
    let before = tops(&s);
    run(&mut s, "elements_delete", json!({"ids": [terrain]}));
    near(&tops(&s), &before);
    assert!(pipes(&s).0.iter().all(|p| p.1.buried.is_none()));
}

#[test]
fn a_drain_never_rises_along_its_flow() {
    let mut s = Session::default();
    ridge(&mut s, 2.0);
    let a = id(&run(&mut s, "pipe_create", json!({"start": [2, 5], "end": [12, 5]})));
    let b = id(&run(&mut s, "pipe_create", json!({"start": [12, 5], "end": [18, 5]})));
    run(&mut s, "pipe_bury", json!({"pipes": [a, b], "cover": 0.5, "min_slope": 1}));
    // From −0.1 m it falls 1 % under the ridge, until the ground is lower than that.
    let t = tops(&s);
    assert!((t[0][0] + 0.1).abs() < 1e-6, "{t:?}");
    assert!(t.iter().all(|p| p[1] <= p[0] - 1e-9), "{t:?}");
    assert!(t.windows(2).all(|w| (w[0][1] - w[1][0]).abs() < 1e-6), "joined end to end: {t:?}");
    assert!((t.last().unwrap()[1] + 0.26).abs() < 1e-6, "{t:?}");
    // The first pipe begun lower takes down all that goes on from it.
    run(&mut s, "element_set", json!({"id": a, "params": {"start": [1, 5]}}));
    near(&tops(&s), &[[-0.3, -0.39], [-0.39, -0.41], [-0.41, -0.47]]);
    // Laid once more, the pipes stay where they are.
    run(&mut s, "element_set", json!({"id": b, "params": {"end": [18, 5]}}));
    near(&tops(&s), &[[-0.3, -0.39], [-0.39, -0.41], [-0.41, -0.47]]);
}

#[test]
fn the_valves_go_to_the_piece_they_are_on() {
    let mut s = Session::default();
    ridge(&mut s, 2.0);
    let pipe = id(&run(&mut s, "pipe_create", json!({"start": [5, 5], "end": [15, 5]})));
    let valve = id(&run(&mut s, "valve_place", json!({"pipe": pipe, "distance": 8})));
    run(&mut s, "pipe_bury", json!({"pipes": [pipe], "cover": 0.6}));
    let (all, _) = pipes(&s);
    let Some(ElementKind::Valve(v)) = s.project().element(ElementId(valve)).map(|e| &e.kind) else { panic!() };
    assert_eq!(v.host.0, all[1].0);
    assert!((v.fraction(&all[1].1) - 0.6).abs() < 1e-6, "3 m into the 5 m of the second piece");
}

#[test]
fn what_cannot_be_buried_is_refused() {
    let mut s = Session::default();
    let pipe = id(&run(&mut s, "pipe_create", json!({"start": [5, 5], "end": [25, 5]})));
    let bury = |s: &mut Session, args: Value| s.execute("pipe_bury", args);
    assert!(bury(&mut s, json!({"pipes": [pipe], "cover": 0.6})).is_err(), "no terrain");
    let terrain = ridge(&mut s, 2.0);
    assert!(bury(&mut s, json!({"pipes": [pipe], "cover": 0.6, "terrain": terrain})).is_err(), "runs off it");
    assert!(bury(&mut s, json!({"pipes": [pipe]})).is_err(), "no cover");
    let riser = id(&run(&mut s, "pipe_create", json!({"start": [5, 5], "offset": 0, "end_offset": 1})));
    assert!(bury(&mut s, json!({"pipes": [riser], "cover": 0.6})).is_err());
    assert!(bury(&mut s, json!({"pipes": [terrain], "cover": 0.6})).is_err());
}
