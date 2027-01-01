//! Flow, head loss and pressure of branched networks (issue #689).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn pipe(s: &mut Session, start: [f64; 2], end: [f64; 2]) -> u64 {
    run(s, "pipe_create", json!({"start": start, "end": end, "offset": 0}))["id"].as_u64().unwrap()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}

/// Head lost by friction, by the formula written out here: C 150.
fn hazen(length: f64, flow_m3_h: f64, inside_mm: f64) -> f64 {
    let (q, d) = (flow_m3_h / 3600.0, inside_mm / 1000.0);
    10.67 * length * q.powf(1.852) / (150_f64.powf(1.852) * d.powf(4.8704))
}

#[test]
fn flows_add_up_and_the_farthest_outlet_sets_the_pressure() {
    let mut s = Session::default();
    let main = pipe(&mut s, [0.0, 0.0], [20.0, 0.0]);
    let near = pipe(&mut s, [20.0, 0.0], [20.0, 5.0]);
    let far = pipe(&mut s, [20.0, 0.0], [20.0, -30.0]);
    let args = json!({
        "source": {"point": [0, 0]}, "outlets": [{"point": [20, 5], "flow": 0.6}, {"point": [20, -30], "flow": 0.4}],
        "outlet_pressure": 100, "fittings": false, "c": 150
    });
    let out = run(&mut s, "pipe_hydraulics", args.clone());
    let of = |id: u64| out["pipes"].as_array().unwrap().iter().find(|x| x["id"] == json!(id)).unwrap().clone();
    assert!((num(&of(main)["flow_m3_h"]) - 1.0).abs() < 1e-9);
    assert!((num(&of(near)["flow_m3_h"]) - 0.6).abs() < 1e-9);
    let d = num(&of(main)["inside_mm"]);
    let (h1, h2) = (hazen(20.0, 1.0, d), hazen(30.0, 0.4, d));
    assert!((num(&of(main)["friction_m"]) - h1).abs() < 2e-4 * h1.max(1.0), "{out}");
    let needed = 100.0 + 998.2 * 9.80665 * (h1 + h2) / 1000.0;
    let near_loss = hazen(5.0, 0.6, d);
    if h2 > near_loss {
        assert!((num(&out["required_kpa"]) - needed).abs() < 1e-2, "{out}");
        assert_eq!(out["worst"]["path"], json!([main, far]));
    }
    // With less at the source, that outlet falls short.
    let mut short = args;
    short["source_pressure"] = json!(needed - 1.0);
    let out = run(&mut s, "pipe_hydraulics", short);
    assert_eq!(out["ok"], json!(false));
    assert!(out["outlets"].as_array().unwrap().iter().any(|o| o["ok"] == json!(false)));
}

#[test]
fn a_climb_and_fittings_take_pressure() {
    let mut s = Session::default();
    pipe(&mut s, [0.0, 0.0], [5.0, 0.0]);
    run(&mut s, "pipe_create", json!({"start": [5, 0], "offset": 0, "end_offset": 3}));
    run(&mut s, "pipe_create", json!({"start": [5, 0], "end": [9, 0], "offset": 3}));
    let args = |fittings: bool| json!({"source": {"point": [0, 0]}, "outlets": [{"point": [9, 0], "flow": 0.5}], "fittings": fittings});
    let bare = num(&run(&mut s, "pipe_hydraulics", args(false))["required_kpa"]);
    assert!(bare > 998.2 * 9.80665 * 3.0 / 1000.0, "at least the 3 m climb: {bare}");
    let full = num(&run(&mut s, "pipe_hydraulics", args(true))["required_kpa"]);
    assert!(full > bare, "two elbows: {full} > {bare}");
}

#[test]
fn a_drip_line_loses_about_a_third_of_what_its_whole_flow_would() {
    let mut s = Session::default();
    let line = pipe(&mut s, [0.0, 0.0], [60.0, 0.0]);
    let args = json!({
        "source": {"element": line, "point": [0, 0]}, "source_pressure": 100, "c": 150,
        "drip_lines": [{"pipes": [line], "spacing": 0.3, "flow": 4}]
    });
    let out = run(&mut s, "pipe_hydraulics", args);
    assert!((num(&out["flow_m3_h"]) - 0.8).abs() < 1e-9, "200 emitters of 4 l/h: {out}");
    let x = &out["pipes"][0];
    let ratio = num(&x["friction_m"]) / hazen(60.0, 0.8, num(&x["inside_mm"]));
    // Christiansen's factor for many outlets: 1 / (1 + 1.852) and a little more.
    assert!((0.34..0.37).contains(&ratio), "{ratio}");
    let l = &out["drip_lines"][0];
    assert!(num(&l["first_kpa"]) >= num(&l["last_kpa"]) && num(&l["variation_pct"]) >= 0.0);
}

#[test]
fn loops_and_missing_outlets_are_refused() {
    let mut s = Session::default();
    pipe(&mut s, [0.0, 0.0], [5.0, 0.0]);
    let fails = |s: &mut Session, args: Value| s.execute("pipe_hydraulics", args).expect_err("refused").message;
    fails(&mut s, json!({"source": {"point": [0, 0]}}));
    fails(&mut s, json!({"source": {"point": [50, 0]}, "outlets": [{"point": [5, 0], "flow": 1}]}));
    fails(&mut s, json!({"source": {"point": [0, 0]}, "outlets": [{"point": [5, 0], "flow": -1}]}));
    pipe(&mut s, [20.0, 0.0], [25.0, 0.0]);
    let apart = fails(&mut s, json!({"source": {"point": [0, 0]}, "outlets": [{"point": [25, 0], "flow": 1}]}));
    assert!(apart.contains("not on the source"), "{apart}");
    pipe(&mut s, [5.0, 0.0], [5.0, 5.0]);
    pipe(&mut s, [5.0, 5.0], [0.0, 0.0]);
    let looped = fails(&mut s, json!({"source": {"point": [0, 0]}, "outlets": [{"point": [5, 5], "flow": 1}]}));
    assert!(looped.contains("loop"), "{looped}");
}
