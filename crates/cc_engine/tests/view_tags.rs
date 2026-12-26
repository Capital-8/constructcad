//! Tags of doors, windows and walls in elevations and sections, and of walls
//! in floor plans (issue #775): off until `view_set` `tagged` asks for them,
//! only on what the view shows, and adjusted by `tag_set` as in plans.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ViewId;
use cc_engine::Session;
use cc_views::{Prim, TagHandle};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

struct House {
    s: Session,
    walls: Vec<u64>,
    door: u64,
    window: u64,
    south: u64,
}

/// Walls 8 x 6 m, 3 m high, the south one with a door (middle x = 2) and a window (6).
fn house() -> House {
    let mut s = Session::default();
    let corners = [[0.0, 0.0], [8.0, 0.0], [8.0, 6.0], [0.0, 6.0]];
    let walls: Vec<u64> = (0..4)
        .map(|i| {
            let (start, end) = (corners[i], corners[(i + 1) % 4]);
            id(&run(&mut s, "wall_create", json!({"start": start, "end": end, "height": 3.0})))
        })
        .collect();
    let door = id(&run(&mut s, "door_create", json!({"wall": walls[0], "offset": 2.0})));
    let window = id(&run(&mut s, "window_create", json!({"wall": walls[0], "offset": 6.0})));
    run(&mut s, "element_set", json!({"id": door, "mark": "D01"}));
    run(&mut s, "element_set", json!({"id": window, "mark": "W05"}));
    let wall_type = run(&mut s, "element_get", json!({"id": walls[0]}))["type"]["id"].clone();
    run(&mut s, "type_set", json!({"type": wall_type, "info": {"type_mark": "P1"}}));
    let south = s
        .project()
        .views
        .values()
        .find(|v| matches!(v.kind, cc_core::ViewKind::Elevation { direction: cc_core::Direction::South }))
        .unwrap()
        .id
        .0;
    House { s, walls, door, window, south }
}

fn tag(s: &mut Session, view: u64, element: u64) -> Option<TagHandle> {
    s.drawing(ViewId(view)).unwrap().tags.iter().find(|t| t.element.0 == element).copied()
}

fn writes(s: &mut Session, view: u64, what: &str) -> usize {
    let d = s.drawing(ViewId(view)).unwrap();
    d.prims.iter().filter(|p| matches!(p, Prim::Text { text, .. } if text == what)).count()
}

fn all_on() -> Value {
    json!({"door": true, "window": true, "wall": true})
}

#[test]
fn elevations_tag_the_openings_and_walls_they_show() {
    let House { mut s, walls, door, window, south } = house();
    assert!(s.drawing(ViewId(south)).unwrap().tags.is_empty(), "off by default");
    assert_eq!(
        run(&mut s, "view_get", json!({"view": south}))["tagged"],
        json!({"door": false, "window": false, "wall": false})
    );
    run(&mut s, "view_set", json!({"view": south, "tagged": all_on()}));
    // The door and the window in the middle of their openings.
    let (d, w) = (tag(&mut s, south, door).unwrap(), tag(&mut s, south, window).unwrap());
    let middle = |s: &mut Session, id: u64| {
        s.geometry();
        let g = s.geom().walls.values().find(|g| g.element.0 == walls[0]).unwrap();
        let o = g.openings.iter().find(|o| o.element.0 == id).unwrap();
        (o.z0 + o.z1) / 2.0
    };
    assert!((d.center.y - middle(&mut s, door)).abs() < 1e-9, "{d:?}");
    assert!((w.center.y - middle(&mut s, window)).abs() < 1e-9, "{w:?}");
    assert!(((d.center.x - w.center.x).abs() - 4.0).abs() < 1e-9);
    assert_eq!((writes(&mut s, south, "D01"), writes(&mut s, south, "W05")), (1, 1));
    // The south wall between them, off both; the walls behind or edge-on have none.
    let wall = tag(&mut s, south, walls[0]).unwrap();
    for o in [d, w] {
        assert!((wall.center.x - o.center.x).abs() > 0.4 || (wall.center.y - o.center.y).abs() > 0.4, "{wall:?}");
    }
    assert_eq!(writes(&mut s, south, "P1"), 1);
    assert!(walls[1..].iter().all(|w| tag(&mut s, south, *w).is_none()));
    // The marks are live.
    run(&mut s, "element_set", json!({"id": door, "mark": "D02"}));
    assert_eq!((writes(&mut s, south, "D01"), writes(&mut s, south, "D02")), (0, 1));
    // One target off leaves the others.
    run(&mut s, "view_set", json!({"view": south, "tagged": {"wall": false}}));
    assert!(tag(&mut s, south, walls[0]).is_none() && tag(&mut s, south, door).is_some());
    // The other elevations see the south wall's inside or nothing of it.
    let north = run(&mut s, "views_list", json!({"category": "elevation"}));
    for v in north.as_array().unwrap().iter().map(id).filter(|v| *v != south).collect::<Vec<_>>() {
        run(&mut s, "view_set", json!({"view": v, "tagged": all_on()}));
        assert!(tag(&mut s, v, door).is_none() && tag(&mut s, v, walls[0]).is_none());
    }
}

