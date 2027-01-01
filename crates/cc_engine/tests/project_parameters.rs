//! Project parameters: created, changed and deleted with their values,
//! set on elements and types, shown by `element_get` and `type_get`,
//! saved, undone, and shared between projects through a file.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn house() -> Session {
    let mut s = Session::default();
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/casa_simples.ccad");
    run(&mut s, "project_open", json!({"path": sample}));
    s
}

fn first(s: &mut Session, category: &str) -> u64 {
    run(s, "elements_list", json!({"category": category}))[0]["id"].as_u64().unwrap()
}

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("ccad-params-{}-{name}", std::process::id()))
}

#[test]
fn instance_values_are_set_shown_saved_and_undone() {
    let mut s = house();
    let created = run(
        &mut s,
        "parameter_create",
        json!({"name": "Fire zone", "categories": ["wall", "door"], "group": "Safety"}),
    );
    assert_eq!(created["kind"], "text");
    run(&mut s, "parameter_create", json!({"name": "Load bearing", "kind": "yes_no", "categories": ["wall"]}));
    let wall = first(&mut s, "wall");
    let out = run(&mut s, "element_get", json!({"id": wall}));
    assert_eq!(out["parameters"], json!({"Fire zone": null, "Load bearing": null}));

    run(&mut s, "element_set", json!({"id": wall, "parameters": {"fire zone": "Z1", "Load bearing": true}}));
    let out = run(&mut s, "element_get", json!({"id": wall}));
    assert_eq!(out["parameters"], json!({"Fire zone": "Z1", "Load bearing": true}));

    let path = temp("instance.ccad");
    run(&mut s, "project_save", json!({"path": path}));
    let mut again = Session::default();
    run(&mut again, "project_open", json!({"path": path}));
    assert_eq!(run(&mut again, "element_get", json!({"id": wall}))["parameters"]["Fire zone"], "Z1");
    let _ = std::fs::remove_file(&path);

    // null removes a value; undo brings it back.
    run(&mut s, "element_set", json!({"id": wall, "parameters": {"Fire zone": null}}));
    assert_eq!(run(&mut s, "element_get", json!({"id": wall}))["parameters"]["Fire zone"], Value::Null);
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "element_get", json!({"id": wall}))["parameters"]["Fire zone"], "Z1");

    // Many at once.
    let door = first(&mut s, "door");
    run(&mut s, "elements_set", json!({"ids": [wall, door], "parameters": {"Fire zone": "Z2"}}));
    assert_eq!(run(&mut s, "element_get", json!({"id": door}))["parameters"]["Fire zone"], "Z2");
}

#[test]
fn values_are_checked_against_the_parameter() {
    let mut s = house();
    run(&mut s, "parameter_create", json!({"name": "Width class", "kind": "integer", "categories": ["door"]}));
    run(&mut s, "parameter_create", json!({"name": "Supplier", "categories": ["wall"], "by_type": true}));
    let (wall, door) = (first(&mut s, "wall"), first(&mut s, "door"));
    let refused = [
        json!({"id": door, "parameters": {"Width class": "wide"}}),
        json!({"id": door, "parameters": {"Width class": 1.5}}),
        // Not a parameter of walls.
        json!({"id": wall, "parameters": {"Width class": 1}}),
        // A type parameter goes to the type.
        json!({"id": wall, "parameters": {"Supplier": "ACME"}}),
        json!({"id": wall, "parameters": {"Nothing": "x"}}),
    ];
    for args in refused {
        assert!(s.execute("element_set", args.clone()).is_err(), "{args}");
    }
    run(&mut s, "element_set", json!({"id": door, "parameters": {"Width class": 3}}));
    // Names are unique, a category is needed, kinds are known.
    assert!(s.execute("parameter_create", json!({"name": "supplier", "categories": ["door"]})).is_err());
    assert!(s.execute("parameter_create", json!({"name": "X", "categories": []})).is_err());
    assert!(s.execute("parameter_create", json!({"name": "X", "kind": "money", "categories": ["door"]})).is_err());
}

#[test]
fn type_values_and_deleting_and_narrowing_parameters() {
    let mut s = house();
    run(&mut s, "parameter_create", json!({"name": "Supplier", "categories": ["wall", "door"], "by_type": true}));
    run(&mut s, "parameter_create", json!({"name": "Zone", "categories": ["wall", "door"]}));
    let (wall, door) = (first(&mut s, "wall"), first(&mut s, "door"));
    let wall_type = run(&mut s, "element_get", json!({"id": wall}))["type"]["id"].clone();
    run(&mut s, "type_set", json!({"type": wall_type, "parameters": {"Supplier": "ACME"}}));
    let t = run(&mut s, "type_get", json!({"type": wall_type}));
    assert_eq!(t["parameters"]["Supplier"], "ACME");
    assert!(t["info"].get("params").is_none(), "{t}");
    assert!(s.execute("type_set", json!({"type": wall_type, "info": {"params": {}}})).is_err());

    run(&mut s, "elements_set", json!({"ids": [wall, door], "parameters": {"Zone": "A"}}));
    // Taking walls away from the parameter drops the walls' values only.
    run(&mut s, "parameter_set", json!({"parameter": "Zone", "categories": ["door"], "name": "Area zone"}));
    assert!(run(&mut s, "element_get", json!({"id": wall}))["parameters"].get("Area zone").is_none());
    assert_eq!(run(&mut s, "element_get", json!({"id": door}))["parameters"]["Area zone"], "A");

    let out = run(&mut s, "parameter_delete", json!({"parameter": "Supplier"}));
    assert_eq!(out["types"], 1);
    assert!(run(&mut s, "type_get", json!({"type": wall_type}))["parameters"].get("Supplier").is_none());
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "type_get", json!({"type": wall_type}))["parameters"]["Supplier"], "ACME");
    assert_eq!(run(&mut s, "parameters_list", json!({})).as_array().unwrap().len(), 2);
}

