//! Trenches along buried pipes (issue #690): widths, depths and volumes
//! against values worked out by hand, and what they follow.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, ElementKind};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// A pipe `d` across from `a` to `b`, its center line `z` from the level.
fn pipe(s: &mut Session, a: [f64; 2], b: [f64; 2], z: f64) -> u64 {
    let name = "Test 100";
    if !s.project().types.values().any(|t| t.name == name) {
        run(s, "type_duplicate", json!({"type": first_pipe_type(s), "name": name}));
        run(s, "type_set", json!({"type": name, "params": {"series": null, "diameter": 0.1}}));
    }
    id(&run(s, "pipe_create", json!({"start": a, "end": b, "offset": z, "type": name})))
}

fn first_pipe_type(s: &Session) -> u64 {
    s.project().default_type(cc_core::Category::Pipe).unwrap().0
}

/// Vertical sides 0.5 m apart round a 100 mm pipe, 0.1 m of bedding, 0.2 m over the pipe.
fn plain_type(s: &mut Session) {
    run(
        s,
        "trench_type_create",
        json!({"name": "Plain", "side_clearance": 0.2, "min_width": 0.3, "bedding": 0.1, "surround": 0.2}),
    );
}

fn trench(s: &mut Session, args: Value) -> u64 {
    id(&run(s, "trench_create", args))
}

fn figures(s: &mut Session, id: u64) -> Value {
    run(s, "element_get", json!({"id": id}))["derived"]["trench"].clone()
}

#[track_caller]
fn near(v: &Value, name: &str, want: f64) {
    let got = v[name].as_f64().unwrap_or(f64::NAN);
    assert!((got - want).abs() < 1e-6, "{name}: {got} instead of {want} in {v}");
}

/// The area of a pipe of 100 mm.
const PIPE: f64 = std::f64::consts::PI * 0.05 * 0.05;

fn flat(s: &mut Session, z: f64) -> u64 {
    let points = json!([[-50, -50, z], [50, -50, z], [50, 50, z], [-50, 50, z]]);
    id(&run(s, "topography_create", json!({"points": points})))
}

#[test]
fn a_trench_under_flat_ground_has_the_volumes_of_its_section() {
    let mut s = Session::default();
    plain_type(&mut s);
    flat(&mut s, 0.5);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.55);
    let t = trench(&mut s, json!({"pipes": [p]}));
    let g = figures(&mut s, t);
    near(&g, "length", 10.0);
    near(&g, "width", 0.5);
    // From −0.70 (the invert at −0.60 and the bedding) up to 0.50.
    near(&g, "depth", 1.2);
    near(&g, "excavation", 0.5 * 1.2 * 10.0);
    near(&g, "bedding", 0.5 * 0.1 * 10.0);
    near(&g, "surround", (0.5 * 0.3 - PIPE) * 10.0);
    near(&g, "backfill", 0.5 * 0.8 * 10.0);
    near(&g, "pipes", PIPE * 10.0);
    assert_eq!(g["warnings"], json!([]));
    // Without the terrain it is dug from the level.
    let mut s = Session::default();
    plain_type(&mut s);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.55);
    let t = trench(&mut s, json!({"pipes": [p]}));
    near(&figures(&mut s, t), "excavation", 0.5 * 0.7 * 10.0);
}

#[test]
fn sloped_sides_and_sloped_ground_are_measured_exactly() {
    let mut s = Session::default();
    plain_type(&mut s);
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"side_angle": 45}}));
    let ground = flat(&mut s, 0.0);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    let t = trench(&mut s, json!({"pipes": [p]}));
    // 1 m deep, 0.5 m wide at the bottom, 2.5 m at the top.
    let g = figures(&mut s, t);
    near(&g, "excavation", 15.0);
    near(&g, "bedding", (0.5 * 0.1 + 0.1 * 0.1) * 10.0);
    // The bottom falls 1 m along it: the integral of 0.5 h + h² from h = 1 to 2.
    run(&mut s, "element_set", json!({"id": p, "params": {"end_offset": -1.85}}));
    near(&figures(&mut s, t), "excavation", 10.0 * (0.75 + 7.0 / 3.0));
    // Ground sloping across a trench with vertical sides: its mean height counts.
    run(&mut s, "element_set", json!({"id": p, "params": {"end_offset": -0.85}}));
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"side_angle": 0}}));
    let tilt = json!([{"index": 0, "z": -5}, {"index": 1, "z": -5}, {"index": 2, "z": 5}, {"index": 3, "z": 5}]);
    run(&mut s, "topography_points_set", json!({"id": ground, "set": tilt}));
    near(&figures(&mut s, t), "excavation", 5.0);
    // With sloped ones, uphill side out to t = 0.25 + (1 + 0.1 t)…: the exact area, from the triangle rule.
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"side_angle": 45}}));
    let side = |slope: f64| {
        let edge = 1.0 + slope * 0.25;
        edge * edge / (1.0 - slope) / 2.0
    };
    near(&figures(&mut s, t), "excavation", 10.0 * (0.5 + side(0.1) + side(-0.1)));
}

