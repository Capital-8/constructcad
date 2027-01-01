//! Spot dimensions: level marks that write the level of any surface under
//! a plan point, the point's coordinates, or the slope of the surface.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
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

/// The texts of `v`, with points for decimal commas (the language's).
fn texts(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|t| t.as_str().unwrap().replace(',', ".")).collect()
}

fn near(v: &Value, x: f64) -> bool {
    v.as_f64().is_some_and(|v| (v - x).abs() < 1e-6)
}

/// A 10 x 10 m terrain on the ground level falling 1 m toward +x (10 %), and the ground plan.
fn site() -> (Session, u64, u64) {
    let mut s = Session::default();
    let points = json!([[0, 0, 1], [10, 0, 0], [10, 10, 0], [0, 10, 1]]);
    let boundary = json!([[0, 0], [10, 0], [10, 10], [0, 10]]);
    let terrain = run(&mut s, "topography_create", json!({"points": points, "boundary": boundary}));
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    (s, plan, id(&terrain))
}

#[test]
fn plan_marks_read_the_terrain_its_slope_and_coordinates() {
    let (mut s, plan, terrain) = site();
    let level = run(&mut s, "levels_list", json!({}))[0]["elevation"].as_f64().unwrap();
    // The level of the terrain at x = 4: 0.6 m above the level.
    let mark = run(&mut s, "level_mark_create", json!({"view": plan, "position": [4, 5]}));
    assert_eq!(mark["derived"]["spot"], "elevation");
    assert!(near(&mark["derived"]["finished"], level + 0.6), "{mark}");

    // Its slope, 10 % down toward +x, with an arrow along it.
    let slope = run(&mut s, "level_mark_create", json!({"view": plan, "position": [4, 5], "spot": "slope"}));
    let derived = &slope["derived"];
    assert!(near(&derived["slope"], 0.1) && derived["surface"] == terrain, "{slope}");
    assert!(near(&derived["downhill"][0], 1.0) && near(&derived["downhill"][1], 0.0), "{slope}");
    assert_eq!(texts(&derived["texts"]), ["10.0 %"]);
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    let drawn: Vec<(String, f64)> = d
        .prims
        .iter()
        .filter_map(|p| match p {
            cc_views::Prim::Text { text, element: Some(e), angle, .. } if e.0 == id(&slope) => {
                Some((text.replace(',', "."), *angle))
            }
            _ => None,
        })
        .collect();
    assert_eq!(drawn, vec![("10.0 %".to_string(), 0.0)]);
    // Written as the type says.
    let ty = slope["type"]["id"].clone();
    run(&mut s, "type_set", json!({"type": ty, "params": {"slope_format": "ratio"}}));
    let got = run(&mut s, "element_get", json!({"id": id(&slope)}));
    assert_eq!(texts(&got["derived"]["texts"]), ["1:10.0"]);

    // Coordinates from the type's origin.
    run(&mut s, "type_set", json!({"type": ty, "params": {"origin": [500000.0, 7000000.0]}}));
    let at = run(&mut s, "level_mark_create", json!({"view": plan, "position": [4, 5], "spot": "coordinates"}));
    assert!(near(&at["derived"]["east"], 500004.0) && near(&at["derived"]["north"], 7000005.0), "{at}");
    let written = texts(&at["derived"]["texts"]);
    assert!(written[0].starts_with("N 7") && written[1].starts_with("E 5"), "{at}");

    // A slope off every surface writes a dash.
    let off = run(&mut s, "level_mark_create", json!({"view": plan, "position": [40, 5], "spot": "slope"}));
    assert!(off["derived"]["slope"].is_null());
    assert_eq!(off["derived"]["texts"], json!(["—"]));
}

#[test]
fn coordinates_and_slopes_go_in_plans_only() {
    let (mut s, plan, _) = site();
    let section = run(&mut s, "view_create", json!({"kind": "section", "start": [-1, 5], "end": [12, 5]}));
    let bad = json!({"view": id(&section), "position": [1, 1], "spot": "slope"});
    assert_eq!(fails(&mut s, "level_mark_create", bad), ErrorCode::InvalidArguments);
    let bad = json!({"view": plan, "position": [1, 1], "spot": "height"});
    assert_eq!(fails(&mut s, "level_mark_create", bad), ErrorCode::InvalidArguments);
    let bad = json!({"slope_format": "per_mille"});
    assert_eq!(fails(&mut s, "level_mark_type_create", bad), ErrorCode::InvalidArguments);
    let ty = run(&mut s, "level_mark_type_create", json!({"slope_format": "degrees", "origin": [10, 20]}));
    let got = run(&mut s, "type_get", json!({"type": ty["id"]}));
    assert_eq!(got["params"]["slope_format"], "degrees", "{got}");
    // A section mark cannot be turned into a slope.
    let mark = run(&mut s, "level_mark_create", json!({"view": id(&section), "position": [1, 1]}));
    let bad = json!({"id": id(&mark), "params": {"spot": "slope"}});
    assert_eq!(fails(&mut s, "element_set", bad), ErrorCode::Rejected);
}
