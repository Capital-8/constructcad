//! Arrays of a component's pieces (issue #636): a piece repeated along a
//! line or about an axis, its count and spacing following the parameters
//! and reference planes.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ElementId;
use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// A louver `Width` wide (an instance parameter), one blade at its left end.
fn louver(s: &mut Session) -> (u64, u64) {
    let def = json!({
        "params": [{"name": "Width", "value": 2.0, "instance": true}, {"name": "Spacing", "value": 0.4}],
        "items": [{"name": "Blade", "shape": {"Box": {
            "x": "-Width / 2", "y": "0", "z": "0", "width": "0.05", "depth": "0.1", "height": "2"
        }}}]
    });
    let ty = id(&run(s, "component_create", json!({"name": "Louver", "def": def})));
    let placed = id(&run(s, "component_place", json!({"type": ty, "position": [10, 0]})));
    (ty, placed)
}

/// The left side of each blade of `element`, in order.
fn blades(s: &mut Session, element: u64) -> Vec<f64> {
    let g = s.geometry();
    let mut at: Vec<f64> = g
        .solids
        .iter()
        .filter(|x| x.element == ElementId(element))
        .map(|x| x.faces.iter().flat_map(|f| f.verts.iter().map(|p| p.x)).fold(f64::INFINITY, f64::min))
        .collect();
    at.sort_by(f64::total_cmp);
    at
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

#[test]
fn a_linear_array_follows_the_component_size() {
    let mut s = Session::default();
    let (ty, placed) = louver(&mut s);
    let array = json!({"type": ty, "index": 0, "count": "Width / Spacing + 1", "x": "Spacing"});
    run(&mut s, "component_piece_array", array);
    assert!(near(&blades(&mut s, placed), &[9.0, 9.4, 9.8, 10.2, 10.6, 11.0]), "{:?}", blades(&mut s, placed));
    // Narrower, this one takes fewer blades; one is left when none would fit.
    run(&mut s, "component_params_set", json!({"elements": [placed], "name": "Width", "value": 0.8}));
    assert!(near(&blades(&mut s, placed), &[9.6, 10.0, 10.4]), "{:?}", blades(&mut s, placed));
    // Filling the width: the ends stay on the sides, whatever the count.
    let array = json!({"type": ty, "index": 0, "count": 3, "x": "Width - 0.05", "extent": true});
    run(&mut s, "component_piece_array", array);
    run(&mut s, "component_params_set", json!({"elements": [placed], "name": "Width", "value": 1.05}));
    assert!(near(&blades(&mut s, placed), &[9.475, 9.975, 10.475]), "{:?}", blades(&mut s, placed));

    // A renamed parameter is renamed in the array; the file keeps it.
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "rename": "Largura"}));
    assert_eq!(blades(&mut s, placed).len(), 3);
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    // Without a count, a single piece again.
    run(&mut s, "component_piece_array", json!({"type": ty, "index": 0}));
    assert_eq!(blades(&mut s, placed).len(), 1);
}

#[test]
fn a_radial_array_turns_the_piece_and_voids_repeat_too() {
    let mut s = Session::default();
    let def = json!({
        "params": [{"name": "Spokes", "value": 4.0, "kind": "Number"}],
        "items": [
            {"name": "Spoke", "shape": {"Box": {"x": "0.5", "y": "-0.05", "z": "0", "width": "0.5", "depth": "0.1", "height": "0.1"}}},
            {"name": "Plate", "shape": {"Box": {"x": "-2", "y": "2", "z": "0", "width": "4", "depth": "1", "height": "0.1"}}},
            {"name": "Hole", "void": true,
             "shape": {"Box": {"x": "-1.5", "y": "2.25", "z": "-1", "width": "0.5", "depth": "0.5", "height": "2"}}}
        ]
    });
    let ty = id(&run(&mut s, "component_create", json!({"name": "Wheel", "def": def})));
    let placed = id(&run(&mut s, "component_place", json!({"type": ty, "position": [0, 0]})));
    let volume = |s: &mut Session| {
        let g = s.geometry();
        g.solids.iter().filter(|x| x.element == ElementId(placed)).map(|x| x.volume()).sum::<f64>()
    };
    let (spoke, plate, hole) = (0.5 * 0.1 * 0.1, 4.0 * 0.1, 0.5 * 0.5 * 0.1);
    assert!((volume(&mut s) - (spoke + plate - hole)).abs() < 1e-6);
    run(&mut s, "component_piece_array", json!({"type": ty, "index": 0, "count": "Spokes", "angle": "360 / Spokes"}));
    run(&mut s, "component_piece_array", json!({"type": ty, "index": 2, "count": 3, "x": 1}));
    assert!((volume(&mut s) - (4.0 * spoke + plate - 3.0 * hole)).abs() < 1e-6, "{}", volume(&mut s));
    let g = s.geometry();
    let points = || g.solids.iter().filter(|x| x.element == ElementId(placed)).flat_map(|x| &x.faces);
    let lowest = points().flat_map(|f| f.verts.iter().map(|p| p.y)).fold(f64::INFINITY, f64::min);
    assert!((lowest + 1.0).abs() < 1e-6, "a spoke points down: {lowest}");
}

#[test]
fn a_wrong_array_is_refused() {
    let mut s = Session::default();
    let (ty, placed) = louver(&mut s);
    for bad in [
        json!({"count": "Nothing", "x": 1}),
        json!({"count": 3}),
        json!({"x": 1}),
        json!({"count": 3, "angle": 30, "z": 1}),
    ] {
        let mut args = bad.clone();
        args["type"] = json!(ty);
        args["index"] = json!(0);
        let code = s.execute("component_piece_array", args).map(|v| panic!("{bad}: {v}")).unwrap_err().code;
        assert_eq!(code, ErrorCode::InvalidArguments, "{bad}");
    }
    assert!(s.execute("component_piece_array", json!({"type": ty, "index": 7, "count": 2, "x": 1})).is_err());
    assert_eq!(blades(&mut s, placed).len(), 1);
}