#[test]
fn a_trench_follows_a_ridge_and_the_pipe_buried_under_it() {
    let mut s = Session::default();
    plain_type(&mut s);
    let points = json!([[0, 0, 0], [0, 10, 0], [10, 0, 2], [10, 10, 2], [20, 0, 0], [20, 10, 0]]);
    let boundary = json!([[0, 0], [10, 0], [20, 0], [20, 10], [10, 10], [0, 10]]);
    let ground = id(&run(&mut s, "topography_create", json!({"points": points, "boundary": boundary})));
    let p = pipe(&mut s, [5.0, 5.0], [15.0, 5.0], 0.0);
    let t = trench(&mut s, json!({"pipes": [p]}));
    // Burying splits the pipe at the ridge: the trench takes the new piece.
    run(&mut s, "pipe_bury", json!({"pipes": [p], "cover": 0.6}));
    let g = figures(&mut s, t);
    assert_eq!(g["legs"].as_array().unwrap().len(), 2, "{g}");
    // 0.6 of cover, the pipe and the bedding: 0.8 m deep all along.
    near(&g, "depth", 0.8);
    near(&g, "excavation", 0.5 * 0.8 * 10.0);
    // The ridge raised takes pipe and trench along.
    let raise = json!([{"index": 2, "z": 3}, {"index": 3, "z": 3}]);
    run(&mut s, "topography_points_set", json!({"id": ground, "set": raise}));
    near(&figures(&mut s, t), "excavation", 0.5 * 0.8 * 10.0);
}

#[test]
fn pipes_side_by_side_share_a_trench_and_far_ones_do_not() {
    let mut s = Session::default();
    plain_type(&mut s);
    let a = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.95);
    let b = pipe(&mut s, [10.0, 0.3], [0.0, 0.3], -0.75);
    let c = pipe(&mut s, [0.0, 5.0], [10.0, 5.0], -0.75);
    let t = trench(&mut s, json!({"pipes": [a, b, c]}));
    let g = figures(&mut s, t);
    let legs = g["legs"].as_array().unwrap();
    assert_eq!(legs.len(), 2, "{g}");
    assert_eq!(legs[0]["pipes"], json!([a, b]));
    // 0.4 from outside to outside, and the clearances; down to the bedding of the lower pipe.
    near(&legs[0], "width", 0.8);
    near(&legs[0]["volumes"], "excavation", 0.8 * 1.1 * 10.0);
    near(&legs[0]["volumes"], "pipes", 2.0 * PIPE * 10.0);
    near(&legs[1]["volumes"], "excavation", 0.5 * 0.9 * 10.0);
    // One of them ends halfway: from there on the trench is narrower.
    run(&mut s, "element_set", json!({"id": b, "params": {"start": [5, 0.3]}}));
    let g = figures(&mut s, t);
    assert_eq!(g["legs"].as_array().unwrap().len(), 3, "{g}");
    near(&g, "excavation", (0.8 * 1.1 + 0.5 * 1.1 + 2.0 * 0.5 * 0.9) * 5.0);
    // A pipe spacing larger than theirs widens it.
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"pipe_spacing": 0.5}}));
    near(&figures(&mut s, t)["legs"][0], "width", 0.1 + 0.5 + 0.1 + 0.4);
    // A fixed width too narrow for them is said so.
    run(&mut s, "element_set", json!({"id": b, "params": {"start": [10, 0.2], "end": [0, 0.2]}}));
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"width": 0.25}}));
    let g = figures(&mut s, t);
    near(&g, "width", 0.25);
    assert_eq!(g["warnings"], json!(["narrow"]));
}

