//! Zones of rooms: created with rooms, changed, listed with their area and
//! volume, scheduled, exported to IFC, repaired and deleted.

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

/// A session with two rooms: a 4 × 3 m and a 2 × 3 m room, 2.5 m high.
fn two_rooms() -> (Session, u64, u64) {
    let mut s = Session::default();
    let walls =
        [([0.0, 0.0], [6.0, 0.0]), ([6.0, 0.0], [6.0, 3.0]), ([6.0, 3.0], [0.0, 3.0]), ([0.0, 3.0], [0.0, 0.0])];
    for (a, b) in walls.into_iter().chain([([4.0, 0.0], [4.0, 3.0])]) {
        run(&mut s, "wall_create", json!({"start": a, "end": b}));
    }
    let a = run(&mut s, "room_create", json!({"point": [2.0, 1.5], "name": "Living", "height": 2.5}));
    let b = run(&mut s, "room_create", json!({"point": [5.0, 1.5], "name": "Bed", "height": 2.5}));
    (s, a["id"].as_u64().unwrap(), b["id"].as_u64().unwrap())
}

#[test]
fn zones_group_rooms_with_their_area_and_volume() {
    let (mut s, living, bed) = two_rooms();
    let social = run(&mut s, "zone_create", json!({"name": "Social", "number": "Z1", "rooms": [living]}));
    assert_eq!(social["rooms"].as_array().unwrap().len(), 1);
    let area = social["area"].as_f64().unwrap();
    assert!(area > 0.0 && area < 12.0, "{social}");
    assert!((social["volume"].as_f64().unwrap() - area * 2.5).abs() < 1e-9);
    // Names are unique; rooms must be rooms.
    assert_eq!(fails(&mut s, "zone_create", json!({"name": "social"})), ErrorCode::Rejected);
    assert_eq!(fails(&mut s, "zone_create", json!({"name": " "})), ErrorCode::InvalidArguments);
    let wall = run(&mut s, "elements_list", json!({"category": "wall"}))[0]["id"].as_u64().unwrap();
    assert_eq!(fails(&mut s, "zone_create", json!({"name": "X", "rooms": [wall]})), ErrorCode::InvalidArguments);

    // A room moves from one zone to another; another leaves.
    run(&mut s, "zone_create", json!({"name": "Private", "rooms": [bed], "color": [10, 20, 30]}));
    let social = run(&mut s, "zone_set", json!({"zone": "Z1", "add": [bed], "description": "Day use"}));
    assert_eq!(social["rooms"].as_array().unwrap().len(), 2);
    let zones = run(&mut s, "zones_list", json!({}));
    assert_eq!(zones[1]["rooms"], json!([]));
    assert_eq!(zones[1]["color"], json!([10, 20, 30]));
    run(&mut s, "zone_set", json!({"zone": "Social", "remove": [living]}));
    // element_set takes the zone by name.
    run(&mut s, "element_set", json!({"id": living, "params": {"zone": "Private"}}));
    let got = run(&mut s, "element_get", json!({"id": living}));
    assert_eq!(got["params"]["zone"], zones[1]["id"], "{got}");

    // Room schedules have a zone column.
    let sched = run(&mut s, "view_create", json!({"kind": "schedule", "category": "room"}))["id"].as_u64().unwrap();
    run(&mut s, "schedule_set", json!({"view": sched, "fields": ["Name", "RoomZone"]}));
    let rows = run(&mut s, "schedule_table", json!({"view": sched}));
    let text = rows.to_string();
    assert!(text.contains("Private") && text.contains("Social"), "{text}");

    // IFC: one IfcZone per zone with rooms.
    let ifc = cc_ifc::export(s.project(), &cc_ifc::ExportOptions::default());
    assert_eq!(ifc.matches("IFCZONE(").count(), 2);

    // Deleting a zone leaves its rooms in none, in one undo step.
    let out = run(&mut s, "zone_delete", json!({"zone": "Social"}));
    assert_eq!(out["rooms"], 1);
    assert_eq!(run(&mut s, "zones_list", json!({})).as_array().unwrap().len(), 1);
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "zones_list", json!({}))[0]["rooms"].as_array().unwrap().len(), 1);
}

#[test]
fn files_with_broken_zones_are_repaired() {
    let (mut s, living, _) = two_rooms();
    run(&mut s, "zone_create", json!({"name": "Social", "rooms": [living]}));
    let mut p = s.project().clone();
    p.zones[0].name = String::new();
    let text = cc_core::to_ron(&p).unwrap();
    let (back, fixes) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert!(fixes >= 2, "{fixes}");
    assert!(back.zones.is_empty());
    assert!(back.room_zone(cc_core::ElementId(living)).is_none());
}
