//! Roof plans, the model seen from above (#730), and the view depth of
//! floor plans, what shows under their floor (#582).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ViewId;
use cc_engine::Session;
use cc_views::Prim;
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// What is left on paper of the lines of `element` in `view`, hidden parts gone.
fn seen(s: &mut Session, view: u64, element: u64) -> Vec<(DVec2, DVec2)> {
    let d = s.drawing(ViewId(view)).unwrap();
    let d = cc_views::linework::for_paper(&d).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { a, b, element: Some(e), .. } if e.0 == element => Some((*a, *b)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_roof_plan_hides_what_the_roof_covers() {
    let mut s = Session::default();
    let level = s.project().levels[0].id.0;
    let square = json!([[0, 0], [6, 0], [6, 6], [0, 6]]);
    let roof = id(&run(&mut s, "roof_create", json!({"boundary": square, "offset": 3.0, "overhang": 0.0})));
    // A beam under the roof, one over it (holding a tank), and one that runs out from under it.
    let beam = |s: &mut Session, y: f64, x1: f64, z: f64| {
        id(&run(s, "beam_create", json!({"start": [1, y], "end": [x1, y], "top_offset": z, "level": level})))
    };
    let under = beam(&mut s, 2.0, 5.0, 2.5);
    let over = beam(&mut s, 3.0, 5.0, 8.0);
    let out = beam(&mut s, 4.0, 9.0, 2.5);
    let plan = run(&mut s, "view_create", json!({"kind": "roof_plan", "level": level}));
    let view = id(&plan);
    assert_eq!(run(&mut s, "view_get", json!({"view": view}))["params"]["roof"], json!(true));

    assert!(!seen(&mut s, view, roof).is_empty());
    assert!(seen(&mut s, view, under).is_empty(), "{:?}", seen(&mut s, view, under));
    assert!(!seen(&mut s, view, over).is_empty());
    let part = seen(&mut s, view, out);
    assert!(!part.is_empty() && part.iter().all(|(a, b)| a.x > 5.99 && b.x > 5.99), "{part:?}");

    // An ordinary plan again; the choice is kept in the file, unwritten when off.
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    run(&mut s, "view_set", json!({"view": view, "params": {"roof": false}}));
    assert!(!cc_core::to_ron(s.project()).unwrap().contains("roof: true"));
}

#[test]
fn a_roof_plan_sees_down_to_its_view_depth() {
    let mut s = Session::default();
    let upper = id(&run(&mut s, "level_create", json!({"name": "Roof", "elevation": 6.0})));
    let ground = s.project().levels[0].id.0;
    let slab = |s: &mut Session, x: f64, level: u64| {
        let boundary = json!([[x, 0], [x + 2.0, 0], [x + 2.0, 2], [x, 2]]);
        id(&run(s, "floor_create", json!({"boundary": boundary, "level": level})))
    };
    let (terrace, yard) = (slab(&mut s, 0.0, upper), slab(&mut s, 5.0, ground));
    let view = id(&run(&mut s, "view_create", json!({"kind": "roof_plan", "level": upper})));
    assert!(!seen(&mut s, view, terrace).is_empty() && !seen(&mut s, view, yard).is_empty());
    run(&mut s, "view_set", json!({"view": view, "params": {"view_depth": 1.0}}));
    assert!(!seen(&mut s, view, terrace).is_empty() && seen(&mut s, view, yard).is_empty());
}

#[test]
fn a_floor_plan_shows_what_lies_within_its_view_depth() {
    let mut s = Session::default();
    let ground = s.project().levels[0].id.0;
    let upper = id(&run(&mut s, "level_create", json!({"name": "Upper", "elevation": 6.0})));
    let boundary = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
    let floor = id(&run(&mut s, "floor_create", json!({"boundary": boundary, "level": upper})));
    let roof = |s: &mut Session, (x0, x1): (f64, f64), offset: f64| {
        let boundary = json!([[x0, 1], [x1, 1], [x1, 3], [x0, 3]]);
        let args = json!({"boundary": boundary, "level": ground, "offset": offset, "overhang": 0.0});
        id(&run(s, "roof_create", args))
    };
    // A roof about a meter under the floor, from below it out to x = 8, and one much lower.
    let near = roof(&mut s, (2.0, 8.0), 5.0);
    let deep = roof(&mut s, (10.0, 12.0), 2.0);
    let view = id(&run(&mut s, "view_create", json!({"kind": "floor_plan", "level": upper})));
    let floor_lines = seen(&mut s, view, floor).len();
    assert!(seen(&mut s, view, near).is_empty(), "nothing under the floor without a view depth");
    run(&mut s, "view_set", json!({"view": view, "params": {"view_depth": 1.5}}));
    // The part of the near roof the floor does not cover; not the deep one.
    let lines = seen(&mut s, view, near);
    assert!(!lines.is_empty() && lines.iter().all(|(a, b)| a.x > 3.99 && b.x > 3.99), "{lines:?}");
    assert!(lines.iter().any(|(a, b)| a.x > 7.99 && b.x > 7.99), "{lines:?}");
    assert!(seen(&mut s, view, deep).is_empty());
    assert_eq!(seen(&mut s, view, floor).len(), floor_lines);
    run(&mut s, "view_set", json!({"view": view, "params": {"view_depth": 5.0}}));
    assert!(!seen(&mut s, view, deep).is_empty());
}
