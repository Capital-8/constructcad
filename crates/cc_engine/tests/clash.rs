//! Clash detection: tests of one set of categories against another, runs
//! that keep the review of what they found, and BCF files written and read.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// A wall along X at y = 2, a pipe through it and a pipe clear of it.
fn model() -> (Session, u64, u64, u64) {
    let mut s = Session::default();
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0, 2], "end": [4, 2]})));
    let through = id(&run(&mut s, "pipe_create", json!({"start": [2, 0], "end": [2, 4], "offset": 1.0})));
    let clear = id(&run(&mut s, "pipe_create", json!({"start": [6, 0], "end": [6, 4], "offset": 1.0})));
    (s, wall, through, clear)
}

#[test]
fn runs_find_clashes_and_keep_their_review() {
    let (mut s, wall, through, _) = model();
    let t = run(&mut s, "clash_test_create", json!({"name": "Pipes x Walls", "a": ["pipe"], "b": ["Wall"]}));
    assert_eq!(t["a"], json!(["pipe"]));
    assert_eq!(fails(&mut s, "clash_test_create", json!({"name": "pipes x walls"})), ErrorCode::Rejected);
    assert_eq!(fails(&mut s, "clash_test_create", json!({"name": "X", "a": ["nothing"]})), ErrorCode::InvalidArguments);
    assert_eq!(
        fails(&mut s, "clash_test_create", json!({"name": "X", "tolerance": -1.0})),
        ErrorCode::InvalidArguments
    );

    let r = run(&mut s, "clash_test_run", json!({"test": "Pipes x Walls"}));
    assert_eq!((r["found"].as_u64(), r["new"].as_u64(), r["cut_short"].as_bool()), (Some(1), Some(1), Some(false)));
    let got = run(&mut s, "clash_test_get", json!({"test": "Pipes x Walls"}));
    let c = &got["clashes"][0];
    assert_eq!((c["a"]["id"].as_u64(), c["b"]["id"].as_u64()), (Some(through), Some(wall)), "{c}");
    assert_eq!(c["status"], "new");
    // The overlap is in the wall, round the pipe's axis at 1 m.
    let p = c["point"].as_array().unwrap();
    assert!((p[0].as_f64().unwrap() - 2.0).abs() < 0.01 && (p[1].as_f64().unwrap() - 2.0).abs() < 0.01, "{c}");
    assert!((p[2].as_f64().unwrap() - 1.0).abs() < 0.05, "{c}");
    assert!(c["depth"].as_f64().unwrap() > 0.0 && c["volume"].as_f64().unwrap() > 0.0);

    // Reviewed with a note, it stays so when found again.
    run(&mut s, "clash_set", json!({"test": "Pipes x Walls", "clashes": [1], "status": "reviewed", "note": "Sleeve"}));
    assert_eq!(fails(&mut s, "clash_set", json!({"test": "Pipes x Walls", "clashes": [2]})), ErrorCode::NotFound);
    assert_eq!(
        fails(&mut s, "clash_set", json!({"test": "Pipes x Walls", "clashes": [1], "status": "done"})),
        ErrorCode::InvalidArguments
    );
    run(&mut s, "clash_test_run", json!({"test": "Pipes x Walls"}));
    let c = run(&mut s, "clash_test_get", json!({"test": "Pipes x Walls"}))["clashes"][0].clone();
    assert_eq!((c["status"].as_str(), c["note"].as_str()), (Some("reviewed"), Some("Sleeve")));

    // Moved clear of the wall, the pipe's clash is resolved; undoing the run brings it back.
    run(&mut s, "elements_move", json!({"ids": [through], "delta": [10.0, 0.0]}));
    let r = run(&mut s, "clash_test_run", json!({"test": "Pipes x Walls"}));
    assert_eq!((r["found"].as_u64(), r["resolved"].as_u64()), (Some(0), Some(1)));
    let open = run(&mut s, "clash_test_get", json!({"test": "Pipes x Walls", "status": ["new", "active", "reviewed"]}));
    assert_eq!(open["clashes"], json!([]));
    run(&mut s, "undo", json!({}));
    let c = run(&mut s, "clash_test_get", json!({"test": "Pipes x Walls"}))["clashes"][0].clone();
    assert_eq!(c["status"], "reviewed");
    run(&mut s, "undo", json!({}));

    // A test of everything against everything finds the same pair once.
    run(&mut s, "clash_test_create", json!({"name": "All"}));
    let r = run(&mut s, "clash_test_run", json!({"test": "All"}));
    assert_eq!(r["found"].as_u64(), Some(1), "{r}");
    run(&mut s, "clash_test_set", json!({"test": "All", "name": "Everything", "tolerance": 0.5}));
    let r = run(&mut s, "clash_test_run", json!({"test": "Everything"}));
    assert_eq!(r["found"].as_u64(), Some(0), "a pipe thinner than the tolerance: {r}");
    run(&mut s, "clash_test_delete", json!({"test": "Everything"}));
    assert_eq!(run(&mut s, "clash_tests_list", json!({})).as_array().unwrap().len(), 1);
}

