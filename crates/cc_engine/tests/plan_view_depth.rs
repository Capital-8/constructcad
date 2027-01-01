//! The view depth of floor plans (issue #582): what lies under a plan's
//! level down to its depth is drawn dashed, as seen beyond, in services
//! plans (buried pipes); plans without a depth draw as before.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ViewId;
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v.get("id").and_then(Value::as_u64).or_else(|| v.as_u64()).unwrap()
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ccad-view-depth-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// The styles of the lines of `element` in `view`.
fn styles(s: &mut Session, view: u64, element: u64) -> Vec<LineStyle> {
    let d = s.drawing(ViewId(view)).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { style, element: Some(e), .. } if e.0 == element => Some(*style),
            _ => None,
        })
        .collect()
}

fn dashed(lines: &[LineStyle]) -> bool {
    !lines.is_empty() && lines.iter().all(|s| *s == LineStyle::Hidden)
}

/// The ids and elevations of the template's ground floor and upper level.
fn levels(s: &mut Session) -> ((u64, f64), (u64, f64)) {
    let levels = run(s, "levels_list", json!({}));
    let mut all: Vec<(u64, f64)> = levels
        .as_array()
        .unwrap()
        .iter()
        .map(|l| (l["id"].as_u64().unwrap(), l["elevation"].as_f64().unwrap()))
        .collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    (all[0], all[1])
}

fn pipe(s: &mut Session, ty: u64, level: u64, y: f64, offset: f64) -> u64 {
    let args = json!({"start": [0.0, y], "end": [5.0, y], "system": "cold_water", "type": ty, "level": level, "offset": offset});
    id(&run(s, "pipe_create", args))
}

#[test]
fn buried_pipes_show_dashed_within_the_view_depth() {
    let mut s = Session::default();
    let ((ground, ground_z), (upper, upper_z)) = levels(&mut s);
    let d50 = id(&run(&mut s, "pipe_type_create", json!({"series": "BR-PVC-SOLD", "size": "50 mm"})));
    // Under the upper level's floor by 0.6 m, held by the ground floor.
    let below_upper = pipe(&mut s, d50, ground, 0.0, upper_z - ground_z - 0.6);
    // An irrigation main buried 0.6 m under the ground floor, and a run 3 m down.
    let buried = pipe(&mut s, d50, ground, 2.0, -0.6);
    let deep = pipe(&mut s, d50, ground, 4.0, -3.0);
    let ground_plan = id(&run(&mut s, "view_create", json!({"kind": "plumbing_plan", "level": ground})));
    let upper_plan = id(&run(&mut s, "view_create", json!({"kind": "plumbing_plan", "level": upper})));

    // Without a view depth: the upper plan does not see the run under its
    // floor, the ground floor's plan draws its buried runs as before.
    assert!(styles(&mut s, upper_plan, below_upper).is_empty(), "no depth: not seen");
    let before = styles(&mut s, ground_plan, buried);
    assert!(!before.is_empty() && !before.contains(&LineStyle::Hidden), "{before:?}");
    assert_eq!(run(&mut s, "view_get", json!({"view": upper_plan}))["params"].get("view_depth"), None);

    // A depth of 1 m: the run 0.6 m under the upper floor shows dashed.
    run(&mut s, "view_set", json!({"view": upper_plan, "params": {"view_depth": 1.0}}));
    assert!(dashed(&styles(&mut s, upper_plan, below_upper)), "{:?}", styles(&mut s, upper_plan, below_upper));
    assert!(styles(&mut s, upper_plan, deep).is_empty(), "deeper than the depth: not seen");
    // The ground floor's buried runs are seen beyond, dashed, even the deep one (its own level's).
    run(&mut s, "view_set", json!({"view": ground_plan, "params": {"view_depth": 1.0}}));
    assert!(dashed(&styles(&mut s, ground_plan, buried)), "{:?}", styles(&mut s, ground_plan, buried));
    assert!(dashed(&styles(&mut s, ground_plan, deep)));
    // The upper plan's depth does not reach the ground floor's buried runs.
    assert!(styles(&mut s, upper_plan, buried).is_empty());

    // Out of range depths are refused; null removes it.
    for bad in [json!(0.0), json!(-1.0), json!(1000.0)] {
        let err = s.execute("view_set", json!({"view": upper_plan, "params": {"view_depth": bad}}));
        assert!(err.is_err(), "{bad} accepted");
    }
    assert_eq!(run(&mut s, "view_get", json!({"view": upper_plan}))["params"]["view_depth"], json!(1.0));

    // It round-trips through the file.
    let file = scratch("depth.ccad");
    run(&mut s, "project_save", json!({"path": file}));
    let mut reopened = Session::default();
    let out = run(&mut reopened, "project_open", json!({"path": file}));
    assert_eq!(out["repairs"], 0);
    assert_eq!(run(&mut reopened, "view_get", json!({"view": upper_plan}))["params"]["view_depth"], json!(1.0));
    assert!(dashed(&styles(&mut reopened, upper_plan, below_upper)));

    run(&mut s, "view_set", json!({"view": upper_plan, "params": {"view_depth": null}}));
    assert!(styles(&mut s, upper_plan, below_upper).is_empty(), "depth removed: not seen");
    run(&mut s, "undo", json!({}));
    assert!(dashed(&styles(&mut s, upper_plan, below_upper)), "undo restores the depth");
}
