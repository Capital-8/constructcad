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
fn missing_outlets_are_refused() {
    let mut s = Session::default();
    pipe(&mut s, [0.0, 0.0], [5.0, 0.0]);
    let fails = |s: &mut Session, args: Value| s.execute("pipe_hydraulics", args).expect_err("refused").message;
    fails(&mut s, json!({"source": {"point": [0, 0]}}));
    fails(&mut s, json!({"source": {"point": [50, 0]}, "outlets": [{"point": [5, 0], "flow": 1}]}));
    fails(&mut s, json!({"source": {"point": [0, 0]}, "outlets": [{"point": [5, 0], "flow": -1}]}));
    pipe(&mut s, [20.0, 0.0], [25.0, 0.0]);
    let apart = fails(&mut s, json!({"source": {"point": [0, 0]}, "outlets": [{"point": [25, 0], "flow": 1}]}));
    assert!(apart.contains("not on the source"), "{apart}");
}

/// The flow in a loop's two ways shares out so both lose the same head: with
/// one size, as the lengths to the power -1 / 1.852.
#[test]
fn a_loop_shares_the_flow_between_its_two_ways() {
    let mut s = Session::default();
    pipe(&mut s, [-10.0, 0.0], [0.0, 0.0]);
    let short = pipe(&mut s, [0.0, 0.0], [10.0, 0.0]);
    let long: Vec<u64> = [([0.0, 0.0], [0.0, 15.0]), ([0.0, 15.0], [10.0, 15.0]), ([10.0, 15.0], [10.0, 0.0])]
        .iter()
        .map(|(a, b)| pipe(&mut s, *a, *b))
        .collect();
    let args = json!({
        "source": {"point": [-10, 0]}, "outlets": [{"point": [10, 0], "flow": 1}], "fittings": false, "c": 150
    });
    let out = run(&mut s, "pipe_hydraulics", args.clone());
    let of = |id: u64| out["pipes"].as_array().unwrap().iter().find(|x| x["id"] == json!(id)).unwrap().clone();
    let ratio = (40.0_f64 / 10.0).powf(1.0 / 1.852);
    let expected = ratio / (1.0 + ratio);
    assert!((num(&of(short)["flow_m3_h"]) - expected).abs() < 1e-3, "{out}");
    for id in &long {
        assert!((num(&of(*id)["flow_m3_h"]) - (1.0 - expected)).abs() < 1e-3, "{out}");
    }
    // Head lost is the source to the joint, then either way.
    let d = num(&of(short)["inside_mm"]);
    let head = hazen(10.0, 1.0, d) + hazen(10.0, expected, d);
    assert!((num(&out["required_kpa"]) - 998.2 * 9.80665 * head / 1000.0).abs() < 1e-2, "{out}");

    // With fittings, both ways by both methods; the flows still add up.
    for method in ["hazen_williams", "darcy_weisbach"] {
        for flow in [0.01, 0.3, 1.0, 20.0] {
            let mut args = args.clone();
            args["fittings"] = json!(true);
            args["method"] = json!(method);
            args["outlets"] = json!([{"point": [10, 0], "flow": flow}, {"point": [0, 15], "flow": flow}]);
            let out = run(&mut s, "pipe_hydraulics", args);
            let into: f64 = out["pipes"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|x| x["to"] == json!([10.0, 0.0, 0.0]))
                .map(|x| num(&x["flow_m3_h"]))
                .sum();
            let away: f64 = out["pipes"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|x| x["from"] == json!([10.0, 0.0, 0.0]))
                .map(|x| num(&x["flow_m3_h"]))
                .sum();
            assert!((into - away - flow).abs() < 1e-3, "{method} {flow}: {out}");
        }
    }
}

