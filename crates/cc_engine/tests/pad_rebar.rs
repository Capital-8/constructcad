//! Reinforcement of pad footings (#802): the bottom mesh with bent ends, by
//! spacing and by count, the top mesh, the starters of the column on the
//! pad, footings chosen by level, refused values, and the copy of a pad's sets.
//!
//! The pads are 100 x 100 x 40 cm, their top at the level (0), the cover 5 cm.

use cc_core::{ElementId, ElementKind};
use cc_engine::{ErrorCode, Session};
use cc_geom::rebar::Bar;
use glam::DVec3;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn at(a: DVec3, b: [f64; 3]) -> bool {
    a.distance(DVec3::from(b)) < 1e-9
}

fn pad(s: &mut Session, x: f64) -> u64 {
    id(&run(s, "footing_create", json!({"position": [x, 0]})))
}

/// The sets a command created, each with its bars.
fn created(s: &mut Session, out: &Value) -> Vec<(u64, Vec<Bar>)> {
    let ids: Vec<u64> = out["created"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    ids.into_iter().map(|i| (i, s.geometry().rebar[&ElementId(i)].bars.clone())).collect()
}

#[test]
fn the_bottom_mesh_turns_up_its_ends() {
    let mut s = Session::default();
    let pad = pad(&mut s, 0.0);
    let bottom = json!({"spacing": 0.15, "bend": 0.25});
    let args = json!({"pads": [pad], "type": "Barra Ø 10,0 mm", "cover": 0.05, "bottom": bottom});
    let out = run(&mut s, "pad_rebar_create", args);
    assert_eq!((out["pads"].as_u64(), out["skipped"].as_array().map(Vec::len)), (Some(1), Some(0)), "{out}");
    let sets = created(&mut s, &out);
    assert_eq!(sets.len(), 2, "no column stands on it: no starters");
    // The values of the issue: 7 bars each way of 0.90 + 2 x 0.25 = 1.40 m, 19.60 m in all.
    let bars: Vec<&Bar> = sets.iter().flat_map(|(_, b)| b).collect();
    assert!(sets.iter().all(|(_, b)| b.len() == 7) && bars.iter().all(|b| close(b.length(), 1.4)), "{bars:?}");
    assert!(close(bars.iter().map(|b| b.length()).sum(), 19.6));
    let weight: f64 = sets.iter().map(|(i, _)| s.geometry().rebar[&ElementId(*i)].weight()).sum();
    assert!((weight - 12.1).abs() < 0.05, "{weight}");
    // Along the width on the cover, across it on top; the outer bars inside the others' legs.
    let (along, across) = (&sets[0].1[0].points, &sets[1].1[6].points);
    assert!(at(along[0], [-0.45, -0.44, -0.095]) && at(along[1], [-0.45, -0.44, -0.345]), "{along:?}");
    assert!(at(across[2], [0.44, 0.45, -0.335]) && at(across[3], [0.44, 0.45, -0.085]), "{across:?}");
}

#[test]
fn meshes_by_count_and_in_the_top() {
    let mut s = Session::default();
    let pad = pad(&mut s, 0.0);
    let bottom = json!({"count": 5, "cross_count": 3, "bend": 2.0});
    let top = json!({"type": "Barra Ø 8,0 mm", "count": 2});
    let out = run(&mut s, "pad_rebar_create", json!({"pads": [pad], "cover": 0.05, "bottom": bottom, "top": top}));
    let sets = created(&mut s, &out);
    assert_eq!(sets.iter().map(|(_, b)| b.len()).collect::<Vec<_>>(), [5, 3, 2, 2]);
    // Legs stop at the cover under the top.
    assert!(sets[0].1.iter().all(|b| close(b.points[0].z, -0.05)));
    // Straight top bars, along the width against the cover.
    assert!(sets[2].1.iter().all(|b| b.points.len() == 2 && close(b.points[0].z, -0.054) && close(b.length(), 0.9)));
    assert!(sets[3].1.iter().all(|b| close(b.points[0].z, -0.062)));
    // Turned with the footing, and kept by its own copies.
    run(&mut s, "elements_rotate", json!({"ids": [pad], "center": [0, 0], "angle": 90}));
    let turned = &s.geometry().rebar[&ElementId(sets[2].0)].bars[0];
    assert!(close(turned.points[0].x, turned.points[1].x), "{turned:?}");
    let other = id(&run(&mut s, "footing_create", json!({"position": [5, 0]})));
    let copied = run(&mut s, "rebar_copy", json!({"from": pad, "to": [other]}));
    assert_eq!(copied["created"].as_array().map(Vec::len), Some(4));
}

#[test]
fn starters_stand_beside_the_bars_of_the_column() {
    let mut s = Session::default();
    let column = id(&run(&mut s, "column_create", json!({"position": [0, 0], "height": 3.0})));
    let made = run(&mut s, "footings_under_columns", json!({"columns": [column]}));
    let pad = made["created"][0].as_u64().unwrap();
    let main = id(&run(&mut s, "rebar_create", json!({"host": column, "layout": "perimeter", "count": 4})));
    let bend = json!({"bend": 0.25});
    let args = json!({"pads": [pad], "cover": 0.05, "bottom": bend, "dowels": {"leg": 0.2, "lap": 0.5}});
    let out = run(&mut s, "pad_rebar_create", args);
    let sets = created(&mut s, &out);
    assert_eq!(sets.len(), 3);
    let (dowels, bars) = (&sets[2].1, s.geometry().rebar[&ElementId(main)].bars.clone());
    assert_eq!(dowels.len(), 4);
    for bar in dowels {
        // On the two layers of the mesh (5 + 2 cm and half a bar), up to 50 cm above the base.
        assert!(
            bar.points.len() == 3 && close(bar.points[1].z, -0.4 + 0.075) && close(bar.points[2].z, 0.5),
            "{bar:?}"
        );
        assert!(close(bar.length(), 0.2 + 0.825));
        let (foot, end) = (bar.points[1].truncate(), bar.points[0].truncate());
        assert!(end.length() > foot.length(), "the leg turns out of the column: {bar:?}");
        // Touching the column's bar, not in its place.
        let near = bars.iter().map(|b| b.points[0].truncate().distance(foot)).fold(f64::INFINITY, f64::min);
        assert!(close(near, 0.01), "{near}");
    }
    // They follow the column: more bars, more starters.
    let layout = json!({"layout": {"Longitudinal": {"face": "Perimeter", "count": 6}}});
    run(&mut s, "element_set", json!({"id": main, "params": layout}));
    assert_eq!(s.geometry().rebar[&ElementId(sets[2].0)].bars.len(), 6);
}

#[test]
fn footings_by_level_and_refused_values() {
    let mut s = Session::default();
    let (a, _b) = (pad(&mut s, 0.0), pad(&mut s, 3.0));
    run(&mut s, "pad_rebar_create", json!({"pads": [a]}));
    // The rest of the project: `a` has its bars already.
    let out = run(&mut s, "pad_rebar_create", json!({}));
    assert_eq!((out["pads"].as_u64(), out["skipped"][0]["pad"].as_u64()), (Some(1), Some(a)), "{out}");
    // Asked for starters with no column to start.
    let out = run(&mut s, "pad_rebar_create", json!({"pads": [a], "bottom": false, "dowels": {}}));
    assert!(out["created"].as_array().unwrap().is_empty() && out["skipped"][0]["pad"] == json!(a), "{out}");
    // Too much cover.
    let out = run(&mut s, "pad_rebar_create", json!({"pads": [a], "cover": 0.2}));
    assert!(out["created"].as_array().unwrap().is_empty() && out["skipped"].as_array().unwrap().len() == 1, "{out}");
    for bad in [
        json!({"pads": [a], "bottom": {"count": 3, "spacing": 0.1}}),
        json!({"pads": [a], "bottom": {"count": 0}}),
        json!({"pads": [a], "bottom": {"spacing": 0.001}}),
        json!({"pads": [a], "bottom": {"bend": -1.0}}),
        json!({"pads": [a], "bottom": {"diagonals": true}}),
    ] {
        assert_eq!(fails(&mut s, "pad_rebar_create", bad), ErrorCode::InvalidArguments);
    }
    let column = id(&run(&mut s, "column_create", json!({"position": [9, 0]})));
    assert_eq!(fails(&mut s, "pad_rebar_create", json!({"pads": [column]})), ErrorCode::InvalidArguments);
}

#[test]
fn sets_out_of_range_or_place_are_repaired() {
    let mut s = Session::default();
    let pad = pad(&mut s, 0.0);
    let out = run(&mut s, "pad_rebar_create", json!({"pads": [pad]}));
    let sets = created(&mut s, &out);
    assert_eq!(s.project().clone().repair(), 0);
    let mut p = s.project().clone();
    let column = id(&run(&mut s, "column_create", json!({"position": [9, 0]})));
    p.elements.insert(ElementId(column), s.project().elements[&ElementId(column)].clone());
    for (i, (set, _)) in sets.iter().enumerate() {
        let Some(ElementKind::Rebar(r)) = p.elements.get_mut(&ElementId(*set)).map(|e| &mut e.kind) else {
            panic!("a set")
        };
        match (i, &mut r.layout) {
            (0, cc_core::RebarLayout::PadMesh { spacing, .. }) => *spacing = f64::NAN,
            // A pad's mesh in a column.
            _ => r.host = ElementId(column),
        }
    }
    p.repair();
    assert!(sets.iter().all(|(set, _)| p.element(ElementId(*set)).is_none()));
}