#[test]
fn parameters_are_shared_through_a_file() {
    let mut s = house();
    run(&mut s, "parameter_create", json!({"name": "Fire zone", "categories": ["wall"], "pset": "Pset_Safety"}));
    run(&mut s, "parameter_create", json!({"name": "Area", "kind": "area", "categories": ["room"]}));
    let path = temp("shared.json");
    assert_eq!(run(&mut s, "parameters_export", json!({"path": path}))["parameters"], 2);

    let mut other = house();
    run(&mut other, "parameter_create", json!({"name": "area", "kind": "number", "categories": ["floor"]}));
    let out = run(&mut other, "parameters_import", json!({"path": path}));
    assert_eq!(out["added"], json!(["Fire zone"]));
    assert_eq!(out["skipped"], json!(["Area"]));
    let list = run(&mut other, "parameters_list", json!({}));
    let fire = list.as_array().unwrap().iter().find(|x| x["name"] == "Fire zone").unwrap();
    assert_eq!(fire["pset"], "Pset_Safety");
    let original = run(&mut s, "parameters_list", json!({}));
    assert_eq!(fire["uid"], original[0]["uid"]);
    // Importing again adds nothing.
    assert_eq!(run(&mut other, "parameters_import", json!({"path": path}))["added"], json!([]));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn schedules_show_filter_and_total_parameters_until_they_are_deleted() {
    let mut s = house();
    run(&mut s, "parameter_create", json!({"name": "Zone", "categories": ["wall"]}));
    run(&mut s, "parameter_create", json!({"name": "Panels", "kind": "integer", "categories": ["wall"]}));
    let walls: Vec<u64> = run(&mut s, "elements_list", json!({"category": "wall"}))
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["id"].as_u64().unwrap())
        .collect();
    assert!(walls.len() >= 2);
    run(&mut s, "elements_set", json!({"ids": walls, "parameters": {"Zone": "B", "Panels": 2}}));
    run(&mut s, "element_set", json!({"id": walls[0], "parameters": {"Zone": "A", "Panels": 5}}));
    let view = run(&mut s, "view_create", json!({"kind": "schedule", "category": "wall"}))["id"].clone();
    let got = run(&mut s, "schedule_get", json!({"view": view}));
    assert!(got["available"].as_array().unwrap().contains(&json!("Zone")), "{got}");

    let def = json!({
        "view": view,
        "fields": ["Mark", "Zone", "Panels"],
        "filters": [{"field": "Zone", "op": "equals", "value": "A"}],
        "columns": [{"field": "Panels", "total": true}],
    });
    run(&mut s, "schedule_set", def);
    let got = run(&mut s, "schedule_get", json!({"view": view}));
    assert_eq!(got["fields"], json!(["Mark", "Zone", "Panels"]));
    assert_eq!(got["filters"][0]["field"], "Zone");
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert_eq!(table["headers"][1], "Zone");
    assert_eq!(table["rows"].as_array().unwrap().len(), 1, "{table}");
    assert_eq!(table["rows"][0]["cells"][1], "A");
    assert_eq!(table["totals"][2], "5");

    // Without the filter every wall shows and the panels add up.
    run(&mut s, "schedule_set", json!({"view": view, "filters": []}));
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    let expected = 5 + 2 * (walls.len() - 1);
    assert_eq!(table["totals"][2], expected.to_string());

    // Deleting a parameter takes its column away; undo brings it back.
    run(&mut s, "parameter_delete", json!({"parameter": "Panels"}));
    assert_eq!(run(&mut s, "schedule_get", json!({"view": view}))["fields"], json!(["Mark", "Zone"]));
    assert!(run(&mut s, "schedule_get", json!({"view": view}))["columns"].as_array().unwrap().len() == 2);
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "schedule_get", json!({"view": view}))["fields"], json!(["Mark", "Zone", "Panels"]));
    // A parameter of another category is not a field of wall schedules.
    run(&mut s, "parameter_create", json!({"name": "Swing", "categories": ["door"]}));
    assert!(s.execute("schedule_set", json!({"view": view, "fields": ["Mark", "Swing"]})).is_err());
}

#[test]
fn tags_write_parameters_by_name() {
    let mut s = house();
    run(&mut s, "parameter_create", json!({"name": "Fire rating", "categories": ["door"]}));
    let door = first(&mut s, "door");
    run(&mut s, "element_set", json!({"id": door, "parameters": {"Fire rating": "EI 30"}}));
    let plan = run(&mut s, "views_list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["category"] == "floor_plan")
        .map(|v| v["id"].as_u64().unwrap())
        .unwrap();
    let style = json!({"lines": [{"text": "{Mark} {fire rating}", "size": 2.5}]});
    let ty = run(&mut s, "tag_type_create", json!({"target": "door", "name": "Rated", "style": style}))["id"].clone();
    run(&mut s, "view_set", json!({"view": plan, "tag_types": {"door": ty}}));
    let texts = run(&mut s, "tag_get", json!({"view": plan, "id": door}))["texts"].clone();
    let text = texts[0].as_str().unwrap();
    assert!(text.ends_with("EI 30"), "{texts}");
}
