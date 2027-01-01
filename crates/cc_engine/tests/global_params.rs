//! Global parameters: named project values, worked out by formulas, that
//! drive element fields, level elevations and locked dimensions in one
//! undo step; edits that would move a driven value are refused.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> (ErrorCode, String) {
    let e = s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err();
    (e.code, e.message)
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

fn height(s: &mut Session, wall: u64) -> f64 {
    run(s, "element_get", json!({"id": wall}))["params"]["height"].as_f64().unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn formulas_drive_walls_and_levels_in_one_undo_step() {
    let mut s = Session::default();
    let walls: Vec<u64> = [0.0, 3.0]
        .iter()
        .map(|y| id(&run(&mut s, "wall_create", json!({"start": [0.0, y], "end": [5.0, y]}))))
        .collect();
    run(&mut s, "global_param_create", json!({"name": "ceiling", "value": 2.6, "group": "Heights"}));
    run(&mut s, "global_param_create", json!({"name": "slab", "value": 0.12}));
    let total = run(&mut s, "global_param_create", json!({"name": "floor_to_floor", "formula": "ceiling + slab"}));
    assert!(close(total["value"].as_f64().unwrap(), 2.72), "{total}");

    let level = run(&mut s, "level_create", json!({"name": "Upper", "elevation": 3.0}));
    let bound = run(&mut s, "global_param_bind", json!({"param": "ceiling", "ids": walls, "field": "height"}));
    assert_eq!(bound["bound"], 2);
    run(&mut s, "global_param_bind", json!({"param": "floor_to_floor", "levels": [level["id"]]}));
    assert!(walls.iter().all(|w| close(height(&mut s, *w), 2.6)));
    let elevation = |s: &mut Session| {
        let levels = run(s, "levels_list", json!({}));
        levels.as_array().unwrap().iter().find(|l| l["name"] == "Upper").unwrap()["elevation"].as_f64().unwrap()
    };
    assert!(close(elevation(&mut s), 2.72));

    // One change of a value sets everything it reaches, undone at once.
    run(&mut s, "global_param_set", json!({"param": "ceiling", "value": 2.8}));
    assert!(walls.iter().all(|w| close(height(&mut s, *w), 2.8)));
    assert!(close(elevation(&mut s), 2.92));
    run(&mut s, "undo", json!({}));
    assert!(walls.iter().all(|w| close(height(&mut s, *w), 2.6)));
    assert!(close(elevation(&mut s), 2.72));

    // A renamed parameter is renamed in the formulas that use it.
    run(&mut s, "global_param_set", json!({"param": "slab", "name": "Deck"}));
    let list = run(&mut s, "global_param_list", json!({}));
    let ftf = list["params"].as_array().unwrap().iter().find(|p| p["name"] == "floor_to_floor").unwrap().clone();
    assert_eq!(ftf["formula"], "ceiling + Deck");
    assert_eq!(list["params"][0]["used_by"], json!(["floor_to_floor"]));
    assert_eq!(list["params"][0]["bindings"].as_array().unwrap().len(), 2);

    // Driven values are not edited on their own: the parameter is.
    let (code, msg) = fails(&mut s, "element_set", json!({"id": walls[0], "params": {"height": 3.5}}));
    assert_eq!(code, ErrorCode::Rejected);
    assert!(msg.contains("ceiling"), "{msg}");
    assert_eq!(fails(&mut s, "level_set", json!({"level": "Upper", "elevation": 4.0})).0, ErrorCode::Rejected);
    run(&mut s, "global_param_unbind", json!({"ids": [walls[0]]}));
    run(&mut s, "element_set", json!({"id": walls[0], "params": {"height": 3.5}}));
    run(&mut s, "global_param_set", json!({"param": "ceiling", "value": 2.5}));
    assert!(close(height(&mut s, walls[0]), 3.5) && close(height(&mut s, walls[1]), 2.5));

    // A deleted wall stops being driven.
    run(&mut s, "elements_delete", json!({"ids": [walls[1]]}));
    let list = run(&mut s, "global_param_list", json!({}));
    assert_eq!(list["params"][0]["bindings"].as_array().unwrap().len(), 0);
}

#[test]
fn bad_names_cycles_and_uses_are_refused() {
    let mut s = Session::default();
    run(&mut s, "global_param_create", json!({"name": "a", "value": 1.0}));
    run(&mut s, "global_param_create", json!({"name": "b", "formula": "a * 2"}));
    assert_eq!(fails(&mut s, "global_param_create", json!({"name": "A"})).0, ErrorCode::InvalidArguments);
    assert_eq!(fails(&mut s, "global_param_create", json!({"name": "two words"})).0, ErrorCode::InvalidArguments);
    assert_eq!(
        fails(&mut s, "global_param_create", json!({"name": "c", "formula": "nothing"})).0,
        ErrorCode::InvalidArguments
    );
    assert_eq!(
        fails(&mut s, "global_param_set", json!({"param": "a", "formula": "b + 1"})).0,
        ErrorCode::InvalidArguments
    );
    assert_eq!(
        fails(&mut s, "global_param_create", json!({"name": "k", "kind": "colour"})).0,
        ErrorCode::InvalidArguments
    );
    assert_eq!(fails(&mut s, "global_param_delete", json!({"param": "a"})).0, ErrorCode::Rejected);
    run(&mut s, "global_param_delete", json!({"param": "b"}));
    run(&mut s, "global_param_delete", json!({"param": "a"}));
    assert_eq!(run(&mut s, "global_param_list", json!({}))["params"], json!([]));

    // Fields the element does not have, and levels by a number parameter.
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [4.0, 0.0]})));
    run(&mut s, "global_param_create", json!({"name": "n", "kind": "integer", "value": 2.4}));
    let n = run(&mut s, "global_param_list", json!({}))["params"][0]["value"].clone();
    assert_eq!(n, 2.0);
    let bad = json!({"param": "n", "ids": [wall], "field": "colour"});
    assert_eq!(fails(&mut s, "global_param_bind", bad).0, ErrorCode::InvalidArguments);
    let level = json!({"param": "n", "levels": [1]});
    assert_eq!(fails(&mut s, "global_param_bind", level).0, ErrorCode::InvalidArguments);
}

