//! DXF exports in the 2004 format (issue #766): true colors, line weights
//! and hatches, in a document other programs take.

use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// A wall with a door, a floor and a hatched region in the first floor plan.
fn plan() -> (Session, u64) {
    let mut s = Session::default();
    let view = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    let wall = run(&mut s, "wall_create", json!({"start": [0, 0], "end": [5, 0]}))["id"].as_u64().unwrap();
    run(&mut s, "door_create", json!({"wall": wall, "offset": 2.5}));
    let corner = json!({"view": view, "a": [0, 0], "b": [5, 0], "offset": 1.0});
    run(&mut s, "dimension_create", corner);
    (s, view)
}

fn export(s: &mut Session, view: u64, version: &str) -> Vec<(u16, String)> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("ccad-dxf-modern-{}-{n}.dxf", std::process::id()));
    run(s, "view_export", json!({"view": view, "path": path, "dxf_version": version}));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).ok();
    let text: String = bytes.iter().map(|b| char::from(*b)).collect();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len() % 2, 0);
    lines.chunks(2).map(|c| (c[0].trim().parse().unwrap(), c[1].to_string())).collect()
}

fn count(pairs: &[(u16, String)], kind: &str) -> usize {
    pairs.iter().filter(|(c, v)| *c == 0 && v == kind).count()
}

#[test]
fn a_plan_is_written_with_weights_colors_and_hatches() {
    let (mut s, view) = plan();
    let old = export(&mut s, view, "r12");
    let new = export(&mut s, view, "r2004");
    assert!(old.contains(&(1, "AC1009".into())) && new.contains(&(1, "AC1018".into())));
    assert!(count(&old, "SOLID") > 0 && count(&new, "SOLID") == 0 && count(&new, "HATCH") > 0);
    assert!(count(&new, "POLYLINE") == 0 && count(&new, "VERTEX") == 0);
    assert_eq!(count(&old, "POLYLINE"), count(&new, "LWPOLYLINE"));
    assert_eq!(count(&old, "DIMENSION"), count(&new, "DIMENSION"));
    assert!(new.iter().any(|(c, v)| *c == 370 && v == "50"), "the cut lines' weight");
    // Every handle is its own, and the next one is free.
    let handles: Vec<u32> = new
        .iter()
        .enumerate()
        .filter(|(i, (c, _))| (*c == 5 || *c == 105) && *i > 0 && new[*i - 1].1 != "$HANDSEED")
        .map(|(_, (_, v))| u32::from_str_radix(v, 16).unwrap())
        .collect();
    assert_eq!(handles.iter().collect::<BTreeSet<_>>().len(), handles.len());
    let seed = new.iter().position(|(_, v)| v == "$HANDSEED").unwrap();
    let seed = u32::from_str_radix(&new[seed + 1].1, 16).unwrap();
    assert!(handles.iter().all(|h| *h < seed));
    // Every owner exists.
    let known: BTreeSet<u32> = handles.into_iter().chain([0]).collect();
    for (_, v) in new.iter().filter(|(c, _)| *c == 330) {
        assert!(known.contains(&u32::from_str_radix(v, 16).unwrap()), "owner {v}");
    }
    let bad = json!({"view": view, "path": "x.dxf", "dxf_version": "1999"});
    assert_eq!(s.execute("view_export", bad).unwrap_err().code, ErrorCode::InvalidArguments);
}

/// A wall hatched with diagonal lines: one `HATCH` with the pattern, in
/// place of its lines.
#[test]
fn pattern_lines_become_a_hatch() {
    let (mut s, view) = plan();
    let cut = json!({"cut_fill": {"pattern": "Diagonal", "color": [200, 0, 0]}});
    run(&mut s, "view_graphics_set", json!({"view": view, "category": "wall", "overrides": cut}));
    let old = export(&mut s, view, "r12");
    let new = export(&mut s, view, "r2004");
    let patterns = new.iter().filter(|(c, v)| *c == 2 && v == "CC_LINES").count();
    assert!(patterns > 0, "a hatch with a pattern");
    assert!(count(&new, "LINE") + 10 < count(&old, "LINE"), "its lines are not drawn apart");
    assert!(new.iter().any(|(c, v)| *c == 53 && v.starts_with("45")));
    assert!(new.iter().any(|(c, v)| *c == 420 && *v == (200u32 << 16).to_string()));
}
