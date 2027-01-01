//! Beam bars and stirrups over a stretch of their beam (#803): extra bottom
//! bars at midspan, top bars over an inner support running into both spans,
//! stirrups by zones, sets that share a face side by side, refused and
//! repaired values.
//!
//! The beams are 15 x 40 cm between 20 x 20 cm columns, 5 m between axes and
//! 4.8 m clear, with 10 mm bars, a cover of 2.5 cm and no stirrups: the bars'
//! lines are 0.03 inside the faces, the corner bars 0.045 either side of the axis.

use cc_core::{ElementId, ElementKind};
use cc_engine::{ErrorCode, Session};
use cc_geom::rebar::Bar;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn id(v: &Value) -> ElementId {
    ElementId(v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}")))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// Beams of one 5 m span after another along X, on columns.
fn beams(s: &mut Session, spans: usize) -> Vec<ElementId> {
    let profile = json!({"name": "V15x40", "material": "concrete", "shape": "rect", "params": {"b": 0.15, "h": 0.4}});
    run(s, "profile_create", profile);
    run(s, "profile_type_create", json!({"profile": "V15x40", "category": "beam"}));
    let profile = json!({"name": "P20", "material": "concrete", "shape": "rect", "params": {"b": 0.2, "h": 0.2}});
    run(s, "profile_create", profile);
    run(s, "profile_type_create", json!({"profile": "P20", "category": "column"}));
    for i in 0..=spans {
        let c = id(&run(s, "column_create", json!({"position": [5.0 * i as f64, 0], "type": "P20"})));
        run(s, "element_set", json!({"id": c.0, "params": {"top": "Unconnected", "height": 3.0}}));
    }
    (0..spans)
        .map(|i| {
            let x = 5.0 * i as f64;
            let args = json!({"start": [x, 0], "end": [x + 5.0, 0], "top_offset": 3.0, "type": "V15x40"});
            id(&run(s, "beam_create", args))
        })
        .collect()
}

/// The bars of a new set in `host`: `layout` with the arguments of `more`.
fn set(s: &mut Session, host: ElementId, layout: &str, more: Value) -> (ElementId, Vec<Bar>) {
    let set = id(&run(s, "rebar_create", args(host, layout, more)));
    (set, s.geometry().rebar[&set].bars.clone())
}

fn args(host: ElementId, layout: &str, more: Value) -> Value {
    let mut args = json!({"host": host.0, "layout": layout, "cover": 0.025});
    args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    args
}

fn span_x(bar: &Bar) -> (f64, f64) {
    let xs = bar.points.iter().map(|p| p.x);
    (xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max))
}

fn total(bars: &[Bar]) -> f64 {
    bars.iter().map(Bar::length).sum()
}

#[test]
fn an_extra_bar_at_midspan_goes_between_the_bars_that_run_through() {
    let mut s = Session::default();
    let beam = beams(&mut s, 1)[0];
    // The short bar first: the bars along the whole beam keep the corners all the same.
    let (short, _) = set(&mut s, beam, "bottom", json!({"count": 1, "start": 1.25, "end": 3.75, "anchor": true}));
    let (_, through) = set(&mut s, beam, "bottom", json!({"count": 2, "anchor": true}));
    let extra = s.geometry().rebar[&short].bars.clone();
    // The values of the issue: 2 x 5.60 + 2.50 = 13.70 m.
    assert!(close(total(&through), 11.2) && close(total(&extra), 2.5), "{} {}", total(&through), total(&extra));
    assert!(extra[0].points.len() == 2 && close(span_x(&extra[0]).0, 1.25) && close(span_x(&extra[0]).1, 3.75));
    let ys: Vec<f64> = through.iter().map(|b| b.points[1].y).collect();
    assert!(close(ys[0].abs(), 0.045) && close(ys[0], -ys[1]), "{ys:?}");
    assert!(close(extra[0].points[0].y, 0.0) && close(extra[0].points[0].z, through[0].points[1].z));
    // No room for a fourth bar there: the next layer, 1 + 2 cm up.
    let (_, more) = set(&mut s, beam, "bottom", json!({"count": 1, "start": 2.0, "end": 3.0}));
    assert!(close(more[0].points[0].z, extra[0].points[0].z + 0.03), "{more:?}");
    // Beyond the first extra bar's stretch its place is free.
    let (_, free) = set(&mut s, beam, "bottom", json!({"count": 1, "start": 0.5, "end": 1.25}));
    assert!(close(free[0].points[0].y, 0.0) && close(free[0].points[0].z, extra[0].points[0].z), "{free:?}");
}

