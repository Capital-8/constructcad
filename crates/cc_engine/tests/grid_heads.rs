//! Grids in elevations and sections (issue #774): `grid_head_set` says per
//! view where their lines end, which ends carry a bubble, moves bubbles
//! sideways with an elbow and hides grids; deleting a grid drops its settings.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::ViewId;
use cc_engine::Session;
use cc_views::{BubbleHandle, LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// Three grids running south to north, named A, B and C, 0.4 m between the
/// last two, over a wall; the session, the south elevation and the grids.
fn grids() -> (Session, u64, [u64; 3]) {
    let mut s = Session::default();
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [5.0, 0.0], "height": 3.0}));
    let made = [("A", 0.0), ("B", 5.0), ("C", 5.4)].map(|(name, x)| {
        run(&mut s, "grid_create", json!({"start": [x, -2.0], "end": [x, 8.0], "name": name}))["id"].as_u64().unwrap()
    });
    let south = cc_core::ViewKind::Elevation { direction: cc_core::Direction::South };
    let view = s.project().views.values().find(|v| v.kind == south).unwrap().id.0;
    (s, view, made)
}

fn bubbles(s: &mut Session, view: u64, grid: u64) -> Vec<BubbleHandle> {
    let d = s.drawing(ViewId(view)).unwrap();
    d.bubbles.iter().filter(|b| b.element.0 == grid).copied().collect()
}

/// The lowest and the highest point of a grid's line.
fn line(s: &mut Session, view: u64, grid: u64) -> (f64, f64) {
    let d = s.drawing(ViewId(view)).unwrap();
    let ends = d.prims.iter().filter_map(|p| match p {
        Prim::Line { a, b, style: LineStyle::Center, element: Some(e), .. } if e.0 == grid => Some([a.y, b.y]),
        _ => None,
    });
    ends.flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), y| (lo.min(y), hi.max(y)))
}

#[test]
fn a_views_grids_end_where_it_says() {
    let (mut s, view, [a, b, c]) = grids();
    let before = line(&mut s, view, a);
    // Room for two rows of dimensions over the bubbles, at the bottom.
    let args = json!({"view": view, "grids": ["A", b], "bottom": -1.8, "heads": "bottom"});
    let out = run(&mut s, "grid_head_set", args);
    assert_eq!((&out["grids"][0]["bottom"], &out["grids"][0]["heads"]), (&json!(-1.8), &json!("bottom")));
    for g in [a, b] {
        assert!((line(&mut s, view, g).0 + 1.8).abs() < 1e-9 && (line(&mut s, view, g).1 - before.1).abs() < 1e-9);
        let [bubble] = bubbles(&mut s, view, g)[..] else { panic!("one bubble") };
        assert!(bubble.start && (bubble.center.y + bubble.radius + 1.8).abs() < 1e-9, "{bubble:?}");
    }
    assert_eq!(line(&mut s, view, c), before, "the others stay");
    // Another view keeps its own.
    let other = s
        .project()
        .views
        .values()
        .find(|v| {
            v.id.0 != view && matches!(v.kind, cc_core::ViewKind::Elevation { direction: cc_core::Direction::North })
        })
        .unwrap()
        .id
        .0;
    assert!((line(&mut s, other, a).0 + 1.8).abs() > 0.1);
    // null puts one end back; view_get lists the grids; undo is one step.
    run(&mut s, "grid_head_set", json!({"view": view, "grids": [a], "bottom": null, "top": 5.0}));
    let got = line(&mut s, view, a);
    assert!((got.0 - before.0).abs() < 1e-9 && (got.1 - 5.0).abs() < 1e-9);
    let listed = run(&mut s, "view_get", json!({"view": view}))["grid_heads"].clone();
    assert_eq!((listed.as_array().unwrap().len(), &listed[0]["top"]), (3, &json!(5.0)));
    run(&mut s, "undo", json!({}));
    assert!((line(&mut s, view, a).0 + 1.8).abs() < 1e-9);
    // Saved and read back.
    let text = cc_core::to_ron(s.project()).unwrap();
    let heads = |p: &cc_core::Project| p.view(ViewId(view)).unwrap().grid_heads.clone();
    assert_eq!(heads(&cc_core::from_ron(&text).unwrap()), heads(s.project()));
    run(&mut s, "grid_head_set", json!({"view": view, "grids": [a, b], "reset": true}));
    assert!(heads(s.project()).is_empty() && line(&mut s, view, a) == before);
}

#[test]
fn close_grids_get_an_elbow_or_hide() {
    let (mut s, view, [_, b, c]) = grids();
    let home = bubbles(&mut s, view, c)[0].center;
    run(&mut s, "grid_head_set", json!({"view": view, "grids": ["C"], "top_elbow": 0.6}));
    assert!((bubbles(&mut s, view, c)[0].center - home - DVec2::new(0.6, 0.0)).length() < 1e-9);
    let top = line(&mut s, view, c).1;
    // With a kink the line ends lower, by the kink and the slant (45 degrees).
    run(&mut s, "grid_head_set", json!({"view": view, "grids": ["C"], "top_elbow_at": 0.2}));
    assert!((line(&mut s, view, c).1 - (top - 0.8)).abs() < 1e-9);
    assert!((bubbles(&mut s, view, c)[0].center - home - DVec2::new(0.6, 0.0)).length() < 1e-9);
    // Hidden in this view, line and bubble; shown again by reset, back home.
    run(&mut s, "grid_head_set", json!({"view": view, "grids": ["C"], "hidden": true}));
    let d = s.drawing(ViewId(view)).unwrap();
    assert!(d.prims.iter().all(|p| p.element().is_none_or(|e| e.0 != c)));
    assert!(d.prims.iter().any(|p| p.element().is_some_and(|e| e.0 == b)));
    run(&mut s, "grid_head_set", json!({"view": view, "grids": ["C"], "reset": true}));
    assert_eq!(bubbles(&mut s, view, c)[0].center, home);
    // A deleted grid leaves nothing behind.
    run(&mut s, "grid_head_set", json!({"view": view, "grids": [c], "bottom": -2.0}));
    run(&mut s, "elements_delete", json!({"ids": [c]}));
    assert!(s.project().view(ViewId(view)).unwrap().grid_heads.is_empty());
}

#[test]
fn grid_head_set_refuses_what_it_cannot_do() {
    let (mut s, view, [a, ..]) = grids();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].clone();
    let wall = s.project().walls().next().unwrap().0.id.0;
    for args in [
        json!({"view": plan, "grids": [a], "bottom": -1.0}),
        json!({"view": view, "grids": [], "bottom": -1.0}),
        json!({"view": view, "grids": ["Z"], "bottom": -1.0}),
        json!({"view": view, "grids": [wall], "bottom": -1.0}),
        json!({"view": view, "grids": [a], "bottom": 1e9}),
        json!({"view": view, "grids": [a], "bottom": 3.0, "top": 2.0}),
        json!({"view": view, "grids": [a], "heads": "start"}),
        json!({"view": view, "grids": [a], "top_elbow": 1e9}),
        json!({"view": view, "grids": [a], "top_elbow_at": -1.0}),
    ] {
        assert!(s.execute("grid_head_set", args.clone()).is_err(), "{args}");
    }
    assert!(s.project().view(ViewId(view)).unwrap().grid_heads.is_empty());
}
