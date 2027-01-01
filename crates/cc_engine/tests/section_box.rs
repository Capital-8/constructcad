//! The section box of a 3D view: set, fitted, moved, turned off and
//! removed with `section_box_set`, undone and saved, and cutting the
//! model in the view's drawing.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::section_box::SectionBox;
use cc_engine::Session;
use cc_views::Prim;
use glam::DVec3;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn house() -> Session {
    let mut s = Session::default();
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/casa_simples.ccad");
    run(&mut s, "project_open", json!({"path": sample}));
    s
}

fn view_3d(s: &Session) -> cc_core::ViewId {
    s.project().views.values().find(|v| v.name == "{3D}").unwrap().id
}

fn section_box(s: &Session) -> Option<SectionBox> {
    s.project().view(view_3d(s)).unwrap().kind.section_box().copied()
}

/// The number of model lines in the 3D view's drawing.
fn model_lines(s: &mut Session) -> usize {
    let view = view_3d(s);
    let d = s.drawing(view).unwrap();
    d.own_prims().iter().filter(|p| matches!(p, Prim::Line { element: Some(_), .. })).count()
}

#[test]
fn a_box_from_corners_is_set_undone_and_saved() {
    let mut s = house();
    assert_eq!(section_box(&s), None);
    let out = run(&mut s, "section_box_set", json!({"view": "{3D}", "corners": [[0, 0, 0], [4, 3, 2]]}));
    assert!(out["params"]["section_box"].is_object(), "{out}");
    let b = section_box(&s).unwrap();
    assert!(b.active);
    assert!(
        b.center.abs_diff_eq(DVec3::new(2.0, 1.5, 1.0), 1e-9) && b.half.abs_diff_eq(DVec3::new(2.0, 1.5, 1.0), 1e-9)
    );

    let path = std::env::temp_dir().join(format!("ccad-section-box-{}.ccad", std::process::id()));
    run(&mut s, "project_save", json!({"path": path}));
    let mut again = Session::default();
    run(&mut again, "project_open", json!({"path": path}));
    assert_eq!(section_box(&again), Some(b));
    let _ = std::fs::remove_file(&path);

    run(&mut s, "undo", json!({}));
    assert_eq!(section_box(&s), None);
}

#[test]
fn a_box_fits_the_model_or_elements_and_its_sides_move() {
    let mut s = house();
    // No box and no corners: one around the whole model.
    run(&mut s, "section_box_set", json!({"view": "{3D}"}));
    let whole = section_box(&s).unwrap();
    let walls = run(&mut s, "elements_list", json!({"category": "wall"}));
    let wall = walls[0]["id"].as_u64().unwrap();
    run(&mut s, "section_box_set", json!({"view": "{3D}", "elements": [wall]}));
    let one = section_box(&s).unwrap();
    assert!(one.half.max_element() < whole.half.max_element() + 1e-9, "{one:?} {whole:?}");

    let top = one.side_center(cc_core::section_box::BoxSide::Top).z;
    run(&mut s, "section_box_set", json!({"view": "{3D}", "side": "top", "offset": -0.5}));
    let lowered = section_box(&s).unwrap();
    assert!((lowered.side_center(cc_core::section_box::BoxSide::Top).z - (top - 0.5)).abs() < 1e-9);
    assert!(
        (lowered.side_center(cc_core::section_box::BoxSide::Bottom).z
            - one.side_center(cc_core::section_box::BoxSide::Bottom).z)
            .abs()
            < 1e-9
    );
}

#[test]
fn the_box_cuts_the_drawing_until_turned_off_or_removed() {
    let mut s = house();
    let all = model_lines(&mut s);
    assert!(all > 0);
    // A thin slice of the model: less to draw.
    run(&mut s, "section_box_set", json!({"view": "{3D}", "corners": [[-50, -50, 0], [2, 50, 1]]}));
    let cut = model_lines(&mut s);
    assert!(cut < all, "{cut} {all}");
    run(&mut s, "section_box_set", json!({"view": "{3D}", "active": false}));
    assert!(!section_box(&s).unwrap().active);
    assert_eq!(model_lines(&mut s), all);
    run(&mut s, "section_box_set", json!({"view": "{3D}", "remove": true}));
    assert_eq!(section_box(&s), None);
    // Nothing left to remove.
    assert!(s.execute("section_box_set", json!({"view": "{3D}", "remove": true})).is_err());
}

#[test]
fn bad_boxes_and_other_views_are_refused() {
    let mut s = house();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].clone();
    assert!(s.execute("section_box_set", json!({"view": plan, "corners": [[0, 0, 0], [1, 1, 1]]})).is_err());
    let refused = [
        json!({"view": "{3D}", "corners": [[0, 0, 0], [1e9, 1, 1]]}),
        json!({"view": "{3D}", "corners": [[0, 0, 0], [1, 1, 1]], "rotation": 400}),
        json!({"view": "{3D}", "side": "top"}),
        json!({"view": "{3D}", "side": "up", "offset": 1}),
        json!({"view": "{3D}", "corners": [[0, 0, 0], [1, 1, 1]], "elements": [1]}),
    ];
    for args in refused {
        assert!(s.execute("section_box_set", args.clone()).is_err(), "{args}");
    }
    assert_eq!(section_box(&s), None);
    // view_set checks a box patched into the params.
    let bad = json!({"active": true, "center": [0, 0, 0], "half": [0, 1, 1]});
    assert!(s.execute("view_set", json!({"view": "{3D}", "params": {"section_box": bad}})).is_err());
    let good = json!({"active": true, "center": [0, 0, 0], "half": [1, 1, 1]});
    run(&mut s, "view_set", json!({"view": "{3D}", "params": {"section_box": good}}));
    assert!(section_box(&s).is_some());
}

/// Issue 797: the section box of a reinforcement view cuts the bars it draws too.
#[test]
fn a_reinforcement_view_cuts_its_bars() {
    let mut s = Session::default();
    let c = run(&mut s, "column_create", json!({"position": [0, 0], "height": 3.0}))["id"].clone();
    let set =
        run(&mut s, "rebar_create", json!({"host": c, "layout": "perimeter", "count": 8}))["id"].as_u64().unwrap();
    let ties = run(&mut s, "rebar_create", json!({"host": c, "layout": "stirrups"}))["id"].as_u64().unwrap();
    let view = run(&mut s, "view_create", json!({"kind": "rebar"}))["id"].as_u64().unwrap();
    let drawn = |s: &mut Session, id: u64| -> f64 {
        let d = s.drawing(cc_core::ViewId(view)).unwrap();
        let lines = d.prims.iter().filter_map(|p| match p {
            cc_views::Prim::Line { a, b, element: Some(e), .. } if e.0 == id => Some(a.distance(*b)),
            _ => None,
        });
        lines.sum()
    };
    let whole = (drawn(&mut s, set), drawn(&mut s, ties));
    let bar = {
        let g = s.geometry();
        g.rebar[&cc_core::ElementId(set)].bar_length()
    };
    run(&mut s, "section_box_set", json!({"view": view, "corners": [[-0.5, -0.5, 1.0], [0.5, 0.5, 1.5]]}));
    let cut = (drawn(&mut s, set), drawn(&mut s, ties));
    assert!((cut.0 / whole.0 - 0.5 / bar).abs() < 1e-6, "{cut:?} of {whole:?}, bars of {bar}");
    assert!(cut.1 > 0.0 && cut.1 < 0.25 * whole.1, "{cut:?} of {whole:?}");
    // The quantities are the model's, not the view's.
    assert!((s.geometry().rebar[&cc_core::ElementId(set)].bar_length() - bar).abs() < 1e-12);
}
