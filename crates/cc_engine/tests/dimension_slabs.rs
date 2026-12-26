//! Dimension ends on floors and ceilings in sections and elevations (#781):
//! they follow the slab's height, thickness and outline.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

struct Room {
    s: Session,
    ceiling: u64,
    floor: u64,
}

/// Four walls, a ceiling at 2.70 and a floor slab with its top at 1.20, cut
/// by a section along y = 2 (its x is `-plan_x - 1`, its y the height).
fn room() -> Room {
    let mut s = Session::default();
    for (a, b) in [([0, 0], [4, 0]), ([4, 0], [4, 4]), ([4, 4], [0, 4]), ([0, 4], [0, 0])] {
        run(&mut s, "wall_create", json!({"start": a, "end": b, "height": 3.5}));
    }
    let outline = json!([[0.1, 0.1], [3.9, 0.1], [3.9, 3.9], [0.1, 3.9]]);
    let ceiling = id(&run(&mut s, "ceiling_create", json!({"boundary": outline, "offset": 2.7})));
    let floor = id(&run(&mut s, "floor_create", json!({"boundary": outline, "offset": 1.2})));
    let section = json!({"kind": "section", "name": "S", "start": [-1, 2], "end": [5, 2], "depth": 3});
    run(&mut s, "view_create", section);
    Room { s, ceiling, floor }
}

fn dimension(s: &mut Session, view: &str, a: [f64; 2], b: [f64; 2], direction: &str) -> u64 {
    let args = json!({"view": view, "a": a, "b": b, "kind": "linear", "direction": direction});
    id(&run(s, "dimension_create", args))
}

/// The element the second end is on, if any.
fn target(s: &mut Session, dim: u64) -> Option<u64> {
    run(s, "element_get", json!({"id": dim}))["params"]["refs"][1]["target"]["Element"].as_u64()
}

fn end(s: &mut Session, dim: u64) -> [f64; 2] {
    let d = run(s, "element_get", json!({"id": dim}));
    [0, 1].map(|i| d["params"]["b"][i].as_f64().unwrap())
}

fn assert_end(s: &mut Session, dim: u64, expected: [f64; 2]) {
    let b = end(s, dim);
    assert!((b[0] - expected[0]).abs() < 1e-9 && (b[1] - expected[1]).abs() < 1e-9, "{b:?}, expected {expected:?}");
}

fn set(s: &mut Session, element: u64, params: Value) {
    run(s, "element_set", json!({"id": element, "params": params}));
}

#[test]
fn vertical_dimensions_follow_the_heights_of_ceilings_and_floors() {
    let Room { mut s, ceiling, floor } = room();
    let to_ceiling = dimension(&mut s, "S", [-3.0, 0.0], [-3.0, 2.7], "vertical");
    let to_floor = dimension(&mut s, "S", [-3.0, 0.0], [-3.0, 1.2], "vertical");
    assert_eq!((target(&mut s, to_ceiling), target(&mut s, to_floor)), (Some(ceiling), Some(floor)));
    set(&mut s, ceiling, json!({"height_offset": 2.4}));
    set(&mut s, floor, json!({"height_offset": 1.0}));
    assert_end(&mut s, to_ceiling, [-3.0, 2.4]);
    assert_end(&mut s, to_floor, [-3.0, 1.0]);
    // The model saved and opened again still holds the references.
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert_end(&mut s, to_ceiling, [-3.0, 2.7]);
}

#[test]
fn an_end_where_the_ceiling_meets_a_wall_follows_the_ceiling() {
    let Room { mut s, ceiling, .. } = room();
    let dim = dimension(&mut s, "S", [-1.1, 0.0], [-1.1, 2.7], "vertical");
    assert_eq!(target(&mut s, dim), Some(ceiling));
}

/// A floor alone, its top at 1.20, and the section of [`room`].
fn slab() -> (Session, u64, f64) {
    let mut s = Session::default();
    let outline = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
    let floor = id(&run(&mut s, "floor_create", json!({"boundary": outline, "offset": 1.2})));
    run(&mut s, "view_create", json!({"kind": "section", "name": "S", "start": [-1, 2], "end": [5, 2], "depth": 3}));
    let e = s.project().element(cc_core::ElementId(floor)).unwrap();
    let thickness = s.project().thickness_of(e);
    (s, floor, thickness)
}

#[test]
fn horizontal_dimensions_follow_the_side_a_section_cuts() {
    let (mut s, floor, thickness) = slab();
    let y = 1.2 - thickness / 2.0;
    let dim = dimension(&mut s, "S", [-1.0, y], [-5.0, y], "horizontal");
    assert_eq!(target(&mut s, dim), Some(floor));
    // Only the side at plan x = 4 moves.
    set(&mut s, floor, json!({"boundary": [[0, 0], [3.5, 0], [3.5, 4], [0, 4]]}));
    assert_end(&mut s, dim, [-4.5, y]);
    let a = run(&mut s, "element_get", json!({"id": dim}))["params"]["a"][0].as_f64().unwrap();
    assert!((a + 1.0).abs() < 1e-9, "{a}");
}

#[test]
fn ends_on_the_underside_of_a_floor_follow_it_in_elevations_too() {
    let (mut s, floor, thickness) = slab();
    let view = s.project().views.values().find(|v| matches!(v.kind, cc_core::ViewKind::Elevation { .. })).unwrap();
    let (name, projection) = (view.name.clone(), view.projection().unwrap());
    let x = projection.project(glam::DVec2::new(1.5, 1.5), 0.0).x;
    let under = 1.2 - thickness;
    let dim = dimension(&mut s, &name, [x, 5.0], [x, under], "vertical");
    assert_eq!(target(&mut s, dim), Some(floor));
    set(&mut s, floor, json!({"height_offset": 1.5}));
    assert_end(&mut s, dim, [x, under + 0.3]);
}

#[test]
fn an_outline_redrawn_with_more_points_keeps_the_end() {
    let Room { mut s, ceiling, .. } = room();
    let dim = dimension(&mut s, "S", [-3.0, 0.0], [-3.0, 2.7], "vertical");
    let outline = json!([[0.1, 0.1], [2.0, 0.1], [3.9, 0.1], [3.9, 3.9], [2.0, 3.9], [0.1, 3.9]]);
    set(&mut s, ceiling, json!({"boundary": outline, "height_offset": 2.5}));
    assert_eq!(target(&mut s, dim), Some(ceiling));
    assert_end(&mut s, dim, [-3.0, 2.5]);
    // Tied to the new outline, it goes on following.
    run(&mut s, "elements_move", json!({"ids": [ceiling], "delta": [0.25, 0.0]}));
    set(&mut s, ceiling, json!({"height_offset": 2.6}));
    assert_end(&mut s, dim, [-3.25, 2.6]);
}

#[test]
fn a_floor_on_a_level_line_leaves_the_end_to_the_level() {
    let mut s = Session::default();
    let outline = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
    run(&mut s, "floor_create", json!({"boundary": outline}));
    run(&mut s, "view_create", json!({"kind": "section", "name": "S", "start": [-1, 2], "end": [5, 2], "depth": 3}));
    let ground = s.project().levels[0].elevation;
    let dim = dimension(&mut s, "S", [-3.0, ground + 1.0], [-3.0, ground], "vertical");
    let d = run(&mut s, "element_get", json!({"id": dim}));
    assert!(d["params"]["refs"][1]["target"]["Level"].is_number(), "{d}");
}