#[test]
fn clashes_go_to_bcf_and_back() {
    let (mut s, wall, through, _) = model();
    run(&mut s, "clash_test_create", json!({"name": "MEP", "a": ["pipe"], "b": ["wall"]}));
    run(&mut s, "clash_test_run", json!({"test": "MEP"}));
    run(&mut s, "clash_set", json!({"test": "MEP", "clashes": [1], "note": "Cut a sleeve"}));
    let dir = std::env::temp_dir().join(format!("cc_clash_bcf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("clashes.bcf");
    let out = run(&mut s, "bcf_export", json!({"path": path}));
    assert_eq!(out["topics"].as_u64(), Some(1));

    let read = run(&mut s, "bcf_read", json!({"path": path}));
    let t = &read["topics"][0];
    assert_eq!((t["type"].as_str(), t["status"].as_str()), (Some("Clash"), Some("Open")));
    let mut elements: Vec<u64> = t["elements"].as_array().unwrap().iter().map(|e| e.as_u64().unwrap()).collect();
    elements.sort_unstable();
    let mut want = vec![wall, through];
    want.sort_unstable();
    assert_eq!(elements, want);
    assert_eq!(t["missing"].as_u64(), Some(0));
    assert_eq!(t["comments"][0]["text"], "Cut a sleeve");
    assert!(t["camera"]["position"].is_array());

    // Approved clashes are left out unless asked for.
    run(&mut s, "clash_set", json!({"test": "MEP", "clashes": [1], "status": "approved"}));
    assert_eq!(run(&mut s, "bcf_export", json!({"path": path}))["topics"].as_u64(), Some(0));
    let all = run(&mut s, "bcf_export", json!({"path": path, "include_closed": true}));
    assert_eq!(all["topics"].as_u64(), Some(1));
    assert_eq!(run(&mut s, "bcf_read", json!({"path": path}))["topics"][0]["status"], "Closed");

    std::fs::write(dir.join("bad.bcf"), b"not a zip").unwrap();
    assert_eq!(fails(&mut s, "bcf_read", json!({"path": dir.join("bad.bcf")})), ErrorCode::InvalidArguments);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn clash_tests_survive_a_save_and_repair() {
    let (mut s, ..) = model();
    run(&mut s, "clash_test_create", json!({"name": "MEP", "a": ["pipe"], "b": ["wall"]}));
    run(&mut s, "clash_test_run", json!({"test": "MEP"}));
    let ron = cc_core::to_ron(s.project()).unwrap();
    let (back, repairs) = cc_core::from_ron_with_repairs(&ron).unwrap();
    assert_eq!(repairs, 0);
    assert_eq!(back.clash_tests, s.project().clash_tests);
}
