//! Pad footings with a sloped top (#802): their volume, plans, bars, refused
//! values, and their way through IFC and back.
//!
//! The pad is 2.00 x 1.60 m, 30 cm high at the edges and 60 cm at a flat
//! middle of 60 x 40 cm.

use cc_core::{Category, ElementId, ElementKind, FoundationKind, TypeData, ViewId};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

/// 2.0 x 1.6 x 0.3, and the frustum over it.
const VOLUME: f64 = 0.96 + 0.3 * (3.2 + 2.6 * 2.0 + 0.24) / 6.0;

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn slope(edge: f64, width: f64, length: f64) -> Value {
    json!({"edge_thickness": edge, "top_width": width, "top_length": length})
}

/// A project whose pad type slopes, and a pad of it with its top at `top`.
fn sloped(s: &mut Session, top: f64) -> u64 {
    let pad = |t: &&cc_core::ElementType| {
        matches!(t.data, TypeData::Foundation { kind: FoundationKind::Pad, .. }) && t.category() == Category::Foundation
    };
    let ty = s.project().types.values().find(pad).unwrap().id.0;
    let params = json!({"width": 2.0, "length": 1.6, "thickness": 0.6, "slope": slope(0.3, 0.6, 0.4)});
    run(s, "type_set", json!({"type": ty, "name": "Sloped 200x160", "params": params}));
    run(s, "footing_create", json!({"position": [1, 2], "type": ty, "top_offset": top}))["id"].as_u64().unwrap()
}