#[test]
fn an_end_in_the_span_may_bend_and_one_over_the_support_is_anchored() {
    let mut s = Session::default();
    let beam = beams(&mut s, 1)[0];
    let (_, bars) = set(&mut s, beam, "top", json!({"count": 2, "end": 1.5, "anchor": true, "span_hook": 0.2}));
    for bar in &bars {
        // Into the support as an anchored bar (0.175 past its near face at 0.1 m), a leg down at 1.5 m.
        assert!(close(span_x(bar).0, -0.075) && close(span_x(bar).1, 1.5), "{bar:?}");
        let (last, before) = (bar.points[bar.points.len() - 1], bar.points[bar.points.len() - 2]);
        assert!(close(last.x, 1.5) && close(before.z - last.z, 0.2), "{bar:?}");
    }
    // A leg longer than the section stops at the cover: 0.4 - 0.03 - 0.025.
    let (_, bars) = set(&mut s, beam, "bottom", json!({"count": 1, "start": 1.0, "span_hook": 2.0}));
    assert!(close(bars[0].points[0].z - bars[0].points[1].z, 0.345), "{bars:?}");
    // An anchored set that stops in the span has no loose end there.
    let out = run(&mut s, "rebar_create", args(beam, "bottom", json!({"start": 1.0, "end": 3.0, "anchor": true})));
    assert!(out.get("unanchored").is_none(), "{out}");
}

#[test]
fn a_bar_over_an_inner_support_runs_into_both_spans() {
    let mut s = Session::default();
    let two = beams(&mut s, 2);
    let (_, bars) = set(&mut s, two[1], "top", json!({"count": 1, "start": -1.2, "end": 1.2}));
    assert!(close(span_x(&bars[0]).0, 3.8) && close(span_x(&bars[0]).1, 6.2) && close(total(&bars), 2.4), "{bars:?}");
    let (_, bars) = set(&mut s, two[0], "top", json!({"count": 1, "start": 3.8, "end": 6.2}));
    assert!(close(span_x(&bars[0]).0, 3.8) && close(span_x(&bars[0]).1, 6.2), "{bars:?}");
    // Nothing carries on past the outer supports, and stirrups stay in their beam.
    for (host, layout, more) in [
        (two[0], "top", json!({"start": -1.0})),
        (two[1], "top", json!({"end": 6.0})),
        (two[1], "stirrups", json!({"start": -1.0})),
    ] {
        assert_eq!(fails(&mut s, "rebar_create", args(host, layout, more)), ErrorCode::InvalidArguments);
    }
}

#[test]
fn stirrups_go_by_zones() {
    let mut s = Session::default();
    let beam = beams(&mut s, 1)[0];
    let xs = |bars: &[Bar]| -> Vec<f64> { bars.iter().map(|b| b.points[0].x).collect() };
    let (_, near) = set(&mut s, beam, "stirrups", json!({"spacing": 0.1, "end": 1.2}));
    let (_, middle) = set(&mut s, beam, "stirrups", json!({"spacing": 0.2, "start": 1.2, "end": 3.8}));
    let (near, middle) = (xs(&near), xs(&middle));
    // 2.6 m at 20 cm: 13 stirrups, the first half a spacing in.
    assert!(middle.len() == 13 && close(middle[0], 1.3) && close(middle[12], 3.7), "{middle:?}");
    assert!(near.iter().all(|x| *x >= 0.125 - 1e-9 && *x <= 1.15 + 1e-9) && near.len() == 11, "{near:?}");
    // A stretch shorter than the spacing still gets one.
    let (_, one) = set(&mut s, beam, "stirrups", json!({"spacing": 0.2, "start": 2.0, "end": 2.1}));
    assert!(one.len() == 1 && close(one[0].points[0].x, 2.05));
}

#[test]
fn stretches_are_edited_checked_and_repaired() {
    let mut s = Session::default();
    let beam = beams(&mut s, 1)[0];
    let (bar, _) = set(&mut s, beam, "bottom", json!({"count": 1}));
    run(&mut s, "element_set", json!({"id": bar.0, "params": {"start": 1.0, "end": 2.0}}));
    assert!(close(total(&s.geometry().rebar[&bar].bars), 1.0));
    run(&mut s, "element_set", json!({"id": bar.0, "params": {"start": null, "end": null}}));
    assert!(close(total(&s.geometry().rebar[&bar].bars), 4.75));
    for more in [
        json!({"start": 3.0, "end": 2.0}),
        json!({"start": 5.5}),
        json!({"end": -0.5}),
        json!({"span_hook": 0.2}),
        json!({"start": 1.0, "span_hook": -0.2}),
    ] {
        assert_eq!(fails(&mut s, "rebar_create", args(beam, "bottom", more)), ErrorCode::InvalidArguments);
    }
    let sides = args(beam, "sides", json!({"start": 1.0, "span_hook": 0.2}));
    assert_eq!(fails(&mut s, "rebar_create", sides), ErrorCode::InvalidArguments);
    // Values a file may hold: the set stays, along the whole beam.
    let mut p = s.project().clone();
    let Some(ElementKind::Rebar(r)) = p.elements.get_mut(&bar).map(|e| &mut e.kind) else { panic!("a set") };
    (r.start, r.end) = (Some(f64::NAN), Some(2.0));
    assert!(p.repair() > 0);
    let Some(ElementKind::Rebar(r)) = p.element(bar).map(|e| &e.kind) else { panic!("the set is kept") };
    assert!(r.is_whole());
}