#[test]
fn dimensions_are_locked_and_take_the_value() {
    let mut s = Session::default();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].clone();
    let columns = [0.0, 4.0].map(|x| id(&run(&mut s, "column_create", json!({"position": [x, 0.0]}))));
    let dim =
        id(&run(&mut s, "dimension_create", json!({"view": plan, "a": [0.1, 0.0], "b": [3.9, 0.0], "kind": "linear"})));
    run(&mut s, "global_param_create", json!({"name": "bay", "value": 5.0}));
    run(&mut s, "global_param_bind", json!({"param": "bay", "dimensions": [dim]}));
    let x = run(&mut s, "element_get", json!({"id": columns[1]}))["params"]["position"][0].as_f64().unwrap();
    assert!(close(x, 5.2), "the second column moved to keep 5 m between faces: {x}");
    run(&mut s, "global_param_set", json!({"param": "bay", "value": 3.0}));
    let x = run(&mut s, "element_get", json!({"id": columns[1]}))["params"]["position"][0].as_f64().unwrap();
    assert!(close(x, 3.2), "{x}");
    assert_eq!(fails(&mut s, "dimension_lock", json!({"ids": [dim], "locked": false})).0, ErrorCode::Rejected);
}

#[test]
fn files_with_bad_global_parameters_are_repaired() {
    let mut s = Session::default();
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [4.0, 0.0]})));
    run(&mut s, "global_param_create", json!({"name": "h", "value": 3.0}));
    run(&mut s, "global_param_bind", json!({"param": "h", "ids": [wall], "field": "height"}));
    let mut p = s.project().clone();
    p.global_params[0].bindings.push(cc_core::global_param::Binding::Level { level: cc_core::LevelId(9999) });
    let mut bad = p.global_params[0].clone();
    bad.id = cc_core::GlobalParamId(9998);
    bad.name = "H".into();
    p.global_params.push(bad);
    assert!(p.repairs_needed() >= 2);
    let back = cc_core::from_ron_with_repairs(&cc_core::to_ron(&p).unwrap()).unwrap().0;
    assert_eq!(back.global_params.len(), 1);
    assert_eq!(back.global_params[0].bindings.len(), 1);
}