/// The lines a floor plan draws of the element, with their style.
fn lines(s: &mut Session, id: u64) -> Vec<(DVec2, DVec2, LineStyle)> {
    let view = run(s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    let drawing = s.drawing(ViewId(view)).unwrap();
    let of = |p: &Prim| match p {
        Prim::Line { a, b, style, element: Some(e), .. } if e.0 == id => Some((*a, *b, *style)),
        _ => None,
    };
    drawing.prims.iter().filter_map(of).collect()
}

#[test]
fn the_body_slopes_up_to_the_flat_middle() {
    let mut s = Session::default();
    let id = sloped(&mut s, 0.0);
    let geom = s.geometry().clone();
    let solid = geom.solids.iter().find(|x| x.element == ElementId(id)).unwrap();
    assert!(close(geom.volume(ElementId(id)), VOLUME) && close(solid.volume(), VOLUME), "{}", solid.volume());
    assert!(close(geom.foundations[&ElementId(id)].volume(), VOLUME));
    assert_eq!(solid.faces.len(), 10);
    // Under the floor: the outline, the flat middle and the four hips, dashed.
    let drawn = lines(&mut s, id);
    assert!(drawn.len() == 12 && drawn.iter().all(|l| l.2 == LineStyle::Hidden), "{drawn:?}");

    // Values that make no pad are refused; without the slope it is a block.
    let ty = s.project().element(ElementId(id)).unwrap().type_id.0;
    for bad in [slope(0.6, 0.6, 0.4), slope(0.0, 0.6, 0.4), slope(0.3, 2.5, 0.4), slope(0.3, 2.0, 1.6)] {
        assert!(s.execute("type_set", json!({"type": ty, "params": {"slope": bad}})).is_err());
    }
    // The middle may be as wide as the pad: two slopes only.
    run(&mut s, "type_set", json!({"type": ty, "params": {"slope": slope(0.3, 2.0, 0.4)}}));
    let wedge = 0.96 + 0.3 * 2.0 * (1.6 + 0.4) / 2.0;
    assert!(close(s.geometry().volume(ElementId(id)), wedge));
    run(&mut s, "type_set", json!({"type": ty, "params": {"slope": null}}));
    assert!(close(s.geometry().volume(ElementId(id)), 2.0 * 1.6 * 0.6));
}

#[test]
fn a_plan_cuts_through_the_slopes() {
    let mut s = Session::default();
    // From 0.75 to 1.35, its edges at 1.05: the plan at 1.20 cuts it half way up the slopes.
    let id = sloped(&mut s, 1.35);
    let drawn = lines(&mut s, id);
    let length = |style: LineStyle| -> Vec<f64> {
        let mut v: Vec<f64> = drawn.iter().filter(|l| l.2 == style).map(|l| l.0.distance(l.1)).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let cut = length(LineStyle::Cut);
    assert!(cut.len() == 4 && close(cut[0], 1.0) && close(cut[3], 1.3), "{cut:?}");
    // The edges below it, and the slopes up to the cut.
    let below = length(LineStyle::Projection);
    assert!(below.len() == 8 && close(below[7], 2.0) && close(below[0], 0.35f64.hypot(0.3)), "{below:?}");
}

#[test]
fn bars_stay_inside_the_slopes() {
    let mut s = Session::default();
    let id = sloped(&mut s, 0.0);
    let mesh = json!({"count": 1, "cross_count": 5, "bend": 2.0});
    let args = json!({"pads": [id], "type": "Barra Ø 10,0 mm", "cover": 0.05, "bottom": mesh, "top": {"type": "Barra Ø 10,0 mm", "count": 1, "cross_count": 5}});
    let out = run(&mut s, "pad_rebar_create", args);
    let sets: Vec<u64> = out["created"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(sets.len(), 4, "{out}");
    let geom = s.geometry().clone();
    let points = |i: usize| geom.rebar[&ElementId(sets[i])].bars[0].points.clone();
    // The top at the ends of the middle bar, 5 cm in from the edge.
    let end = -0.3 + 0.3 * 0.05 / 0.7 - 0.05;
    let bottom = points(0);
    assert!(bottom.len() == 4 && close(bottom[0].z, end) && close(bottom[1].z, -0.545), "{bottom:?}");
    // The top bar: level over the middle, then down the slopes.
    let top = points(2);
    let want = [(-0.95, end - 0.005), (-0.3, -0.055), (0.3, -0.055), (0.95, end - 0.005)];
    assert_eq!(top.len(), 4, "{top:?}");
    assert!(top.iter().zip(want).all(|(p, (x, z))| close(p.x, 1.0 + x) && close(p.z, z)), "{top:?}");
    // Every point of every bar keeps the cover.
    let pad = s.project().element(ElementId(id)).unwrap();
    let slope = s.project().element_type(pad.type_id).unwrap().data.pad_slope().unwrap();
    for bar in sets.iter().flat_map(|i| &geom.rebar[&ElementId(*i)].bars) {
        for p in &bar.points {
            let at = p.truncate() - DVec2::new(1.0, 2.0);
            let over = -0.6 + slope.height_at(DVec2::new(2.0, 1.6), 0.6, at);
            assert!(p.z <= over - 0.05 + 1e-9 && p.z >= -0.55 - 1e-9, "{p} under {over}");
        }
    }
}

#[test]
fn they_come_back_from_their_ifc() {
    let mut s = Session::default();
    let id = sloped(&mut s, 0.0);
    run(&mut s, "elements_rotate", json!({"ids": [id], "center": [1, 2], "angle": 30}));
    run(&mut s, "pad_rebar_create", json!({"pads": [id]}));
    let path = std::env::temp_dir().join(format!("ccad-sloped-pads-{}.ifc", std::process::id()));
    run(&mut s, "ifc_export", json!({"path": path}));
    let mut back = Session::default();
    run(&mut back, "ifc_import", json!({"path": path}));
    let _ = std::fs::remove_file(&path);
    let volumes = back.geometry().clone();
    let p = back.project();
    let pads: Vec<_> = p.elements.values().filter(|e| matches!(e.kind, ElementKind::Foundation(_))).collect();
    assert_eq!(pads.len(), 1, "a native pad");
    let ty = p.element_type(pads[0].type_id).unwrap();
    let slope = ty.data.pad_slope().expect("its slope");
    assert!(ty.name.starts_with("Sloped 200x160") && close(volumes.volume(pads[0].id), VOLUME), "{}", ty.name);
    assert!(close(slope.edge_thickness, 0.3) && close(slope.top_width, 0.6) && close(slope.top_length, 0.4), "{ty:?}");
    let on = |e: &&cc_core::Element| matches!(&e.kind, ElementKind::Rebar(r) if r.host == pads[0].id);
    assert_eq!(p.elements.values().filter(on).count(), 2, "its bars on it");
    // A slope from a broken file is dropped.
    let mut p = s.project().clone();
    for t in p.types.values_mut() {
        if let TypeData::Foundation { slope: Some(v), .. } = &mut t.data {
            v.edge_thickness = f64::NAN;
        }
    }
    assert!(p.repair() > 0 && p.types.values().all(|t| t.data.pad_slope().is_none()));
}