#[test]
fn corners_and_branches_are_dug_once() {
    let mut s = Session::default();
    plain_type(&mut s);
    // An L: the square of the corner is dug once, whole.
    let a = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    let b = pipe(&mut s, [10.0, 0.0], [10.0, 8.0], -0.85);
    let t = trench(&mut s, json!({"pipes": [a, b]}));
    near(&figures(&mut s, t), "excavation", 0.5 * 18.0);
    let ring = &s.geometry().trenches[&ElementId(t)].outline;
    assert_eq!(ring.len(), 1);
    assert!((cc_geom::polygon::area(&ring[0]) - 0.5 * 18.0).abs() < 1e-6, "{ring:?}");
    // A branch starts at the side of the trench it leaves.
    let c = pipe(&mut s, [5.0, 0.0], [5.0, -4.0], -0.85);
    run(&mut s, "element_set", json!({"id": t, "params": {"pipes": [a, b, c]}}));
    near(&figures(&mut s, t), "excavation", 0.5 * 18.0 + 0.5 * 3.75);
    // Split at the branch, it is the same trench.
    run(&mut s, "element_set", json!({"id": a, "params": {"end": [5, 0]}}));
    let rest = pipe(&mut s, [5.0, 0.0], [10.0, 0.0], -0.85);
    run(&mut s, "element_set", json!({"id": t, "params": {"pipes": [a, b, c, rest]}}));
    let g = figures(&mut s, t);
    assert_eq!(g["legs"].as_array().unwrap().len(), 4, "{g}");
    near(&g, "excavation", 0.5 * 18.0 + 0.5 * 3.75);
    // Two pipes round a corner: what their common trench covers in plan.
    let mut s = Session::default();
    plain_type(&mut s);
    let ids = [
        pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85),
        pipe(&mut s, [10.0, 0.0], [10.0, 8.0], -0.85),
        pipe(&mut s, [0.0, 0.3], [9.7, 0.3], -0.85),
        pipe(&mut s, [9.7, 0.3], [9.7, 8.0], -0.85),
    ];
    let t = trench(&mut s, json!({"pipes": ids}));
    let g = figures(&mut s, t);
    assert_eq!(g["legs"].as_array().unwrap().len(), 2, "{g}");
    near(&g, "excavation", 0.8 * (9.85 + 7.85));
    let ring = &s.geometry().trenches[&ElementId(t)].outline;
    assert!((cc_geom::polygon::area(&ring[0]) - 0.8 * (9.85 + 7.85)).abs() < 1e-6, "{ring:?}");
}

#[test]
fn a_minimum_cover_digs_deeper_and_a_path_needs_no_pipes() {
    let mut s = Session::default();
    plain_type(&mut s);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.25);
    let t = trench(&mut s, json!({"pipes": [p]}));
    near(&figures(&mut s, t), "depth", 0.4);
    run(&mut s, "type_set", json!({"type": "Plain", "params": {"min_cover": 0.8}}));
    let g = figures(&mut s, t);
    // The cover, the pipe and the bedding; the bedding goes up to the pipe where it is.
    near(&g, "depth", 1.0);
    near(&g, "bedding", 0.5 * 0.7 * 10.0);
    let q = trench(&mut s, json!({"path": [[0, 5], [4, 5], [4, 8]], "depth": 0.6}));
    let g = figures(&mut s, q);
    near(&g, "length", 7.0);
    near(&g, "width", 0.4);
    near(&g, "excavation", 0.4 * 0.6 * 7.0);
    near(&g, "pipes", 0.0);
    let all = run(&mut s, "trench_takeoff", json!({}));
    assert_eq!(all["trenches"].as_array().unwrap().len(), 2);
    near(&all["total"], "excavation", 0.5 * 10.0 + 0.4 * 0.6 * 7.0);
}

#[test]
fn a_trench_lives_and_goes_with_its_pipes() {
    let mut s = Session::default();
    plain_type(&mut s);
    let a = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    let b = pipe(&mut s, [10.0, 0.0], [10.0, 8.0], -0.85);
    let t = trench(&mut s, json!({"pipes": [a, b]}));
    let trenches = |s: &Session| {
        let kinds = s.project().elements.values();
        kinds
            .filter_map(|e| if let ElementKind::Trench(t) = &e.kind { Some(t.clone()) } else { None })
            .collect::<Vec<_>>()
    };
    // Copied with all its pipes, it is copied; with one of them, it is not.
    run(&mut s, "elements_copy", json!({"ids": [a, b], "delta": [0, 20]}));
    assert_eq!(trenches(&s).len(), 2);
    assert!(trenches(&s)[1].pipes.iter().all(|p| p.0 != a && p.0 != b), "the copy holds the copies");
    run(&mut s, "undo", json!({}));
    run(&mut s, "elements_copy", json!({"ids": [a], "delta": [0, 20]}));
    assert_eq!(trenches(&s).len(), 1);
    run(&mut s, "elements_delete", json!({"ids": [a]}));
    assert_eq!(trenches(&s)[0].pipes, [ElementId(b)]);
    // Kept in the file.
    let text = cc_core::to_ron(s.project()).unwrap();
    let (back, repairs) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert_eq!((back.element(ElementId(t)), repairs), (s.project().element(ElementId(t)), 0));
    run(&mut s, "elements_delete", json!({"ids": [b]}));
    assert!(trenches(&s).is_empty());
    run(&mut s, "undo", json!({}));
    assert_eq!(trenches(&s).len(), 1);
}

