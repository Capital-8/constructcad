//! Sweeps on walls (issue #571): moldings that follow a wall's face, stop at
//! its openings and miter with those of the walls it meets, and reveals cut
//! into the wall.

use cc_core::{ElementId, ElementKind};
use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, args: Value) -> ErrorCode {
    s.execute("wall_sweep_create", args).expect_err("should fail").code
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

fn derived(s: &mut Session, id: u64, key: &str) -> f64 {
    run(s, "element_get", json!({"id": id}))["derived"][key].as_f64().unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn wall(s: &mut Session, a: [f64; 2], b: [f64; 2]) -> u64 {
    id(&run(s, "wall_create", json!({"start": a, "end": b, "height": 3.0})))
}

/// A strip 5 cm deep and 10 cm tall.
fn strip(s: &mut Session) -> u64 {
    let profile = json!([[0, 0], [0.05, 0], [0.05, 0.1], [0, 0.1]]);
    id(&run(s, "sweep_type_create", json!({"name": "Strip", "profile": profile})))
}

fn sweeps(s: &mut Session, args: Value) -> Vec<u64> {
    let made = run(s, "wall_sweep_create", args);
    made["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()
}

fn thickness(s: &Session, wall: u64) -> f64 {
    s.project().thickness_of(s.project().element(ElementId(wall)).unwrap())
}

#[test]
fn moldings_miter_at_the_corner_inside_and_outside() {
    let mut s = Session::default();
    let ty = strip(&mut s);
    // Walking east, then north: the left (exterior) faces are inside the corner.
    let (a, b) = (wall(&mut s, [0.0, 0.0], [5.0, 0.0]), wall(&mut s, [5.0, 0.0], [5.0, 4.0]));
    let half = thickness(&s, a) * 0.5;
    for (side, k) in [("exterior", -1.0), ("interior", 1.0)] {
        let ids = sweeps(&mut s, json!({"walls": [a, b], "side": side, "height": 1.0, "type": ty}));
        assert_eq!(ids.len(), 2);
        // To the corner of the faces, and the strip's middle 2.5 cm farther.
        for (sweep, axis) in ids.iter().zip([5.0, 4.0]) {
            assert!(close(derived(&mut s, *sweep, "length"), axis + k * half), "{side}");
            let volume = derived(&mut s, *sweep, "volume");
            assert!(close(volume, 0.05 * 0.1 * (axis + k * (half + 0.025))), "{side}: {volume}");
        }
    }
    // Alone at its height, one ends square.
    let alone = sweeps(&mut s, json!({"walls": [a], "side": "exterior", "height": 2.0, "type": ty}))[0];
    assert!(close(derived(&mut s, alone, "volume"), 0.005 * (5.0 - half)));
}

#[test]
fn a_baseboard_stops_at_doors_and_abutting_walls() {
    let mut s = Session::default();
    let ty = strip(&mut s);
    let a = wall(&mut s, [0.0, 0.0], [6.0, 0.0]);
    run(&mut s, "door_create", json!({"wall": a, "offset": 1.5}));
    let width = s.project().elements.values().find(|e| matches!(e.kind, ElementKind::Door(_))).unwrap().type_id;
    let (width, door_height) = s.project().element_type(width).unwrap().opening_size().unwrap();
    let low = sweeps(&mut s, json!({"walls": [a], "side": "both", "type": ty}));
    let high = sweeps(&mut s, json!({"walls": [a], "height": door_height + 0.1, "type": ty}))[0];
    for sweep in &low {
        assert!(close(derived(&mut s, *sweep, "length"), 6.0 - width));
        assert!(close(derived(&mut s, *sweep, "volume"), 0.005 * (6.0 - width)));
    }
    assert!(close(derived(&mut s, high, "length"), 6.0), "above the door it runs on");
    // A partition on the left face takes its thickness off that side only.
    let b = wall(&mut s, [4.0, 0.0], [4.0, 3.0]);
    let t = thickness(&s, b);
    assert!(close(derived(&mut s, low[0], "length"), 6.0 - width - t), "left");
    assert!(close(derived(&mut s, low[1], "length"), 6.0 - width), "right");
}

#[test]
fn a_sweep_follows_its_wall_and_goes_with_it() {
    let mut s = Session::default();
    let ty = strip(&mut s);
    let a = wall(&mut s, [0.0, 0.0], [5.0, 0.0]);
    let crown = json!({"walls": [a], "side": "exterior", "height": 0.1, "from_top": true, "type": ty});
    let sweep = sweeps(&mut s, crown)[0];
    let half = thickness(&s, a) * 0.5;
    let path = |s: &Session, id: u64| match &s.project().element(ElementId(id)).unwrap().kind {
        ElementKind::Sweep(w) => (w.path.clone(), w.base_offset),
        other => panic!("{other:?}"),
    };
    let depth = s.doc.undo_depth();
    run(&mut s, "element_set", json!({"id": a, "params": {"end": [8, 0], "height": 4.0}}));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let (p, z) = path(&s, sweep);
    assert!(close(p[1].x, 8.0) && close(p[1].y, half) && close(z, 3.9), "{p:?} {z}");
    // Its own path and height are the wall's.
    assert!(s.execute("element_set", json!({"id": sweep, "params": {"base_offset": 1.0}})).is_err());
    // A copied wall takes a copy, and the parts of a split wall one each.
    let count = |s: &Session, wall: u64| s.project().sweeps_of(ElementId(wall)).count();
    let copies = run(&mut s, "elements_copy", json!({"ids": [a], "delta": [0, 5]}));
    let copy = copies["created"].as_array().unwrap().iter().filter_map(Value::as_u64).find(|i| count(&s, *i) == 1);
    assert!(copy.is_some(), "{copies}");
    let before: Vec<u64> = s.project().walls().map(|(e, _)| e.id.0).collect();
    run(&mut s, "element_split", json!({"id": a, "point": [3, 0]}));
    let part = s.project().walls().map(|(e, _)| e.id.0).find(|w| !before.contains(w)).unwrap();
    assert_eq!((count(&s, a), count(&s, part)), (1, 1));
    assert!(close(derived(&mut s, sweep, "length"), 3.0));
    // Deleted with its wall.
    run(&mut s, "elements_delete", json!({"ids": [a]}));
    assert!(s.project().element(ElementId(sweep)).is_none());
}

#[test]
fn a_reveal_cuts_its_wall() {
    let mut s = Session::default();
    let groove = json!([[0, 0], [0.02, 0], [0.02, 0.04], [0, 0.04]]);
    let ty = id(&run(&mut s, "sweep_type_create", json!({"name": "Groove", "profile": groove})));
    let a = wall(&mut s, [0.0, 0.0], [5.0, 0.0]);
    let whole = derived(&mut s, a, "volume");
    let args = json!({"walls": [a], "side": "exterior", "height": 1.0, "reveal": true, "type": ty});
    let reveal = sweeps(&mut s, args)[0];
    let cut = 5.0 * 0.02 * 0.04;
    assert!(close(derived(&mut s, reveal, "volume"), cut));
    assert!(close(derived(&mut s, a, "volume"), whole - cut));
    // The wall's own solid has the groove, and stays closed; the reveal has no body.
    let geom = s.geometry();
    let solid = geom.solids.iter().find(|x| x.element == ElementId(a)).unwrap();
    assert!(close(solid.volume(), whole - cut), "{} {whole}", solid.volume());
    assert!(!geom.solids.iter().any(|x| x.element == ElementId(reveal)));
    // In a corner it runs through the miter: both walls lose the groove to the corner.
    let b = wall(&mut s, [5.0, 0.0], [5.0, 4.0]);
    let args = json!({"walls": [b], "side": "exterior", "height": 1.0, "reveal": true, "type": ty});
    let second = sweeps(&mut s, args)[0];
    let half = thickness(&s, a) * 0.5;
    for (r, axis) in [(reveal, 5.0), (second, 4.0)] {
        // Inside the corner: the groove's middle is 1 cm into the wall.
        let volume = derived(&mut s, r, "volume");
        assert!(close(volume, 0.0008 * (axis - half + 0.01)), "{volume}");
    }
    // Exported as an opening in the wall.
    let path = std::env::temp_dir().join(format!("cc_reveal_{}.ifc", std::process::id()));
    run(&mut s, "ifc_export", json!({"path": path}));
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(text.matches("ConstructCAD_Reveal").count(), 2);
    assert!(text.contains(".RECESS."));
}

#[test]
fn walls_that_take_no_sweeps_are_refused() {
    let mut s = Session::default();
    let ty = strip(&mut s);
    let a = wall(&mut s, [0.0, 0.0], [5.0, 0.0]);
    let invalid = ErrorCode::InvalidArguments;
    assert_eq!(fails(&mut s, json!({"walls": [a], "height": 3.5, "type": ty})), invalid);
    assert_eq!(fails(&mut s, json!({"walls": [a], "side": "top", "type": ty})), invalid);
    let deep = json!([[0, 0], [0.5, 0], [0.5, 0.1], [0, 0.1]]);
    let deep = id(&run(&mut s, "sweep_type_create", json!({"name": "Deep", "profile": deep})));
    assert_eq!(fails(&mut s, json!({"walls": [a], "height": 1, "reveal": true, "type": deep})), invalid);
    run(&mut s, "element_set", json!({"id": a, "params": {"cross_section": "Slanted", "slant_angle": 10.0}}));
    assert_eq!(fails(&mut s, json!({"walls": [a], "type": ty})), invalid);
}