#[test]
fn what_stands_behind_something_gets_no_tag() {
    let House { mut s, door, window, south, .. } = house();
    run(&mut s, "view_set", json!({"view": south, "tagged": all_on()}));
    // A garden wall in front of the window hides it, and its tag.
    let garden = id(&run(&mut s, "wall_create", json!({"start": [4.5, -3.0], "end": [7.5, -3.0], "height": 3.0})));
    assert!(tag(&mut s, south, window).is_none() && tag(&mut s, south, door).is_some());
    let got = run(&mut s, "tag_get", json!({"view": south, "id": window}));
    assert_eq!((&got["drawn"], &got["texts"]), (&json!(false), &json!(["W05"])));
    // Hidden in the view, the garden wall hides nothing.
    run(&mut s, "element_hide_in_view", json!({"view": south, "ids": [garden]}));
    assert!(tag(&mut s, south, window).is_some() && tag(&mut s, south, garden).is_none());
    // Half as high, it leaves the top of the window: the tag goes there.
    run(&mut s, "element_hide_in_view", json!({"view": south, "ids": [garden], "hidden": false}));
    let home = {
        run(&mut s, "element_set", json!({"id": garden, "params": {"height": 0.5}}));
        tag(&mut s, south, window).unwrap().center
    };
    run(&mut s, "element_set", json!({"id": garden, "params": {"height": 1.7}}));
    let up = tag(&mut s, south, window).unwrap().center;
    assert!(up.y > 1.7 && up.y > home.y, "{home} {up}");
}

#[test]
fn tag_set_adjusts_them_as_in_plans() {
    let House { mut s, walls, door, south, .. } = house();
    run(&mut s, "view_set", json!({"view": south, "tagged": all_on()}));
    let home = tag(&mut s, south, door).unwrap().center;
    run(&mut s, "tag_set", json!({"view": south, "ids": [door], "delta": [0.0, 2.0]}));
    let moved = tag(&mut s, south, door).unwrap();
    assert!((moved.center - home - glam::DVec2::new(0.0, 2.0)).length() < 1e-9);
    // Another tag type, for one door and for the view.
    let ty = id(&run(
        &mut s,
        "tag_type_create",
        json!({"target": "door", "name": "Code", "style": {"lines": [{"text": "no. {Mark}", "size": 2.5}]}}),
    ));
    run(&mut s, "view_set", json!({"view": south, "tag_types": {"door": ty}}));
    assert_eq!(writes(&mut s, south, "no. D01"), 1);
    run(&mut s, "tag_set", json!({"view": south, "ids": [door, walls[0]], "hidden": true}));
    assert!(tag(&mut s, south, door).is_none() && tag(&mut s, south, walls[0]).is_none());
    run(&mut s, "tag_set", json!({"view": south, "ids": [door], "reset": true}));
    assert_eq!(tag(&mut s, south, door).unwrap().center, home);
    // Elevations have no tags of rooms, nor plans doors to turn on.
    let plan = id(&run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]);
    for (name, args) in [
        ("view_set", json!({"view": south, "tagged": {"room": true}})),
        ("view_set", json!({"view": plan, "tagged": {"door": true}})),
        ("view_set", json!({"view": south, "tag_types": {"room": ty}})),
        ("tag_type_create", json!({"target": "roof"})),
    ] {
        assert!(s.execute(name, args.clone()).is_err(), "{name} {args}");
    }
}

#[test]
fn sections_and_floor_plans_tag_walls() {
    let House { mut s, walls, door, .. } = house();
    // Looking south from inside: the south wall, its door seen; the cut walls edge-on.
    let mut looks = |start: [f64; 2], end: [f64; 2]| -> Vec<bool> {
        let args = json!({"kind": "section", "start": start, "end": end, "depth": 5.0});
        let v = id(&run(&mut s, "view_create", args));
        run(&mut s, "view_set", json!({"view": v, "tagged": all_on()}));
        [door, walls[0], walls[1], walls[2]].map(|e| tag(&mut s, v, e).is_some()).into()
    };
    let (seen, other) = (looks([9.0, 3.0], [-1.0, 3.0]), looks([-1.0, 3.0], [9.0, 3.0]));
    let (south, north) = (vec![true, true, false, false], vec![false, false, false, true]);
    assert!((seen == south && other == north) || (seen == north && other == south), "{seen:?} {other:?}");
    // In a plan each wall is tagged beside its face, off its openings.
    let plan = id(&run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]);
    assert!(tag(&mut s, plan, walls[0]).is_none());
    run(&mut s, "view_set", json!({"view": plan, "tagged": {"wall": true}}));
    assert_eq!(writes(&mut s, plan, "P1"), 4);
    let t = tag(&mut s, plan, walls[0]).unwrap();
    assert!((2.4..5.6).contains(&t.center.x) && t.center.y.abs() > t.half.y, "{t:?}");
}
