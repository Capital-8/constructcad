//! Rooms colored by a value in floor plans: set, listed with their legend
//! entries, drawn under the linework with a legend, undone, refused where
//! they make no sense, and repaired in files.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use cc_views::Prim;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn house() -> (Session, u64) {
    let mut s = Session::default();
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/casa_simples.ccad");
    run(&mut s, "project_open", json!({"path": sample}));
    let plan = run(&mut s, "views_list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["category"] == "floor_plan")
        .map(|v| v["id"].as_u64().unwrap())
        .unwrap();
    (s, plan)
}

fn rooms(s: &mut Session) -> Vec<u64> {
    run(s, "elements_list", json!({"category": "room"}))
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_u64().unwrap())
        .collect()
}

/// Fills of `color` in the plan's drawing, and the index of the first of them.
fn fills(s: &mut Session, plan: u64, rgb: [u8; 3]) -> (usize, Option<usize>) {
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    let at: Vec<usize> = d
        .prims
        .iter()
        .enumerate()
        .filter(|(_, p)| matches!(p, Prim::Fill { color, .. } if color[..3] == rgb && color[3] > 100))
        .map(|(i, _)| i)
        .collect();
    (at.len(), at.first().copied())
}

fn texts(s: &mut Session, plan: u64) -> Vec<String> {
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn rooms_are_colored_by_name_with_a_legend_and_undone() {
    let (mut s, plan) = house();
    let ids = rooms(&mut s);
    assert_eq!(ids.len(), 2);
    for (id, name) in ids.iter().zip(["Sala", "sala "]) {
        run(&mut s, "element_set", json!({"id": id, "params": {"name": name}}));
    }
    let out = run(&mut s, "room_colors_set", json!({"view": plan, "by": "name", "colors": {"Sala": "#ff0000"}}));
    let entries = out["entries"].as_array().unwrap();
    // Names match without regard to case or spaces: one value, two rooms.
    assert_eq!(entries.len(), 1, "{out}");
    assert_eq!(entries[0]["color"], "#ff0000");
    assert_eq!(entries[0]["rooms"], 2);
    assert_eq!(entries[0]["own_color"], true);
    assert!(out["room_colors"]["legend_at"].is_array());

    // Both rooms filled red, under the model's linework (before the first line).
    let (count, first) = fills(&mut s, plan, [255, 0, 0]);
    assert_eq!(count, 3, "two rooms and the legend's swatch");
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    let first_line = d.prims.iter().position(|p| matches!(p, Prim::Line { .. })).unwrap();
    assert!(first.unwrap() < first_line);
    assert!(texts(&mut s, plan).iter().any(|t| t.starts_with("Sala  (2)")), "{:?}", texts(&mut s, plan));

    // Without the legend; then undone back to no colors at all.
    run(&mut s, "room_colors_set", json!({"view": plan, "legend": false}));
    assert_eq!(fills(&mut s, plan, [255, 0, 0]).0, 2);
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert_eq!(fills(&mut s, plan, [255, 0, 0]).0, 0);
    assert_eq!(run(&mut s, "room_colors_get", json!({"view": plan}))["room_colors"], Value::Null);
}

#[test]
fn area_ranges_number_and_removal() {
    let (mut s, plan) = house();
    let out = run(&mut s, "room_colors_set", json!({"view": plan, "by": "area", "area_step": 1000}));
    let entries = out["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "every room in the first range: {out}");
    assert_eq!(entries[0]["key"], "0");
    let area: f64 = entries[0]["area"].as_f64().unwrap();
    assert!(area > 1.0, "{out}");

    // A color by the range's key; switching the value keeps it for later.
    run(&mut s, "room_colors_set", json!({"view": plan, "colors": {"0": "#00ff00"}}));
    assert_eq!(fills(&mut s, plan, [0, 255, 0]).0, 3);
    let out = run(&mut s, "room_colors_set", json!({"view": plan, "by": "number", "title": "Rooms"}));
    assert_eq!(out["room_colors"]["by"], "number");
    assert!(texts(&mut s, plan).contains(&"Rooms".to_string()));
    run(&mut s, "room_colors_set", json!({"view": plan, "by": "area"}));
    assert_eq!(fills(&mut s, plan, [0, 255, 0]).0, 3);

    // A placed legend stays where it was put.
    let out = run(&mut s, "room_colors_set", json!({"view": plan, "legend_at": [50.0, 40.0]}));
    assert_eq!(out["room_colors"]["legend_at"], json!([50.0, 40.0]));
    assert_eq!(out["room_colors"]["legend_placed"], true);
    // The drawing keeps the legend's box, its top left corner there, to pick and move it.
    let (lo, hi) = s.drawing(cc_core::ViewId(plan)).unwrap().room_legend.unwrap();
    assert!((lo.x - 50.0).abs() < 1e-9 && (hi.y - 40.0).abs() < 1e-9, "{lo} {hi}");
    // `null` puts it back beside the rooms.
    let out = run(&mut s, "room_colors_set", json!({"view": plan, "legend_at": null}));
    assert_eq!(out["room_colors"]["legend_placed"], false);

    run(&mut s, "room_colors_set", json!({"view": plan, "remove": true}));
    assert_eq!(fills(&mut s, plan, [0, 255, 0]).0, 0);
}

#[test]
fn bad_values_and_other_views_are_refused() {
    let (mut s, plan) = house();
    for args in [
        json!({"view": plan, "by": "colour"}),
        json!({"view": plan, "area_step": 0}),
        json!({"view": plan, "colors": {"sala": "red"}}),
        json!({"view": plan, "legend_at": [1e9, 0]}),
    ] {
        assert!(s.execute("room_colors_set", args.clone()).is_err(), "{args}");
    }
    let three_d = run(&mut s, "views_list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["category"] != "floor_plan")
        .map(|v| v["id"].as_u64().unwrap())
        .unwrap();
    assert!(s.execute("room_colors_set", json!({"view": three_d, "by": "name"})).is_err());
}

#[test]
fn files_with_bad_room_colors_are_repaired() {
    let (s, plan) = house();
    let mut p = s.project().clone();
    let mut c = cc_core::room_colors::RoomColors::new(cc_core::room_colors::ColorBy::Area);
    c.area_step = -1.0;
    p.views.get_mut(&cc_core::ViewId(plan)).unwrap().room_colors = Some(c.clone());
    let other = p.views.values().find(|v| !matches!(v.kind, cc_core::ViewKind::FloorPlan { .. })).unwrap().id;
    p.views.get_mut(&other).unwrap().room_colors = Some(c);
    assert_eq!(p.repairs_needed(), 2);
    // Loading repairs them.
    let back = cc_core::from_ron(&cc_core::to_ron(&p).unwrap()).unwrap();
    let fixed = back.view(cc_core::ViewId(plan)).unwrap().room_colors.as_ref().unwrap();
    assert_eq!(fixed.area_step, cc_core::room_colors::DEFAULT_AREA_STEP);
    assert!(back.view(other).unwrap().room_colors.is_none());
}
