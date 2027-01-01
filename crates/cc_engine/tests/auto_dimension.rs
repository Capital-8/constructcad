//! Dimensions for what is selected (#706): walls and detail lines whole or
//! in segments, a placed dimension's line moved, and text-only dimensions.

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

fn plan(s: &mut Session) -> u64 {
    id(&run(s, "views_list", json!({"category": "floor_plan"}))[0])
}

fn params(s: &mut Session, dim: u64) -> Value {
    run(s, "element_get", json!({"id": dim}))["params"].clone()
}

fn point(v: &Value) -> [f64; 2] {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}

/// The lengths of the dimensions placed, in order.
fn lengths(s: &mut Session, out: &Value) -> Vec<f64> {
    let ids: Vec<u64> = out["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    ids.into_iter()
        .map(|d| {
            let p = params(s, d);
            let (a, b) = (point(&p["a"]), point(&p["b"]));
            ((b[0] - a[0]).hypot(b[1] - a[1]) * 1e6).round() / 1e6
        })
        .collect()
}

#[test]
fn a_wall_gets_its_length_or_its_segments() {
    let mut s = Session::default();
    let view = plan(&mut s);
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [6.0, 0.0]})));
    let door = id(&run(&mut s, "door_create", json!({"wall": wall, "offset": 1.5})));
    run(&mut s, "window_create", json!({"wall": wall, "offset": 4.0}));
    let whole = run(&mut s, "dimension_auto", json!({"ids": [wall], "view": view}));
    assert_eq!(lengths(&mut s, &whole), [6.0]);
    let depth = s.doc.undo_depth();
    let chain = run(&mut s, "dimension_auto", json!({"ids": [wall], "view": view, "segments": true}));
    assert_eq!(s.doc.undo_depth(), depth + 1, "one undo step");
    let before = lengths(&mut s, &chain);
    assert_eq!(before.len(), 5, "wall, door, wall, window, wall: {before:?}");
    assert!((before.iter().sum::<f64>() - 6.0).abs() < 1e-6);
    assert!((before[0] + before[1] / 2.0 - 1.5).abs() < 1e-6, "the door is centered at 1.5 m: {before:?}");
    // They share one line, on the wall's left.
    let offsets: Vec<f64> = chain["ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| params(&mut s, d.as_u64().unwrap())["offset"].as_f64().unwrap())
        .collect();
    assert!(offsets.iter().all(|o| (o - offsets[0]).abs() < 1e-9 && *o > 0.0), "{offsets:?}");
    // The edges follow the door, the ends the wall.
    run(&mut s, "elements_move", json!({"ids": [door], "delta": [0.4, 0.0]}));
    let after = lengths(&mut s, &chain);
    assert!((after[0] - before[0] - 0.4).abs() < 1e-6 && (after[1] - before[1]).abs() < 1e-6, "{after:?}");
    run(&mut s, "element_move_end", json!({"id": wall, "end": "end", "point": [7.0, 0.0]}));
    let after = lengths(&mut s, &chain);
    assert!((after[4] - before[4] - 1.0).abs() < 1e-6, "{after:?}");
}

#[test]
fn walls_are_measured_on_the_side_of_the_dimension() {
    let mut s = Session::default();
    let view = plan(&mut s);
    let points = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let side = |i: usize| json!({"kind": "line", "start": points[i], "end": points[(i + 1) % 4]});
    let walls = run(&mut s, "walls_create", json!({"curves": [side(0), side(1), side(2), side(3)]}));
    let first = walls["ids"][0].as_u64().unwrap_or_else(|| panic!("{walls}"));
    let at = |s: &mut Session, offset: f64| {
        let out = run(s, "dimension_auto", json!({"ids": [first], "view": view, "offset": offset}));
        lengths(s, &out)[0]
    };
    let (inside, outside) = (at(&mut s, 0.5), at(&mut s, -0.5));
    assert!(inside < 4.0 && outside > 4.0, "{inside} {outside}");
    assert!((inside + outside - 8.0).abs() < 1e-6);
}

