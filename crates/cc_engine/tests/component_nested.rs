//! Components inside components (issue #635): a piece that is another
//! component, placed and sized by expressions of the one holding it.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ElementId;
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

fn component(s: &mut Session, name: &str, param: &str, value: f64, shape: Value) -> u64 {
    let def = json!({
        "params": [{"name": param, "value": value}],
        "items": [{"name": "Body", "shape": {"Box": shape}}]
    });
    id(&run(s, "component_create", json!({"name": name, "def": def})))
}

/// A seat `Size` square with its corner at the origin, and a table `Width`
/// wide centered on it.
fn furniture(s: &mut Session) -> (u64, u64) {
    let chair = json!({"x": "0", "y": "0", "z": "0", "width": "Size", "depth": "Size", "height": "0.45"});
    let table = json!({"x": "-Width / 2", "y": "0", "z": "0.7", "width": "Width", "depth": "1", "height": "0.05"});
    (component(s, "Chair", "Size", 0.4, chair), component(s, "Table", "Width", 2.0, table))
}

/// The box (min x, min y, max x, max y, max z) of each solid of `element`.
fn boxes(s: &mut Session, element: u64) -> Vec<[f64; 5]> {
    let g = s.geometry();
    let of = |x: &cc_geom::Solid| {
        let p: Vec<_> = x.faces.iter().flat_map(|f| f.verts.iter().copied()).collect();
        let lo = |f: fn(&glam::DVec3) -> f64| p.iter().map(f).fold(f64::INFINITY, f64::min);
        let hi = |f: fn(&glam::DVec3) -> f64| p.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
        [lo(|p| p.x), lo(|p| p.y), hi(|p| p.x), hi(|p| p.y), hi(|p| p.z)]
    };
    g.solids.iter().filter(|x| x.element == ElementId(element)).map(of).collect()
}

fn near(a: &[f64; 5], b: [f64; 5]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

#[test]
fn a_nested_component_follows_the_one_holding_it() {
    let mut s = Session::default();
    let (chair, table) = furniture(&mut s);
    let nest = json!({
        "type": table, "component": chair, "x": "Width / 2", "y": 0.2, "rotation": 90, "params": {"Size": "Width / 4"}
    });
    let index = run(&mut s, "component_piece_nest", nest)["index"].as_u64().unwrap();
    assert_eq!(index, 1);
    let placed = id(&run(&mut s, "component_place", json!({"type": table, "position": [0, 0]})));
    let b = boxes(&mut s, placed);
    assert_eq!(b.len(), 2);
    // Turned a quarter turn about its corner, it lies to the left of it.
    assert!(near(&b[1], [0.5, 0.2, 1.0, 0.7, 0.45]), "{b:?}");
    run(&mut s, "component_param_set", json!({"type": table, "name": "Width", "value": 1.6}));
    assert!(near(&boxes(&mut s, placed)[1], [0.4, 0.2, 0.8, 0.6, 0.45]), "{:?}", boxes(&mut s, placed));
    // Renaming a parameter carries into the expressions; null puts back its own value.
    run(&mut s, "component_param_set", json!({"type": table, "name": "Width", "rename": "Length"}));
    run(&mut s, "component_piece_nest", json!({"type": table, "index": 1, "rotation": 0, "params": {"Size": null}}));
    assert!(near(&boxes(&mut s, placed)[1], [0.8, 0.2, 1.2, 0.6, 0.45]), "{:?}", boxes(&mut s, placed));
}

#[test]
fn a_nested_component_repeats_and_is_copied_again_on_request() {
    let mut s = Session::default();
    let (chair, table) = furniture(&mut s);
    run(&mut s, "component_piece_nest", json!({"type": table, "component": chair}));
    run(&mut s, "component_piece_array", json!({"type": table, "index": 1, "count": 3, "x": 0.5}));
    let placed = id(&run(&mut s, "component_place", json!({"type": table, "position": [0, 0]})));
    let left: Vec<f64> = boxes(&mut s, placed)[1..].iter().map(|b| b[0]).collect();
    assert!(left.len() == 3 && (left[2] - 1.0).abs() < 1e-6, "{left:?}");
    // A later change of the chair reaches the table when it is taken again.
    run(&mut s, "component_param_set", json!({"type": chair, "name": "Size", "value": 0.6}));
    assert!((boxes(&mut s, placed)[1][2] - 0.4).abs() < 1e-6);
    run(&mut s, "component_piece_nest", json!({"type": table, "component": chair, "index": 1}));
    assert!((boxes(&mut s, placed)[1][2] - 0.6).abs() < 1e-6);
}

#[test]
fn what_cannot_be_nested_is_refused() {
    let mut s = Session::default();
    let (chair, table) = furniture(&mut s);
    let refused = |s: &mut Session, args: Value| s.execute("component_piece_nest", args.clone()).expect_err("refused");
    refused(&mut s, json!({"type": table, "component": table}));
    refused(&mut s, json!({"type": table}));
    refused(&mut s, json!({"type": table, "index": 0, "x": 1}));
    refused(&mut s, json!({"type": table, "component": chair, "x": "Nothing"}));
    refused(&mut s, json!({"type": table, "component": chair, "params": {"Nothing": 1}}));
    // Each level holds a copy of the one before: past the most levels it stops.
    let shape = json!({"x": "0", "y": "0", "z": "0", "width": "W", "depth": "1", "height": "1"});
    let mut inner = chair;
    for i in 0..cc_core::component_nested::MAX_NESTING {
        let outer = component(&mut s, &format!("Level {i}"), "W", 1.0, shape.clone());
        run(&mut s, "component_piece_nest", json!({"type": outer, "component": inner}));
        inner = outer;
    }
    refused(&mut s, json!({"type": table, "component": inner}));
}

#[test]
fn a_nested_component_travels_in_the_files() {
    let mut s = Session::default();
    let (chair, table) = furniture(&mut s);
    run(&mut s, "component_piece_nest", json!({"type": table, "component": chair, "x": 1}));
    let text = cc_core::to_ron(s.project()).unwrap();
    let (opened, repairs) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert_eq!(repairs, 0);
    assert_eq!(&opened, s.project());
}
