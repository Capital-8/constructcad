//! Components on walls and ceilings (issue #634): placed against them, and
//! following them afterwards.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{Component, ComponentHost, ElementId, ElementKind};
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// A shelf 0.2 m deep, its back at y = 0, made for `hosting`.
fn shelf(s: &mut Session, hosting: &str) -> u64 {
    let def = json!({"items": [{"name": "Body", "shape": {"Box": {
        "x": "-0.5", "y": "-0.2", "z": "0", "width": "1", "depth": "0.2", "height": "0.3"
    }}}]});
    let ty = id(&run(s, "component_create", json!({"name": format!("Shelf {hosting}"), "def": def})));
    run(s, "component_hosting_set", json!({"type": ty, "hosting": hosting}));
    ty
}

/// A wall along X from the origin, 4 m long; its thickness.
fn wall(s: &mut Session) -> (u64, f64) {
    let id = id(&run(s, "wall_create", json!({"start": [0, 0], "end": [4, 0]})));
    let p = s.project();
    (id, p.thickness_of(p.element(ElementId(id)).unwrap()))
}

fn component(s: &Session, id: u64) -> Component {
    let Some(ElementKind::Component(c)) = s.project().element(ElementId(id)).map(|e| &e.kind) else { panic!("gone") };
    c.clone()
}

fn stands(s: &Session, id: u64, at: [f64; 2], rotation: f64) {
    let c = component(s, id);
    let turn = (c.rotation_deg - rotation).rem_euclid(360.0);
    assert!(
        c.position.distance(at.into()) < 1e-6 && (turn < 1e-6 || turn > 360.0 - 1e-6),
        "at {} turned {}, not {at:?} turned {rotation}",
        c.position,
        c.rotation_deg
    );
}

#[test]
fn a_component_made_for_walls_goes_against_the_face_at_the_point() {
    let mut s = Session::default();
    let ty = shelf(&mut s, "wall");
    let far = s.execute("component_place", json!({"type": ty, "position": [1, 3]}));
    assert!(far.is_err(), "no wall there");
    let (_, t) = wall(&mut s);
    // Above the wall it faces +Y (turned 180°), below it −Y.
    let up = id(&run(&mut s, "component_place", json!({"type": ty, "position": [1, 0.3]})));
    stands(&s, up, [1.0, t / 2.0], 180.0);
    let down = id(&run(&mut s, "component_place", json!({"type": ty, "position": [3, -0.3]})));
    stands(&s, down, [3.0, -t / 2.0], 0.0);
}

#[test]
fn it_follows_its_wall_and_goes_with_it() {
    let mut s = Session::default();
    let ty = shelf(&mut s, "wall");
    let (w, t) = wall(&mut s);
    let c = id(&run(&mut s, "component_place", json!({"type": ty, "position": [1, 0.3], "base_offset": 1.5})));
    run(&mut s, "elements_move", json!({"ids": [w], "delta": [2, 1]}));
    stands(&s, c, [3.0, 1.0 + t / 2.0], 180.0);
    // The start pulled back along the wall's own line leaves it where it is.
    run(&mut s, "element_set", json!({"id": w, "params": {"start": [0, 1]}}));
    stands(&s, c, [3.0, 1.0 + t / 2.0], 180.0);
    // Walked the other way, the same.
    run(&mut s, "wall_flip", json!({"walls": [w]}));
    let after = component(&s, c);
    assert!(after.position.distance([3.0, 1.0 + t / 2.0].into()) < 1e-6, "{after:?}");
    // Raised with the wall's base.
    run(&mut s, "element_set", json!({"id": w, "params": {"base_offset": 0.5}}));
    assert!((component(&s, c).base_offset - 2.0).abs() < 1e-9);
    // Moved itself, it stays where it was put and still follows.
    run(&mut s, "elements_move", json!({"ids": [c], "delta": [-1, 0]}));
    stands(&s, c, [2.0, 1.0 + t / 2.0], 180.0);
    run(&mut s, "elements_move", json!({"ids": [w], "delta": [0, 1]}));
    stands(&s, c, [2.0, 2.0 + t / 2.0], 180.0);
    run(&mut s, "elements_delete", json!({"ids": [w]}));
    assert!(s.project().element(ElementId(c)).is_none());
    // One undo step brings both back.
    run(&mut s, "undo", json!({}));
    stands(&s, c, [2.0, 2.0 + t / 2.0], 180.0);
}

#[test]
fn a_copied_wall_takes_copies_of_its_components_when_picked_with_it() {
    let mut s = Session::default();
    let ty = shelf(&mut s, "wall");
    let (w, t) = wall(&mut s);
    let c = id(&run(&mut s, "component_place", json!({"type": ty, "position": [1, 0.3]})));
    run(&mut s, "elements_copy", json!({"ids": [w, c], "delta": [0, 5]}));
    let copies: Vec<&Component> = s
        .project()
        .elements
        .values()
        .filter(|e| e.id != ElementId(c))
        .filter_map(|e| match &e.kind {
            ElementKind::Component(x) => Some(x),
            _ => None,
        })
        .collect();
    assert_eq!(copies.len(), 1);
    assert!(copies[0].position.distance([1.0, 5.0 + t / 2.0].into()) < 1e-6);
    assert!(copies[0].host.is_some_and(|h| h.element() != ElementId(w)));
}

#[test]
fn a_component_hangs_from_its_ceiling() {
    let mut s = Session::default();
    let ty = shelf(&mut s, "ceiling");
    let outline = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
    let ceiling = id(&run(&mut s, "ceiling_create", json!({"boundary": outline, "offset": 2.6})));
    let c = id(&run(&mut s, "component_place", json!({"type": ty, "position": [2, 2]})));
    assert!((component(&s, c).base_offset - 2.3).abs() < 1e-9, "its top touches the ceiling");
    run(&mut s, "element_set", json!({"id": ceiling, "params": {"height_offset": 2.4}}));
    assert!((component(&s, c).base_offset - 2.1).abs() < 1e-9);
    assert!(s.execute("component_place", json!({"type": ty, "position": [9, 9]})).is_err());
}

#[test]
fn a_free_component_is_attached_where_it_stands_and_let_go() {
    let mut s = Session::default();
    let ty = shelf(&mut s, "free");
    let (w, _) = wall(&mut s);
    let c = id(&run(&mut s, "component_place", json!({"type": ty, "position": [1, 0.4], "rotation": 30})));
    assert!(component(&s, c).host.is_none());
    run(&mut s, "component_host_set", json!({"elements": [c]}));
    assert!(matches!(component(&s, c).host, Some(ComponentHost::Wall { wall, .. }) if wall == ElementId(w)));
    stands(&s, c, [1.0, 0.4], 30.0);
    run(&mut s, "elements_move", json!({"ids": [w], "delta": [0, 1]}));
    stands(&s, c, [1.0, 1.4], 30.0);
    run(&mut s, "component_host_set", json!({"elements": [c], "detach": true}));
    run(&mut s, "elements_move", json!({"ids": [w], "delta": [0, 1]}));
    stands(&s, c, [1.0, 1.4], 30.0);
}
