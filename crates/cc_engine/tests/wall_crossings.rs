//! Walls that cross in plan (issue #704): two walls crossing away from their
//! ends clean up as a cross, with no face line through the junction, and
//! splitting either wall near the crossing splits it at the crossing, its
//! halves meeting the other wall in a T from both sides.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, ViewKind};
use cc_engine::Session;
use cc_views::{Drawing2D, LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// The floor plan of the level wall `wall` stands on.
fn plan(s: &mut Session, wall: u64) -> std::rc::Rc<Drawing2D> {
    let level = s.project().element(ElementId(wall)).unwrap().level;
    let view = s
        .project()
        .views
        .values()
        .find(|v| matches!(v.kind, ViewKind::FloorPlan { level: l, structural: false, mep: None, .. } if l == level))
        .unwrap()
        .id;
    s.drawing(view).unwrap()
}

/// Half the thickness of a wall.
fn half(s: &mut Session, wall: u64) -> f64 {
    s.geometry().walls[&ElementId(wall)].half
}

/// Whether `p` lies inside the body of `wall`, clear of its faces.
fn inside(s: &mut Session, wall: u64, p: DVec2) -> bool {
    let g = &s.geometry().walls[&ElementId(wall)];
    let (u, v) = g.local(p);
    v.abs() < g.half - 1e-4 && u > 1e-4 && u < g.length - 1e-4
}

/// The face and end lines (cut or thin) of the walls `ids` drawn through the
/// body of another of them.
fn lines_through(s: &mut Session, d: &Drawing2D, ids: &[u64]) -> Vec<(u64, DVec2, DVec2)> {
    let mut through = Vec::new();
    for p in &d.prims {
        let Prim::Line { a, b, style: LineStyle::Cut | LineStyle::Thin, element: Some(e), .. } = p else { continue };
        if !ids.contains(&e.0) {
            continue;
        }
        let mid = (*a + *b) / 2.0;
        if ids.iter().any(|&other| other != e.0 && inside(s, other, mid)) {
            through.push((e.0, *a, *b));
        }
    }
    through
}

/// Two walls of the default type crossing at (3, 0).
fn cross(s: &mut Session) -> (u64, u64) {
    let a = id(&run(s, "wall_create", json!({"start": [0, 0], "end": [6, 0]})));
    let b = id(&run(s, "wall_create", json!({"start": [3, -3], "end": [3, 3]})));
    (a, b)
}

#[test]
fn crossing_walls_clean_up_in_plan() {
    let mut s = Session::default();
    let (a, b) = cross(&mut s);
    let d = plan(&mut s, a);
    // No face of either wall crosses the other; only the first wall's layer lines
    // (it runs through, the walls being alike) cross the second.
    let h = half(&mut s, a);
    let through: Vec<_> = lines_through(&mut s, &d, &[a, b])
        .into_iter()
        .filter(|(e, p, q)| *e != a || (p.y.abs() - h).abs() < 1e-6 || (q.y.abs() - h).abs() < 1e-6)
        .collect();
    assert!(through.is_empty(), "lines through the crossing: {through:?}");
    // Both walls are still drawn on either side of it.
    for (wall, p) in [(a, DVec2::new(1.0, 0.0)), (b, DVec2::new(3.0, 2.0))] {
        assert!(inside(&mut s, wall, p));
        let h = half(&mut s, wall);
        assert!(
            d.prims
                .iter()
                .any(|prim| matches!(prim, Prim::Line { style: LineStyle::Cut, element: Some(e), a: x, b: y, .. }
                if e.0 == wall && (x.distance(p) < 1.0 + h || y.distance(p) < 1.0 + h))),
            "wall {wall} keeps its faces"
        );
    }
}

#[test]
fn crossing_layered_walls_clean_up_at_every_detail_level() {
    let mut s = Session::default();
    // The template's 25 cm layered type: 2.5 cm finish, 20 cm core, 2.5 cm finish.
    let types = run(&mut s, "types_list", json!({"category": "wall"}));
    let layered = types
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_u64().unwrap())
        .find(|&t| {
            run(&mut s, "type_get", json!({"type": t}))["params"]["layers"].as_array().is_some_and(|l| l.len() == 3)
        })
        .expect("a layered wall type");
    let a = id(&run(&mut s, "wall_create", json!({"start": [0, 0], "end": [6, 0], "type": layered})));
    let b = id(&run(&mut s, "wall_create", json!({"start": [3, -3], "end": [3, 3], "type": layered})));
    let level = s.project().element(ElementId(a)).unwrap().level;
    let view = s
        .project()
        .views
        .values()
        .find(|v| matches!(v.kind, ViewKind::FloorPlan { level: l, structural: false, mep: None, .. } if l == level))
        .unwrap()
        .id;
    for detail in ["Coarse", "Medium", "Fine"] {
        run(&mut s, "view_set", json!({"view": view.0, "detail": detail}));
        let d = s.drawing(view).unwrap();
        // The first wall runs through: its layer lines cross the other's body.
        let through: Vec<_> = lines_through(&mut s, &d, &[a, b]).into_iter().filter(|t| t.0 != a).collect();
        assert!(through.is_empty(), "{detail}: lines of the second wall through the first: {through:?}");
        let faces: Vec<_> = lines_through(&mut s, &d, &[a, b])
            .into_iter()
            .filter(|(_, p, q)| {
                let h = half(&mut s, a);
                (p.y.abs() - h).abs() < 1e-6 && (q.y.abs() - h).abs() < 1e-6
            })
            .collect();
        assert!(faces.is_empty(), "{detail}: faces of the first wall across the second: {faces:?}");
    }
}

