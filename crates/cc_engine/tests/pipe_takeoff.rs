//! The pipe takeoff (#696): bars of the stock length, couplings on long
//! runs, the fittings counted with them, and the CSV.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn series_type(s: &mut Session, size: &str) -> u64 {
    run(s, "pipe_type_create", json!({"series": "BR-PVC-SOLD", "size": size}))["id"].as_u64().unwrap()
}

fn pipe(s: &mut Session, t: u64, a: [f64; 2], b: [f64; 2]) {
    run(s, "pipe_create", json!({"start": a, "end": b, "system": "cold_water", "type": t, "offset": 0.5}));
}

fn near(v: &Value, want: f64) -> bool {
    v.as_f64().is_some_and(|v| (v - want).abs() < 1e-6)
}

/// A 14 m run of 25 mm with a tee 4 m from its start.
fn model() -> (Session, u64) {
    let mut s = Session::default();
    let d25 = series_type(&mut s, "25 mm");
    pipe(&mut s, d25, [0.0, 0.0], [14.0, 0.0]);
    pipe(&mut s, d25, [4.0, 0.0], [4.0, 2.0]);
    (s, d25)
}

#[test]
fn long_runs_take_bars_and_couplings() {
    let (mut s, d25) = model();
    let out = run(&mut s, "pipe_takeoff", json!({}));
    let pipes = out["pipes"].as_array().unwrap();
    assert_eq!(pipes.len(), 1, "{out}");
    let p = &pipes[0];
    assert_eq!((&p["type"], &p["series"], &p["size"]), (&json!(d25), &json!("BR-PVC-SOLD"), &json!("25 mm")));
    assert_eq!((&p["runs"], &p["stock_assumed"]), (&json!(2), &json!(true)));
    assert!(near(&p["length"], 16.0) && near(&p["stock_length"], 6.0), "{p}");
    assert!(p["cut_length"].as_f64().unwrap() < 16.0, "less the tee: {p}");
    // The tee splits the run: about 10, 4 and 2 m, so 6 + 4, 4 + 2: three bars, one coupling.
    assert_eq!(p["cuts"].as_array().unwrap().len(), 3, "{p}");
    assert_eq!((&p["bars"], &p["bars_to_buy"], &p["couplings"]), (&json!(3), &json!(3), &json!(1)));
    let fittings = out["fittings"].as_array().unwrap();
    let count = |kind: &str| -> u64 {
        fittings.iter().filter(|f| f["kind"] == json!(kind)).map(|f| f["count"].as_u64().unwrap()).sum()
    };
    assert_eq!((count("coupling"), count("tee")), (1, 1), "{out}");
    assert!(fittings.iter().all(|f| f["missing"] == json!(false) && f["size"] == json!("25 mm")), "{out}");
}

#[test]
fn the_series_keeps_its_stock_lengths_and_waste() {
    let (mut s, _) = model();
    let depth = s.doc.undo_depth();
    let args = json!({"series": "BR-PVC-SOLD", "stock_length": 3.0, "waste_percent": 10.0, "sizes": {"25 mm": 4.0}});
    run(&mut s, "pipe_series_set", args);
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let p = run(&mut s, "pipe_takeoff", json!({"stock_length": 6.0}))["pipes"][0].clone();
    assert!(near(&p["stock_length"], 4.0), "the size's own: {p}");
    assert_eq!(p["stock_assumed"], json!(false));
    let (bars, buy) = (p["bars"].as_u64().unwrap(), p["bars_to_buy"].as_u64().unwrap());
    assert_eq!(buy, (bars as f64 * 1.1).ceil() as u64, "{p}");
    // It goes through a series file, in millimeters.
    let got = run(&mut s, "pipe_series_get", json!({"series": "BR-PVC-SOLD"}));
    let row = got["pipes"].as_array().unwrap().iter().find(|r| r["size"] == json!("25 mm")).unwrap().clone();
    assert!(near(&got["stock"], 3000.0) && near(&row["stock"], 4000.0) && near(&got["waste"], 10.0), "{got}");
    let text = run(&mut s, "pipe_series_export", json!({"series": "BR-PVC-SOLD"}))["text"].clone();
    let mut other = Session::default();
    run(&mut other, "pipe_series_import", json!({"text": text, "on_clash": "replace"}));
    let again = run(&mut other, "pipe_series_get", json!({"series": "BR-PVC-SOLD"}));
    assert_eq!((&again["stock"], &again["pipes"], &again["waste"]), (&got["stock"], &got["pipes"], &got["waste"]));
    // Zero takes them away.
    run(&mut s, "pipe_series_set", json!({"series": "BR-PVC-SOLD", "sizes": {"25 mm": 0}}));
    let p = run(&mut s, "pipe_takeoff", json!({}))["pipes"][0].clone();
    assert!(near(&p["stock_length"], 3.0), "{p}");
    for bad in [
        json!({"stock_length": -1}),
        json!({"stock_length": 1e6}),
        json!({"waste_percent": 101}),
        json!({"sizes": {"no such size": 6}}),
    ] {
        let mut args = bad.clone();
        args["series"] = json!("BR-PVC-SOLD");
        assert!(s.execute("pipe_series_set", args).is_err(), "{bad}");
    }
}

#[test]
fn the_takeoff_goes_to_csv() {
    let (mut s, _) = model();
    let path = std::env::temp_dir().join(format!("cc-pipe-takeoff-{}.csv", std::process::id()));
    let out = run(&mut s, "pipe_takeoff_export", json!({"path": path}));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(out["rows"], json!(3), "pipe, coupling and tee: {text}");
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    let sep = if cc_views::format::number(0.5, 1).contains(',') { ';' } else { ',' };
    let cells: Vec<&str> = lines[1].split(sep).collect();
    assert_eq!(cells.len(), 8, "{text}");
    assert_eq!((cells[0], cells[2], cells[4]), ("BR-PVC-SOLD", "25 mm", "3"), "{text}");
    assert!(s.execute("pipe_takeoff_export", json!({"path": ""})).is_err());
}

#[test]
fn levels_and_empty_models() {
    let (mut s, _) = model();
    let levels = run(&mut s, "levels_list", json!({}));
    let last = levels.as_array().unwrap().last().unwrap()["id"].clone();
    let out = run(&mut s, "pipe_takeoff", json!({"level": last}));
    assert_eq!(out, json!({"pipes": [], "fittings": [], "supports": []}), "the pipes are on the first level");
    assert!(s.execute("pipe_takeoff", json!({"stock_length": 0})).is_err());
    let out = run(&mut Session::default(), "pipe_takeoff", json!({}));
    assert_eq!(out, json!({"pipes": [], "fittings": [], "supports": []}));
}