#[test]
fn a_ring_of_drip_line_is_fed_from_both_ends() {
    let mut s = Session::default();
    pipe(&mut s, [-1.0, 0.0], [0.0, 0.0]);
    let ring: Vec<u64> = [
        ([0.0, 0.0], [10.0, 10.0]),
        ([10.0, 10.0], [20.0, 0.0]),
        ([20.0, 0.0], [10.0, -10.0]),
        ([10.0, -10.0], [0.0, 0.0]),
    ]
    .iter()
    .map(|(a, b)| pipe(&mut s, *a, *b))
    .collect();
    let args = json!({
        "source": {"point": [-1, 0]}, "fittings": false, "drip_lines": [{"pipes": ring, "spacing": 0.5, "flow": 2}]
    });
    let out = run(&mut s, "pipe_hydraulics", args);
    let of =
        |id: u64| num(&out["pipes"].as_array().unwrap().iter().find(|x| x["id"] == json!(id)).unwrap()["flow_m3_h"]);
    assert!((of(ring[0]) - of(ring[3])).abs() < 1e-3, "the same either way: {out}");
    assert!((of(ring[0]) + of(ring[3]) - num(&out["flow_m3_h"])).abs() < 1e-3, "{out}");
}

#[test]
fn sizes_are_chosen_for_speed_and_pressure() {
    let mut s = Session::default();
    let main = pipe(&mut s, [0.0, 0.0], [40.0, 0.0]);
    let branch = pipe(&mut s, [40.0, 0.0], [40.0, 30.0]);
    let network = |source: f64| {
        json!({
            "source": {"point": [0, 0]}, "outlets": [{"point": [40, 30], "flow": 6}],
            "source_pressure": source, "outlet_pressure": 100, "max_speed": 2
        })
    };
    let before = run(&mut s, "pipe_hydraulics", network(130.0));
    let args = json!({"network": network(130.0), "preview": true});
    let preview = run(&mut s, "pipe_hydraulics_apply", args);
    assert_eq!(run(&mut s, "pipe_hydraulics", network(130.0)), before, "a preview changes nothing");
    let out = run(&mut s, "pipe_hydraulics_apply", json!({"network": network(130.0)}));
    assert_eq!(out["changes"], preview["changes"]);
    assert_eq!(out["result"]["ok"], json!(true), "{out}");
    let after = run(&mut s, "pipe_hydraulics", network(130.0));
    assert_eq!(after, out["result"], "the pipes have the sizes it was worked out with");
    for id in [main, branch] {
        let x = after["pipes"].as_array().unwrap().iter().find(|x| x["id"] == json!(id)).unwrap();
        assert!(num(&x["speed_m_s"]) <= 2.0);
    }
    // More pressure at the source: narrower pipes do, when asked.
    let inside = |v: &Value| v["pipes"].as_array().unwrap().iter().map(|x| num(&x["inside_mm"])).sum::<f64>();
    let same = run(&mut s, "pipe_hydraulics_apply", json!({"network": network(900.0)}));
    assert_eq!(same["changes"], json!([]));
    let less = run(&mut s, "pipe_hydraulics_apply", json!({"network": network(900.0), "downsize": true}));
    assert!(inside(&less["result"]) <= inside(&after), "{less}");
    assert_eq!(less["result"]["ok"], json!(true));
    // No size is enough: said, not hidden.
    let never = run(&mut s, "pipe_hydraulics_apply", json!({"network": network(50.0), "preview": true}));
    assert_eq!(never["result"]["ok"], json!(false));
}

#[test]
fn the_places_of_a_network_are_its_components_and_open_ends() {
    let mut s = Session::default();
    let a = pipe(&mut s, [0.0, 0.0], [5.0, 0.0]);
    pipe(&mut s, [5.0, 0.0], [5.0, 5.0]);
    pipe(&mut s, [50.0, 0.0], [55.0, 0.0]);
    let places = run(&mut s, "pipe_network_places", json!({"element": a}));
    let points: Vec<&Value> = places.as_array().unwrap().iter().map(|x| &x["point"]).collect();
    assert_eq!(points.len(), 2, "{places}");
    assert!(points.contains(&&json!([0.0, 0.0, 0.0])) && points.contains(&&json!([5.0, 5.0, 0.0])), "{places}");
}
