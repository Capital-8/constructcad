//! The Mirror tool (issue #677): a mirrored copy is the mirror image of the
//! original, not a copy moved across the axis. Components flip and turn
//! (θ → 2α − θ), doors and windows swap their hand, walls are walked the
//! other way.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, PlanTransform};
use cc_engine::Session;
use glam::{DVec2, DVec3};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

fn point(v: &Value) -> DVec2 {
    DVec2::new(f(&v[0]), f(&v[1]))
}

/// An asymmetric piece: a block off to the right of and in front of the insertion point.
fn bench(s: &mut Session) -> Value {
    let def = json!({
        "params": [],
        "items": [
            {"name": "Seat", "shape": {"Box": {
                "x": "0", "y": "0", "z": "0", "width": "1.0", "depth": "0.2", "height": "0.4"
            }}},
            {"name": "Arm", "shape": {"Box": {
                "x": "0", "y": "0.2", "z": "0", "width": "0.2", "depth": "0.5", "height": "0.6"
            }}}
        ]
    });
    run(s, "component_create", json!({"name": "Bench", "def": def}))
}

/// The world vertices of the solids of element `id`, rounded and sorted.
fn vertices(s: &mut Session, id: u64) -> Vec<[i64; 3]> {
    let g = s.geometry();
    let mut out: Vec<[i64; 3]> = g
        .solids
        .iter()
        .filter(|x| x.element == ElementId(id))
        .flat_map(|x| x.faces.iter().flat_map(|f| f.verts.iter().copied()))
        .map(|p: DVec3| [(p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64, (p.z * 1e6).round() as i64])
        .collect();
    out.sort();
    out.dedup();
    out
}

fn reflected(points: &[[i64; 3]], t: &PlanTransform) -> Vec<[i64; 3]> {
    let mut out: Vec<[i64; 3]> = points
        .iter()
        .map(|p| {
            let q = t.apply(DVec2::new(p[0] as f64 / 1e6, p[1] as f64 / 1e6));
            [(q.x * 1e6).round() as i64, (q.y * 1e6).round() as i64, p[2]]
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

fn angle_diff(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

#[test]
fn a_mirrored_component_is_the_mirror_image() {
    for (axis, alpha) in [([[0.0, 0.0], [1.0, 0.0]], 0.0), ([[0.0, 0.0], [1.0, 1.0]], 45.0)] {
        let mut s = Session::default();
        let ty = bench(&mut s)["id"].clone();
        let original =
            id(&run(&mut s, "component_place", json!({"type": ty, "position": [2.0, 1.0], "rotation": 30.0})));
        let out = run(&mut s, "elements_mirror", json!({"ids": [original], "axis": axis}));
        let copy = out["created"][0].as_u64().unwrap();
        let t = PlanTransform::mirror_across(point(&json!(axis[0])), point(&json!(axis[1])) - point(&json!(axis[0])));
        let got = run(&mut s, "element_get", json!({"id": copy}))["params"].clone();
        // The insertion point goes across the axis, the rotation turns to 2α − θ, and it is flipped.
        assert!(point(&got["position"]).distance(t.apply(DVec2::new(2.0, 1.0))) < 1e-9, "{got}");
        assert!(angle_diff(f(&got["rotation_deg"]), 2.0 * alpha - 30.0) < 1e-9, "{alpha}: {got}");
        assert_eq!(got["mirrored"], json!(true), "{got}");
        // Its solids are the mirror image of the original's.
        let before = vertices(&mut s, original);
        assert!(!before.is_empty());
        assert_eq!(vertices(&mut s, copy), reflected(&before, &t), "axis at {alpha}°");

        // Mirrored back in place, the copy is the original again, unflipped.
        run(&mut s, "elements_mirror", json!({"ids": [copy], "axis": axis, "copy": false}));
        let back = run(&mut s, "element_get", json!({"id": copy}))["params"].clone();
        assert!(back.get("mirrored").is_none_or(|m| m == &json!(false)), "{back}");
        assert!(angle_diff(f(&back["rotation_deg"]), 30.0) < 1e-9, "{back}");
        assert_eq!(vertices(&mut s, copy), before);
    }
}

#[test]
fn a_mirrored_component_keeps_its_hotspots_and_saves() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    let original = id(&run(&mut s, "component_place", json!({"type": ty, "position": [2.0, 1.0], "rotation": 30.0})));
    let copy = run(&mut s, "elements_mirror", json!({"ids": [original], "axis": [[0.0, 0.0], [0.0, 1.0]]}))["created"]
        [0]
    .as_u64()
    .unwrap();
    // The flag goes through the file.
    let text = cc_core::to_ron(s.project()).unwrap();
    let loaded = cc_core::from_ron(&text).unwrap();
    let Some(cc_core::ElementKind::Component(c)) = loaded.element(ElementId(copy)).map(|e| &e.kind) else {
        panic!("no copy")
    };
    assert!(c.mirrored);
    // World and local points of a flipped component go back and forth.
    let local = DVec2::new(0.3, 0.7);
    assert!(c.to_local(c.to_world(local)).distance(local) < 1e-12);
    // The local y of a flipped component points the other way.
    let world_y = c.direction_to_world(DVec2::Y);
    let rot = DVec2::from_angle(c.rotation_deg.to_radians());
    assert!(world_y.distance(-rot.perp()) < 1e-12, "{world_y}");
}

fn hosted(s: &mut Session, door: u64) -> (u64, f64, bool, bool) {
    let p = run(s, "element_get", json!({"id": door}))["params"].clone();
    let flag = |k: &str| p[k].as_bool().unwrap_or(false);
    (p["host"].as_u64().unwrap(), f(&p["offset"]), flag("flip_facing"), flag("flip_hand"))
}

#[test]
fn a_door_mirrored_alone_swaps_its_hand() {
    let mut s = Session::default();
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [6.0, 0.0]})));
    let door = id(&run(&mut s, "door_create", json!({"wall": wall, "offset": 1.5})));
    assert_eq!(hosted(&mut s, door), (wall, 1.5, false, false));
    // Copied across an axis across the wall: on the same wall, the other jamb.
    let copy = run(&mut s, "elements_mirror", json!({"ids": [door], "axis": [[3.0, -1.0], [3.0, 1.0]]}))["created"][0]
        .as_u64()
        .unwrap();
    let (host, offset, facing, hand) = hosted(&mut s, copy);
    assert_eq!((host, facing, hand), (wall, false, true));
    assert!((offset - 4.5).abs() < 1e-9, "{offset}");
    // Mirrored in place (no copy): it moves along the wall and swaps its hand.
    run(&mut s, "elements_mirror", json!({"ids": [door], "axis": [[2.0, -1.0], [2.0, 1.0]], "copy": false}));
    let (host, offset, facing, hand) = hosted(&mut s, door);
    assert_eq!((host, facing, hand), (wall, false, true));
    assert!((offset - 2.5).abs() < 1e-9, "{offset}");
    // Onto a wall running the other way, a translated copy keeps facing and
    // hinging where it did in the world.
    let back = id(&run(&mut s, "wall_create", json!({"start": [6.0, 3.0], "end": [0.0, 3.0]})));
    let copy =
        run(&mut s, "elements_copy", json!({"ids": [door], "delta": [0.0, 3.0]}))["created"][0].as_u64().unwrap();
    let (host, offset, facing, hand) = hosted(&mut s, copy);
    assert_eq!((host, facing, hand), (back, true, false));
    assert!((offset - 3.5).abs() < 1e-9, "{offset}");
}