#[test]
fn a_detail_line_is_split_where_others_cross_it() {
    let mut s = Session::default();
    let view = plan(&mut s);
    let line = |s: &mut Session, a: [f64; 2], b: [f64; 2]| {
        let out =
            run(s, "detail_line_create", json!({"view": view, "curves": [{"kind": "line", "start": a, "end": b}]}));
        out["created"][0].as_u64().unwrap_or_else(|| panic!("{out}"))
    };
    let main = line(&mut s, [0.0, 0.0], [10.0, 0.0]);
    line(&mut s, [2.0, -1.0], [2.0, 1.0]);
    // Touching it counts; stopping short of it, or past its end, does not.
    line(&mut s, [5.0, 0.0], [5.0, 3.0]);
    line(&mut s, [7.0, 0.5], [7.0, 3.0]);
    line(&mut s, [12.0, -1.0], [12.0, 1.0]);
    let whole = run(&mut s, "dimension_auto", json!({"ids": [main]}));
    assert_eq!(lengths(&mut s, &whole), [10.0]);
    let parts = run(&mut s, "dimension_auto", json!({"ids": [main], "segments": true}));
    assert_eq!(lengths(&mut s, &parts), [2.0, 3.0, 5.0]);
}

#[test]
fn what_cannot_be_dimensioned_is_refused() {
    let mut s = Session::default();
    let view = plan(&mut s);
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [6.0, 0.0]})));
    let column = id(&run(&mut s, "column_create", json!({"position": [9.0, 9.0]})));
    let depth = s.doc.undo_depth();
    assert!(s.execute("dimension_auto", json!({"ids": [wall]})).is_err(), "a wall needs a plan");
    assert!(s.execute("dimension_auto", json!({"ids": [wall, column], "view": view})).is_err());
    assert!(s.execute("dimension_auto", json!({"ids": [], "view": view})).is_err());
    assert!(s.execute("dimension_line_move", json!({"ids": [wall], "delta": [0.0, 1.0]})).is_err());
    assert!(s.execute("dimension_text_only", json!({"ids": [column]})).is_err());
    assert_eq!(s.doc.undo_depth(), depth, "nothing changed");
}

#[test]
fn the_line_moves_and_the_ends_stay() {
    let mut s = Session::default();
    let view = plan(&mut s);
    // One on paper alone and one on a wall.
    let free = id(&run(&mut s, "dimension_create", json!({"view": view, "a": [0.0, 20.0], "b": [3.0, 20.0]})));
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [6.0, 0.0]})));
    let tied = run(&mut s, "dimension_auto", json!({"ids": [wall], "view": view, "offset": 1.0}))["ids"][0].clone();
    let tied = tied.as_u64().unwrap();
    let before = [free, tied].map(|d| params(&mut s, d));
    let out = run(&mut s, "dimension_line_move", json!({"ids": [free, tied], "delta": [5.0, 0.25]}));
    assert_eq!(out["changed"], json!([free, tied]));
    for (d, old) in [free, tied].into_iter().zip(before) {
        let new = params(&mut s, d);
        assert_eq!((&new["a"], &new["b"], &new["refs"]), (&old["a"], &old["b"], &old["refs"]));
        assert!((new["offset"].as_f64().unwrap() - 1.25).abs() < 1e-9, "{new}");
    }
    // A radius has no such line.
    let radius = id(&run(
        &mut s,
        "dimension_create",
        json!({"view": view, "a": [0.0, 30.0], "b": [1.0, 30.0], "kind": "radial"}),
    ));
    let out = run(&mut s, "dimension_line_move", json!({"ids": [radius], "delta": [0.0, 1.0]}));
    assert_eq!(out["skipped"], json!([radius]));
}

#[test]
fn only_the_text_shows_and_can_still_be_picked() {
    let mut s = Session::default();
    let view = plan(&mut s);
    let dim = id(&run(&mut s, "dimension_create", json!({"view": view, "a": [0.0, 20.0], "b": [3.0, 20.0]})));
    let own = |s: &mut Session| {
        let d = s.drawing(cc_core::ViewId(view)).unwrap();
        let of = |p: &&cc_views::Prim| p.element() == Some(cc_core::ElementId(dim));
        let all = d.prims.iter().filter(of).count();
        let texts = d.prims.iter().filter(of).filter(|p| matches!(p, cc_views::Prim::Text { .. })).count();
        let picked = d.prims.iter().filter(of).find_map(|p| match p {
            cc_views::Prim::Text { pos, .. } => Some(d.hit_test(*pos + glam::DVec2::Y * 0.05, 0.01)),
            _ => None,
        });
        (all, texts, picked.flatten())
    };
    let whole = own(&mut s);
    assert!(whole.0 > 3 && whole.1 == 1);
    run(&mut s, "dimension_text_only", json!({"ids": [dim]}));
    assert_eq!(own(&mut s), (1, 1, Some(cc_core::ElementId(dim))));
    assert_eq!(params(&mut s, dim)["text_only"], json!(true));
    run(&mut s, "dimension_text_only", json!({"ids": [dim], "text_only": false}));
    assert_eq!(own(&mut s).0, whole.0);
}
