//! Supports along pipes (issue #697): where they go, what they follow and
//! how they are counted.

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

/// A pipe of a type without a series, 50 mm across: PVC, 1.5 m between supports.
fn pipe(s: &mut Session, a: [f64; 2], b: [f64; 2], z: [f64; 2]) -> u64 {
    let name = "Test 50";
    if !s.project().types.values().any(|t| t.name == name) {
        let first = s.project().default_type(cc_core::Category::Pipe).unwrap().0;
        run(s, "type_duplicate", json!({"type": first, "name": name}));
        run(s, "type_set", json!({"type": name, "params": {"series": null, "diameter": 0.05}}));
    }
    id(&run(s, "pipe_create", json!({"start": a, "end": b, "offset": z[0], "end_offset": z[1], "type": name})))
}

fn ids(v: &Value) -> Vec<u64> {
    v["supports"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect()
}

fn component(s: &Session, id: u64) -> Component {
    match &s.project().element(ElementId(id)).unwrap_or_else(|| panic!("{id} is gone")).kind {
        ElementKind::Component(c) => c.clone(),
        k => panic!("{k:?}"),
    }
}

/// Where the supports of `pipe` are along it, in order.
fn along(s: &Session, pipe: u64) -> Vec<f64> {
    let mut out: Vec<f64> = s
        .project()
        .components_on(ElementId(pipe))
        .filter_map(|e| match &e.kind {
            ElementKind::Component(c) => match c.host {
                Some(ComponentHost::Pipe { along, .. }) => Some(along),
                _ => None,
            },
            _ => None,
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

#[track_caller]
fn close(got: &[f64], want: &[f64]) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6), "{got:?} {want:?}");
}

#[test]
fn supports_stand_near_the_ends_and_no_farther_apart_than_the_size_allows() {
    let mut s = Session::default();
    let p = pipe(&mut s, [1.0, 2.0], [7.3, 2.0], [2.0, 2.0]);
    let out = run(&mut s, "pipe_supports_create", json!({"pipes": [p]}));
    // 6.0 m between the end ones: four parts of 1.5 m.
    close(&along(&s, p), &[0.15, 1.65, 3.15, 4.65, 6.15]);
    assert_eq!(out["pipes"], json!([{"pipe": p, "count": 5, "spacing": 1.5, "source": "indicative"}]));
    let c = component(&s, ids(&out)[1]);
    assert!((c.position.x - 2.65).abs() < 1e-9 && c.position.y == 2.0 && c.base_offset == 2.0, "{c:?}");
    assert!(c.overrides.values().any(|v| (*v - 0.05).abs() < 1e-12), "the pipe's diameter: {:?}", c.overrides);
    // Again: the same ones in place of the old.
    let again = run(&mut s, "pipe_supports_create", json!({"pipes": [p]}));
    assert_eq!((again["removed"].as_u64(), ids(&again).len(), along(&s, p).len()), (Some(5), 5, 5));
    // Undone in one step.
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert!(along(&s, p).is_empty());
    let out = run(&mut s, "pipe_supports_create", json!({"pipes": [p], "horizontal": 3.0, "end_distance": 0.3}));
    close(&along(&s, p), &[0.3, 3.15, 6.0]);
    assert_eq!(out["pipes"][0]["source"], "given");
}

#[test]
fn valves_branches_and_joints_have_theirs() {
    let mut s = Session::default();
    let p = pipe(&mut s, [0.0, 0.0], [3.0, 0.0], [2.0, 2.0]);
    let on = pipe(&mut s, [3.0, 0.0], [5.0, 0.0], [2.0, 2.0]);
    let branch = pipe(&mut s, [1.0, 0.0], [1.0, 1.0], [2.0, 2.0]);
    run(&mut s, "valve_place", json!({"pipe": p, "distance": 2.0}));
    run(&mut s, "pipe_supports_create", json!({"pipes": [p, on, branch], "end_distance": 0.1}));
    close(&along(&s, p), &[0.1, 1.1, 1.9, 2.1, 2.9]);
    // The joint has the first pipe's; the second goes on from it: 2.0 m in two.
    close(&along(&s, on), &[0.9, 1.9]);
    close(&along(&s, branch), &[0.1, 0.9]);
}

#[test]
fn the_series_table_sets_the_distance_by_size_and_temperature() {
    let mut s = Session::default();
    run(&mut s, "pipe_type_create", json!({"series": "BR-PPR-PN20", "size": "25 mm"}));
    let ty = s.project().types.values().find(|t| s.project().pipe_row(&t.data).is_some()).unwrap().id.0;
    let (series, size) = {
        let (x, r) = s.project().pipe_row(&s.project().element_type(cc_core::ElementTypeId(ty)).unwrap().data).unwrap();
        (x.id.0, r.size.clone())
    };
    let p = id(&run(&mut s, "pipe_create", json!({"start": [0, 0], "end": [2.3, 0], "offset": 2, "type": ty})));
    let rows = json!([
        {"size": size, "horizontal": 0.5, "vertical": 1.0, "temperature": 60},
        {"size": size, "horizontal": 1.0, "vertical": 2.0, "temperature": 20},
    ]);
    run(&mut s, "pipe_series_supports_set", json!({"series": series, "rows": rows}));
    let out = run(&mut s, "pipe_supports_create", json!({"pipes": [p]}));
    assert_eq!((&out["pipes"][0]["source"], &out["pipes"][0]["spacing"]), (&json!("series"), &json!(1.0)));
    close(&along(&s, p), &[0.15, 1.15, 2.15]);
    run(&mut s, "pipe_supports_create", json!({"pipes": [p], "temperature": 45}));
    close(&along(&s, p), &[0.15, 0.65, 1.15, 1.65, 2.15]);
    // Counted by type and size.
    let takeoff = run(&mut s, "pipe_takeoff", json!({}));
    assert_eq!((&takeoff["supports"][0]["count"], &takeoff["supports"][0]["size"]), (&json!(5), &json!(size)));
    // Kept in series files and project files.
    let x = s.project().pipe_series_by_id(cc_core::PipeSeriesId(series)).unwrap().clone();
    let back = cc_core::pipe_file::read_series(&cc_core::pipe_file::write_series(&x)).unwrap();
    assert_eq!(back.supports, x.supports);
    let text = cc_core::to_ron(s.project()).unwrap();
    let (back, repairs) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert_eq!((back.elements == s.project().elements, repairs), (true, 0));
    // Refused: an unknown size, a repeated row, a distance out of range.
    for rows in [
        json!([{"size": "?", "horizontal": 1, "vertical": 1}]),
        json!([{"size": size, "horizontal": 1, "vertical": 1}, {"size": size, "horizontal": 2, "vertical": 1}]),
        json!([{"size": size, "horizontal": 0, "vertical": 1}]),
    ] {
        assert!(s.execute("pipe_series_supports_set", json!({"series": series, "rows": rows})).is_err());
    }
}

#[test]
fn supports_follow_their_pipe_and_go_with_it() {
    let mut s = Session::default();
    let p = pipe(&mut s, [0.0, 0.0], [3.3, 0.0], [2.0, 2.0]);
    let made = ids(&run(&mut s, "pipe_supports_create", json!({"pipes": [p]})));
    // Turned and raised.
    let turned = json!({"start": [0, 0], "end": [0, 3.3], "start_offset": 1, "end_offset": 1});
    run(&mut s, "element_set", json!({"id": p, "params": turned}));
    let c = component(&s, made[1]);
    assert!(c.position.distance(glam::DVec2::new(0.0, 1.65)) < 1e-9 && c.base_offset == 1.0, "{c:?}");
    assert!((c.rotation_deg.rem_euclid(180.0) - 90.0).abs() < 1e-6, "{c:?}");
    // Longer at its start: they stay where they are.
    run(&mut s, "element_set", json!({"id": p, "params": {"start": [0, -1]}}));
    assert!(component(&s, made[1]).position.distance(glam::DVec2::new(0.0, 1.65)) < 1e-9);
    close(&along(&s, p), &[1.15, 2.65, 4.15]);
    // One moved slides along the pipe.
    run(&mut s, "elements_move", json!({"ids": [made[1]], "delta": [0.4, 0.2]}));
    assert!(component(&s, made[1]).position.distance(glam::DVec2::new(0.0, 1.85)) < 1e-9);
    // A larger pipe has larger clamps.
    run(&mut s, "type_set", json!({"type": "Test 50", "params": {"diameter": 0.06}}));
    assert!(component(&s, made[0]).overrides.values().any(|v| (*v - 0.06).abs() < 1e-12));
    // Copied and deleted with it.
    let mut all = made.clone();
    all.push(p);
    run(&mut s, "elements_copy", json!({"ids": all, "delta": [5, 0]}));
    let supports =
        |s: &Session| s.project().elements.values().filter(|e| s.project().is_pipe_support(e.type_id)).count();
    assert_eq!((supports(&s), along(&s, p).len()), (6, 3));
    run(&mut s, "elements_delete", json!({"ids": [p]}));
    assert_eq!(supports(&s), 3);
}

#[test]
fn slabs_hold_the_hangers_and_hide_the_pipe_inside_them() {
    let mut s = Session::default();
    let square = json!([[-1, -1], [4, -1], [4, 1], [-1, 1]]);
    let floor = id(&run(&mut s, "floor_create", json!({"boundary": square, "offset": 3.0})));
    let thick = s.project().thickness_of(s.project().element(ElementId(floor)).unwrap());
    let p = pipe(&mut s, [0.0, 0.0], [3.3, 0.0], [2.5, 2.5]);
    let made = ids(&run(&mut s, "pipe_supports_create", json!({"pipes": [p]})));
    let drop = 3.0 - thick - 2.5;
    assert!(
        component(&s, made[0]).overrides.values().any(|v| (*v - drop).abs() < 1e-9),
        "hung {drop} from the slab {:?}",
        component(&s, made[0])
    );
    let top = s.geometry().components[&ElementId(made[0])].iter().map(|x| x.z1).fold(f64::MIN, f64::max);
    assert!((top - (3.0 - thick)).abs() < 1e-9, "{top}");
    run(&mut s, "pipe_supports_create", json!({"pipes": [p], "max_hanger": 0}));
    let all = along(&s, p).len();
    assert_eq!(all, 3);
    // A riser through the slab has none in it.
    let r = pipe(&mut s, [2.0, 0.5], [2.0, 0.5], [0.0, 3.0]);
    run(&mut s, "pipe_supports_create", json!({"pipes": [r], "vertical": 0.1, "end_distance": 0.05}));
    let at = along(&s, r);
    assert!(at.len() > 20 && at.iter().all(|z| *z <= 3.0 - thick + 1e-9), "{at:?}");
}

#[test]
fn buried_pipes_take_none() {
    let mut s = Session::default();
    run(&mut s, "topography_create", json!({"points": [[-9, -9, 0], [9, -9, 0], [9, 9, 0], [-9, 9, 0]]}));
    let p = pipe(&mut s, [0.0, 0.0], [3.0, 0.0], [1.0, 1.0]);
    run(&mut s, "pipe_supports_create", json!({"pipes": [p]}));
    assert!(!along(&s, p).is_empty());
    run(&mut s, "pipe_bury", json!({"pipes": [p], "cover": 0.5}));
    assert!(along(&s, p).is_empty());
    let out = run(&mut s, "pipe_supports_create", json!({"level": 1, "pipes": []}).clone());
    assert_eq!(out["skipped"], json!([{"pipe": p, "reason": "buried"}]));
}

#[test]
fn plumbing_plans_show_them_and_floor_plans_do_not() {
    let mut s = Session::default();
    let p = pipe(&mut s, [0.0, 0.0], [3.3, 0.0], [1.0, 1.0]);
    let made = ids(&run(&mut s, "pipe_supports_create", json!({"pipes": [p]})));
    let plumbing = id(&run(&mut s, "view_create", json!({"kind": "plumbing_plan"})));
    let level = s.project().levels[0].id.0;
    let floor = id(&run(&mut s, "view_create", json!({"kind": "floor_plan", "level": level})));
    let mut shown = |view: u64| {
        let (p, g) = s.project_and_geometry();
        let d = cc_views::generate(p, g, p.view(cc_core::ViewId(view)).unwrap()).unwrap();
        made.iter().filter(|m| d.prims.iter().any(|x| x.element() == Some(ElementId(**m)))).count()
    };
    assert_eq!((shown(plumbing), shown(floor)), (3, 0));
}

#[test]
fn what_makes_no_support_is_refused() {
    let mut s = Session::default();
    let p = pipe(&mut s, [0.0, 0.0], [3.0, 0.0], [1.0, 1.0]);
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0, 5], "end": [4, 5]})));
    let other = s.project().types.values().find(|t| t.category() == cc_core::Category::Component).map(|t| t.id.0);
    for args in [
        json!({}),
        json!({"pipes": [p], "level": 1}),
        json!({"pipes": [wall]}),
        json!({"pipes": [p], "horizontal": 0}),
        json!({"pipes": [p], "temperature": -5}),
        json!({"pipes": [p], "type": other}),
    ] {
        assert!(s.execute("pipe_supports_create", args.clone()).is_err(), "{args}");
    }
}