#[test]
fn a_wall_mirrored_with_its_door_runs_the_other_way() {
    let mut s = Session::default();
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [4.0, 0.0]})));
    let door = id(&run(&mut s, "door_create", json!({"wall": wall, "offset": 1.0})));
    let out = run(&mut s, "elements_mirror", json!({"ids": [wall], "axis": [[5.0, 0.0], [5.0, 1.0]]}));
    let created: Vec<u64> = out["created"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(created.len(), 2, "{out}");
    let w = created
        .iter()
        .copied()
        .find(|i| *i != door && run(&mut s, "element_get", json!({"id": i}))["category"] == "wall");
    let w = w.unwrap_or_else(|| panic!("no wall copy in {out}"));
    let p = run(&mut s, "element_get", json!({"id": w}))["params"].clone();
    // The image of (0,0)-(4,0) is (10,0)-(6,0), walked from (6,0) so its exterior (left) side stays the image of the original's.
    assert!(point(&p["start"]).distance(DVec2::new(6.0, 0.0)) < 1e-9, "{p}");
    assert!(point(&p["end"]).distance(DVec2::new(10.0, 0.0)) < 1e-9, "{p}");
    let d = created.iter().copied().find(|i| *i != w).unwrap();
    let (host, offset, facing, hand) = hosted(&mut s, d);
    // The door's center (1,0) goes to (9,0): 3 m from the new start, on the same side, the other jamb.
    assert_eq!((host, facing, hand), (w, false, true));
    assert!((offset - 3.0).abs() < 1e-9, "{offset}");
}