#[test]
fn plans_draw_its_outline_and_sections_its_layers() {
    let mut s = Session::default();
    plain_type(&mut s);
    flat(&mut s, 0.0);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    let t = ElementId(trench(&mut s, json!({"pipes": [p]})));
    let level = s.project().levels[0].id.0;
    let plan = id(&run(&mut s, "view_create", json!({"kind": "plumbing_plan", "level": level})));
    let section = json!({"kind": "section", "start": [5, -3], "end": [5, 3], "depth": 2});
    let section = id(&run(&mut s, "view_create", section));
    let along = json!({"kind": "section", "start": [-1, 0.2], "end": [11, 0.2], "depth": 2});
    let along = id(&run(&mut s, "view_create", along));
    let mut lines = |view: u64| -> Vec<(Vec<DVec2>, usize)> {
        let (p, g) = s.project_and_geometry();
        let d = cc_views::generate(p, g, p.view(cc_core::ViewId(view)).unwrap()).unwrap();
        let mut out: Vec<(Vec<DVec2>, usize)> = Vec::new();
        for (i, prim) in d.prims.iter().enumerate() {
            if let Prim::Line { a, b, style: LineStyle::Projection, .. } = prim
                && prim.element() == Some(t)
            {
                out.push((vec![*a, *b], i));
            }
        }
        out
    };
    let bounds = |l: &[(Vec<DVec2>, usize)]| {
        l.iter().flat_map(|x| &x.0).fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)))
    };
    let close = |(lo, hi): (DVec2, DVec2), want: [f64; 4]| {
        let same = lo.distance(DVec2::new(want[0], want[1])) < 1e-6 && hi.distance(DVec2::new(want[2], want[3])) < 1e-6;
        assert!(same, "{lo} {hi} instead of {want:?}");
    };
    close(bounds(&lines(plan)), [0.0, -0.25, 10.0, 0.25]);
    // Across: 0.5 m wide and 1 m deep. Along: its whole length.
    let across = lines(section);
    let (lo, hi) = bounds(&across);
    assert!((hi - lo).distance(DVec2::new(0.5, 1.0)) < 1e-6 && hi.y.abs() < 1e-6, "{lo} {hi}");
    let levels: std::collections::BTreeSet<i64> =
        across.iter().flat_map(|x| &x.0).map(|p| (p.y * 1000.0).round() as i64).collect();
    assert_eq!(levels.into_iter().collect::<Vec<_>>(), [-1000, -900, -600, 0], "the layers' edges");
    let (lo, hi) = bounds(&lines(along));
    assert!((hi - lo).distance(DVec2::new(10.0, 1.0)) < 1e-6, "{lo} {hi}");
    // Over the earth, under the pipe.
    let (p2, g) = s.project_and_geometry();
    let d = cc_views::generate(p2, g, p2.view(cc_core::ViewId(section)).unwrap()).unwrap();
    let last = |id: ElementId| d.prims.iter().rposition(|x| x.element() == Some(id)).unwrap();
    assert!(last(t) < last(ElementId(p)), "the pipe is drawn over its trench");
    let earth = g.topographies.keys().next().copied().unwrap();
    assert!(last(earth) < d.prims.iter().position(|x| x.element() == Some(t)).unwrap());
}

#[test]
fn schedules_list_the_volumes() {
    let mut s = Session::default();
    plain_type(&mut s);
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    trench(&mut s, json!({"pipes": [p]}));
    let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "trench"})));
    let table = run(&mut s, "schedule_table", json!({"view": view})).to_string();
    for text in ["10,00", "5,000 m³", "0,500 m³", "3,000 m³"] {
        assert!(table.contains(text), "{text} in {table}");
    }
}

#[test]
fn what_makes_no_trench_is_refused() {
    let mut s = Session::default();
    let p = pipe(&mut s, [0.0, 0.0], [10.0, 0.0], -0.85);
    let riser = id(&run(&mut s, "pipe_create", json!({"start": [0, 0], "end": [0, 0], "offset": -1, "end_offset": 2})));
    let bad =
        |s: &mut Session, name: &str, args: Value| assert!(s.execute(name, args.clone()).is_err(), "{name} {args}");
    bad(&mut s, "trench_create", json!({}));
    bad(&mut s, "trench_create", json!({"pipes": [riser]}));
    bad(&mut s, "trench_create", json!({"pipes": [p], "depth": 1}));
    bad(&mut s, "trench_create", json!({"path": [[0, 0], [1, 0]]}));
    bad(&mut s, "trench_create", json!({"path": [[0, 0], [0, 0]], "depth": 1}));
    bad(&mut s, "trench_type_create", json!({"side_angle": 85}));
    trench(&mut s, json!({"pipes": [p]}));
    bad(&mut s, "trench_create", json!({"pipes": [p]}));
    let name = s.project().type_name(s.project().default_type(cc_core::Category::Trench).unwrap()).to_string();
    bad(&mut s, "type_set", json!({"type": name, "params": {"bedding": -1}}));
}
