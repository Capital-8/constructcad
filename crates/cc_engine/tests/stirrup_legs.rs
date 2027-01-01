//! Beam stirrups with more than two legs, and single-leg ties in beams (#598).

use cc_core::ElementId;
use cc_engine::{ErrorCode, Session};
use cc_geom::rebar::Bar;
use serde_json::{Value, json};
use std::f64::consts::PI;

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// A concrete beam 60 x 50 cm, 3 m long along X.
fn beam(s: &mut Session) -> u64 {
    let shape = json!({"name": "V60x50", "material": "concrete", "shape": "rect", "params": {"b": 0.6, "h": 0.5}});
    run(s, "profile_create", shape);
    let ty = run(s, "profile_type_create", json!({"profile": "V60x50", "category": "beam"}))["id"].clone();
    id(&run(s, "beam_create", json!({"start": [0, 0], "end": [3, 0], "top_offset": 3.0, "type": ty})))
}

fn bars(s: &mut Session, set: u64) -> (f64, Vec<Bar>) {
    let g = s.geometry().rebar[&ElementId(set)].clone();
    (g.diameter, g.bars)
}

/// The smallest and largest y (across the beam) and z of a bar.
fn span(bar: &Bar) -> [f64; 4] {
    let fold =
        |f: fn(f64, f64) -> f64, start: f64, axis: fn(&glam::DVec3) -> f64| bar.points.iter().map(axis).fold(start, f);
    [
        fold(f64::min, f64::INFINITY, |p| p.y),
        fold(f64::max, f64::NEG_INFINITY, |p| p.y),
        fold(f64::min, f64::INFINITY, |p| p.z),
        fold(f64::max, f64::NEG_INFINITY, |p| p.z),
    ]
}

#[test]
fn four_legs_are_an_outer_loop_and_one_around_the_inner_bars() {
    let mut s = Session::default();
    let beam = beam(&mut s);
    let bottom =
        id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "bottom", "count": 4, "cover": 0.025})));
    let two = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "stirrups", "cover": 0.025})));
    let single = bars(&mut s, two).1.len();
    run(&mut s, "elements_delete", json!({"ids": [two]}));
    let args = json!({"host": beam, "layout": "stirrups", "cover": 0.025, "legs": 4});
    let set = id(&run(&mut s, "rebar_create", args));
    let (d, loops) = bars(&mut s, set);
    assert_eq!(loops.len(), 2 * single);
    let (dm, main) = bars(&mut s, bottom);
    let mut across: Vec<f64> = main.iter().map(|b| b.points[0].y).collect();
    across.sort_by(f64::total_cmp);
    // The inner loop holds the two inner bars: its legs touch them from outside.
    let (outer, inner) = (span(&loops[0]), span(&loops[1]));
    assert!((outer[1] - outer[0] - (0.6 - 0.05 - d)).abs() < 1e-9);
    assert!((inner[0] - (across[1] - (d + dm) / 2.0)).abs() < 1e-9, "{inner:?} {across:?}");
    assert!((inner[1] - (across[2] + (d + dm) / 2.0)).abs() < 1e-9, "{inner:?} {across:?}");
    assert!((inner[2] - outer[2]).abs() < 1e-9 && (inner[3] - outer[3]).abs() < 1e-9);
    // Each loop has its own hooks and length, and its own mark in the bending schedule.
    assert!(loops.iter().all(|b| b.closed && b.hooks.is_some()));
    let hooks = 2.0 * (0.75 * PI * 2.0 * d + 0.05);
    let perimeter = |s: [f64; 4]| 2.0 * (s[1] - s[0] + s[3] - s[2]);
    assert!((loops[1].length() - perimeter(inner) - hooks).abs() < 1e-9);
    let marks = run(&mut s, "bar_marks_list", json!({}))["marks"].as_array().unwrap().clone();
    let stirrups = marks.iter().filter(|m| m["code"].as_str().is_some_and(|c| c.starts_with("stirrup"))).count();
    assert_eq!(stirrups, 2, "{marks:?}");
    let got = run(&mut s, "element_get", json!({"id": set}));
    let mass = s.geometry().rebar[&ElementId(set)].mass_per_meter();
    let length: f64 = loops.iter().map(Bar::length).sum();
    assert!((got["derived"]["weight"].as_f64().unwrap() - length * mass).abs() < 1e-9, "{got}");

    // Six legs: two inner loops. The file keeps the number, and one without it has two.
    run(&mut s, "element_set", json!({"id": set, "params": {"legs": 6}}));
    assert_eq!(bars(&mut s, set).1.len(), 3 * single);
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    run(&mut s, "element_set", json!({"id": set, "params": {"legs": 2}}));
    assert!(!cc_core::to_ron(s.project()).unwrap().contains("legs"));
    assert_eq!(bars(&mut s, set).1.len(), single);
}

