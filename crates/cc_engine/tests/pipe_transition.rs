//! Transitions between pipe series (#688): pipes of two series meeting are
//! reported missing until a transition joins them, then listed with the
//! adapter as a piece.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

const PVC: &str = "EU-PVCU-1452-PN10";
const PE: &str = "EU-PE100-SDR11";

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn pipe(s: &mut Session, series: &str, size: &str, a: [f64; 2], b: [f64; 2]) {
    let name = format!("{series} {size}");
    if !s.project().types.values().any(|t| t.name == name) {
        run(s, "pipe_type_create", json!({"series": series, "size": size, "name": name}));
    }
    run(s, "pipe_create", json!({"start": a, "end": b, "system": "cold_water", "type": name, "offset": -0.6}));
}

/// A d50 PVC main with a d32 PE branch ending on it.
fn branch() -> Session {
    let mut s = Session::default();
    pipe(&mut s, PVC, "d50", [0.0, 0.0], [5.0, 0.0]);
    pipe(&mut s, PVC, "d50", [5.0, 0.0], [10.0, 0.0]);
    pipe(&mut s, PE, "d32", [5.0, 0.0], [5.0, 8.0]);
    s
}

fn only(s: &mut Session) -> Value {
    let out = run(s, "mep_fittings", json!({}));
    assert_eq!(out["total"], json!(1), "{out}");
    out["fittings"][0].clone()
}

#[test]
fn two_series_meeting_are_missing_a_transition() {
    let mut s = branch();
    let out = run(&mut s, "mep_fittings", json!({}));
    assert_eq!(out["missing"], json!(1), "{out}");
    let tee = only(&mut s);
    assert_eq!((&tee["status"], &tee["reason_code"]), (&json!("missing"), &json!("series")), "{tee}");
    assert_eq!(tee["series"], json!(PVC), "of the main's series: {tee}");
    let takeoff = run(&mut s, "pipe_takeoff", json!({}));
    assert!(takeoff["fittings"].as_array().unwrap().iter().any(|f| f["missing"] == json!(true)), "{takeoff}");
}

#[test]
fn a_transition_makes_it_a_tee_and_an_adapter() {
    let mut s = branch();
    let depth = s.doc.undo_depth();
    let args = json!({"series": PVC, "to": PE, "name": "PVC/PE adapter", "length": 0.04});
    run(&mut s, "pipe_transition_set", args);
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let tee = only(&mut s);
    assert_eq!((&tee["status"], &tee["missing"]), (&json!("composite"), &json!(false)), "{tee}");
    let pieces = tee["pieces"].as_array().unwrap();
    assert_eq!(pieces[0]["kind"], json!("tee"), "{tee}");
    let adapter = pieces.last().unwrap();
    assert_eq!(adapter["name"], json!("PVC/PE adapter d32 × d32"), "{tee}");
    assert_eq!((&adapter["kind"], &adapter["size"]), (&json!("transition"), &json!("d32")));
    let takeoff = run(&mut s, "pipe_takeoff", json!({}));
    let items = takeoff["fittings"].as_array().unwrap();
    assert!(items.iter().all(|f| f["missing"] == json!(false)), "{takeoff}");
    assert_eq!(items.iter().filter(|f| f["kind"] == json!("transition")).count(), 1, "{takeoff}");
    // The PE pipe is cut back past the tee and the adapter.
    let branch = s.project().elements.values().rfind(|e| e.as_segment().is_some()).unwrap().id.0;
    let got = run(&mut s, "element_get", json!({"id": branch}));
    let cut = got["derived"]["cut_length"].as_f64().unwrap();
    assert!(cut < 8.0 - 0.04, "{cut}");

    // It is part of the series: read back, exported and undone with it.
    let got = run(&mut s, "pipe_series_get", json!({"series": PVC}));
    assert_eq!(got["transitions"], json!([{"to": PE, "name": "PVC/PE adapter", "length": 40}]));
    let text = run(&mut s, "pipe_series_export", json!({"series": PVC}))["text"].clone();
    let mut other = Session::default();
    run(&mut other, "pipe_series_import", json!({"text": text}));
    let again = run(&mut other, "pipe_series_get", json!({"series": PVC}));
    assert_eq!(again["transitions"], got["transitions"]);

    run(&mut s, "pipe_transition_delete", json!({"series": PVC, "to": PE}));
    assert_eq!(only(&mut s)["reason_code"], json!("series"));
    run(&mut s, "undo", json!({}));
    assert_eq!(only(&mut s)["status"], json!("composite"));
}

#[test]
fn pipes_in_line_take_the_adapter_alone() {
    let mut s = Session::default();
    pipe(&mut s, PVC, "d32", [0.0, 0.0], [5.0, 0.0]);
    pipe(&mut s, PE, "d32", [5.0, 0.0], [9.0, 0.0]);
    // Declared from either side.
    run(&mut s, "pipe_transition_set", json!({"series": PE, "to": PVC}));
    let f = only(&mut s);
    assert_eq!((&f["status"], &f["series"]), (&json!("matched"), &json!(PE)), "{f}");
    assert!(f["name"].as_str().unwrap().ends_with("d32 × d32"), "{f}");
}

#[test]
fn a_transition_may_list_its_sizes() {
    let mut s = branch();
    let pair = |a: &str, b: &str| json!({"from": a, "to": b});
    // Only d63 to d63: the d32 branch is missing a size.
    run(&mut s, "pipe_transition_set", json!({"series": PVC, "to": PE, "sizes": [pair("d63", "d63")]}));
    assert_eq!(only(&mut s)["reason_code"], json!("sizes"));
    // A d40 end for d32 pipes: the tee takes a d40 branch.
    run(&mut s, "pipe_transition_set", json!({"series": PVC, "to": PE, "sizes": [pair("d40", "d32")]}));
    let tee = only(&mut s);
    assert_eq!(tee["pieces"].as_array().unwrap().last().unwrap()["size"], json!("d40"), "{tee}");
    for bad in [
        json!({"series": PVC, "to": PVC}),
        json!({"series": PVC, "to": "NO-SUCH"}),
        json!({"series": PVC, "to": PE, "length": -1}),
        json!({"series": PVC, "to": PE, "sizes": [pair("d1", "d32")]}),
        json!({"series": PVC, "to": PE, "sizes": [pair("d32", "d1")]}),
    ] {
        assert!(s.execute("pipe_transition_set", bad.clone()).is_err(), "{bad}");
    }
    assert!(s.execute("pipe_transition_delete", json!({"series": PE, "to": PVC})).is_err());
}

#[test]
fn bad_transitions_in_a_file_are_dropped() {
    let mut s = branch();
    run(&mut s, "pipe_transition_set", json!({"series": PVC, "to": PE, "length": 0.04}));
    let mut p = s.project().clone();
    let series = p.pipe_series.values_mut().find(|x| x.code == PVC).unwrap();
    let mut bad = series.transitions[0].clone();
    bad.to = "OTHER".into();
    bad.length = Some(f64::NAN);
    let repeated = series.transitions[0].clone();
    series.transitions.extend([bad, repeated]);
    assert!(p.repair() >= 2);
    let series = p.pipe_series.values().find(|x| x.code == PVC).unwrap();
    assert_eq!(series.transitions.len(), 1);
}