#[test]
fn walls_crossing_near_an_end_keep_their_joins() {
    // A wall ending just past another one's far face is a T, as before.
    let mut s = Session::default();
    let a = id(&run(&mut s, "wall_create", json!({"start": [0, 0], "end": [6, 0]})));
    let b = id(&run(&mut s, "wall_create", json!({"start": [3, -3], "end": [3, 0]})));
    let g = &s.geometry().walls[&ElementId(b)];
    assert!(g.end_joined, "the end on the other wall is joined in a T");
    let host = &s.geometry().walls[&ElementId(a)];
    assert_eq!(host.face_gaps.len(), 1, "{:?}", host.face_gaps);
}

#[test]
fn a_split_at_a_crossing_meets_the_other_wall_from_both_sides() {
    // Either wall, exactly at the crossing.
    for split_first in [true, false] {
        let mut s = Session::default();
        let (a, b) = cross(&mut s);
        let (cut, other) = if split_first { (a, b) } else { (b, a) };
        let new = run(&mut s, "element_split", json!({"id": cut, "point": [3.0, 0.0]}))["created"].as_u64().unwrap();
        let d = plan(&mut s, a);
        let through = lines_through(&mut s, &d, &[cut, new, other]);
        assert!(through.is_empty(), "split {cut}: lines through the junction: {through:?}");
        // The halves end at the other wall's faces, which open where they meet them.
        let h = half(&mut s, other);
        assert!(s.geometry().walls[&ElementId(cut)].end_joined);
        let g = &s.geometry().walls[&ElementId(new)];
        assert!(g.start_joined);
        assert!((g.start_ext.0 - h).abs() < 1e-6 && (g.start_ext.1 - h).abs() < 1e-6, "{:?}", g.start_ext);
        let other_gaps = s.geometry().walls[&ElementId(other)].face_gaps.clone();
        assert_eq!(other_gaps.len(), 2, "the other wall opens on both faces: {other_gaps:?}");
        for (_, u0, u1) in other_gaps {
            assert!((u1 - u0 - 2.0 * half(&mut s, cut)).abs() < 1e-6, "{u0}..{u1}");
        }
    }
}

#[test]
fn a_split_near_a_crossing_snaps_to_it() {
    for split_first in [true, false] {
        let mut s = Session::default();
        let (a, b) = cross(&mut s);
        let (cut, other) = if split_first { (a, b) } else { (b, a) };
        let h = half(&mut s, other);
        // Off the crossing, within the other wall's body.
        let near = if split_first { [3.0 + 0.6 * h, 0.03] } else { [3.02, 0.6 * h] };
        let new = run(&mut s, "element_split", json!({"id": cut, "point": near}))["created"].as_u64().unwrap();
        let start = run(&mut s, "element_get", json!({"id": new}))["params"]["start"].clone();
        let start = DVec2::new(start[0].as_f64().unwrap(), start[1].as_f64().unwrap());
        assert!(start.distance(DVec2::new(3.0, 0.0)) < 1e-9, "split at {start}");
        let d = plan(&mut s, a);
        let through = lines_through(&mut s, &d, &[cut, new, other]);
        assert!(through.is_empty(), "lines through the junction: {through:?}");
    }
    // Away from any other wall the split stays where it is asked.
    let mut s = Session::default();
    let (a, _) = cross(&mut s);
    let new = run(&mut s, "element_split", json!({"id": a, "point": [1.5, 0.0]}))["created"].as_u64().unwrap();
    let start = run(&mut s, "element_get", json!({"id": new}))["params"]["start"].clone();
    assert!((start[0].as_f64().unwrap() - 1.5).abs() < 1e-9, "{start}");
}

#[test]
fn trim_to_a_crossing_wall_works_from_either_side() {
    for (keep, end) in [([1.0, 0.0], 3.0), ([5.0, 0.0], 3.0)] {
        let mut s = Session::default();
        let (a, b) = cross(&mut s);
        run(&mut s, "trim_extend", json!({"id": a, "pick": keep, "reference": b}));
        let w = run(&mut s, "element_get", json!({"id": a}))["params"].clone();
        let xs = [w["start"][0].as_f64().unwrap(), w["end"][0].as_f64().unwrap()];
        assert!(xs.iter().any(|x| (x - end).abs() < 1e-9), "{w}");
        let d = plan(&mut s, a);
        let through = lines_through(&mut s, &d, &[a, b]);
        assert!(through.is_empty(), "lines through the T: {through:?}");
    }
}