#[test]
fn legs_that_do_not_make_loops_are_refused() {
    let mut s = Session::default();
    let beam = beam(&mut s);
    for bad in [
        json!({"layout": "stirrups", "legs": 3}),
        json!({"layout": "stirrups", "legs": 0}),
        json!({"layout": "stirrups", "legs": 22}),
        json!({"layout": "bottom", "legs": 4}),
    ] {
        let mut args = bad.clone();
        args["host"] = json!(beam);
        assert_eq!(fails(&mut s, "rebar_create", args), ErrorCode::InvalidArguments, "{bad}");
    }
    let set = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "stirrups"})));
    fails(&mut s, "element_set", json!({"id": set, "params": {"legs": 5}}));
    // A file with such a number opens with two.
    let mut p = s.project().clone();
    if let cc_core::ElementKind::Rebar(r) = &mut p.elements.get_mut(&ElementId(set)).unwrap().kind {
        r.legs = 7;
    }
    assert!(p.repair() > 0);
    let cc_core::ElementKind::Rebar(r) = &p.element(ElementId(set)).unwrap().kind else { panic!() };
    assert_eq!(r.legs, 2);
}

#[test]
fn single_leg_ties_hold_the_inner_bottom_bars() {
    let mut s = Session::default();
    let beam = beam(&mut s);
    // Without inner bottom bars there is nothing to hold.
    fails(&mut s, "rebar_create", json!({"host": beam, "layout": "ties"}));
    let bottom = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "bottom", "count": 5})));
    let top = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "top", "count": 3})));
    let stirrups = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "stirrups", "spacing": 0.2})));
    let set = id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "ties", "spacing": 0.2})));
    let (d, ties) = bars(&mut s, set);
    let stations = bars(&mut s, stirrups).1.len();
    assert_eq!(ties.len(), 3 * stations);
    let (low, high) = (bars(&mut s, bottom).1[0].points[0].z, bars(&mut s, top).1[0].points[0].z);
    for tie in &ties {
        assert!(!tie.closed && tie.end_hooks.is_some());
        let at = span(tie);
        assert!((at[2] - low).abs() < 1e-9 && (at[3] - high).abs() < 1e-9, "{at:?}");
        // The leg, a hook of 135 degrees and one of 180, straight ends of 5 cm.
        let expected = high - low + (0.75 + 1.0) * PI * 2.0 * d + 0.1;
        assert!((tie.length() - expected).abs() < 1e-9, "{} vs {expected}", tie.length());
    }
    // The middle bar alone, chosen by its place in the layer.
    let one =
        id(&run(&mut s, "rebar_create", json!({"host": beam, "layout": "ties", "spacing": 0.2, "tie_bars": [2]})));
    let middle = bars(&mut s, one).1;
    assert_eq!(middle.len(), stations);
    assert!(middle.iter().all(|b| b.points.iter().all(|p| p.y.abs() < 1e-9)));
    for bad in [json!([5]), json!([])] {
        fails(&mut s, "rebar_create", json!({"host": beam, "layout": "ties", "tie_bars": bad}));
    }
    fails(&mut s, "rebar_create", json!({"host": beam, "layout": "stirrups", "tie_bars": [1]}));
    fails(&mut s, "rebar_create", json!({"host": beam, "layout": "ties", "tie_faces": [0]}));
}
