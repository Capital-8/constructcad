//! Crop settings (Clip to Crop, Show Crop Outline and Annotation
//! Margin): Clip to Crop switches the clipping on and off without losing the
//! crop, the boundary never reaches the drawing unless it is printed, and
//! none of it moves the marks of the view in other views.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ViewId, ViewKind};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn first_plan(s: &mut Session) -> ViewId {
    let plans = run(s, "views_list", json!({"category": "floor_plan"}));
    ViewId(plans[0]["id"].as_u64().unwrap())
}

/// The rightmost point of the lines of elements in a view's drawing.
fn rightmost(s: &mut Session, view: ViewId) -> f64 {
    let d = s.drawing(view).unwrap();
    d.own_prims()
        .iter()
        .filter_map(|p| match p {
            Prim::Line { a, b, element: Some(_), .. } => Some(a.x.max(b.x)),
            _ => None,
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// A plan with a 10 m wall, cropped to its first 4 m.
fn cropped_plan() -> (Session, ViewId) {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [10.0, 0.0]}));
    run(&mut s, "view_set", json!({"view": plan.0, "crop": [[-1.0, -2.0], [4.0, 2.0]]}));
    (s, plan)
}

#[test]
fn crop_view_switches_the_clipping_and_keeps_the_crop() {
    let (mut s, plan) = cropped_plan();
    let out = run(&mut s, "view_get", json!({"view": plan.0}));
    assert_eq!(out["crop_settings"]["active"], true, "a crop clips by default");
    assert_eq!(out["crop_settings"]["visible"], false);
    assert!(rightmost(&mut s, plan) <= 4.0 + 1e-9);

    let out = run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"active": false}}));
    assert_eq!(out["crop_settings"]["active"], false);
    assert_eq!(out["crop"], json!([[-1.0, -2.0], [4.0, 2.0]]), "the crop is kept");
    assert!(rightmost(&mut s, plan) > 9.0, "nothing is clipped");

    // One undo step brings the clipping back.
    run(&mut s, "undo", json!({}));
    assert!(rightmost(&mut s, plan) <= 4.0 + 1e-9);
}

#[test]
fn the_boundary_shows_on_screen_only_unless_printed() {
    let (mut s, plan) = cropped_plan();
    let boundary_lines = |s: &mut Session| {
        let d = s.drawing(plan).unwrap();
        d.prims
            .iter()
            .filter(|p| matches!(p, Prim::Line { style: LineStyle::Annotation, element: None, pen: Some(_), .. }))
            .count()
    };
    let before = boundary_lines(&mut s);
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"visible": true}}));
    assert_eq!(boundary_lines(&mut s), before, "visible alone draws nothing on paper");
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"printed": true, "annotation": true}}));
    assert_eq!(boundary_lines(&mut s), before + 8, "the crop and the annotation crop");
}

#[test]
fn settings_are_checked() {
    let (mut s, plan) = cropped_plan();
    let bad = |s: &mut Session, patch: Value| s.execute("view_set", json!({"view": plan.0, "crop_settings": patch}));
    assert!(bad(&mut s, json!({"offsets": {"left": -1.0}})).is_err());
    assert!(bad(&mut s, json!({"offsets": {"top": 500.0}})).is_err());
    assert!(bad(&mut s, json!({"zoom": true})).is_err(), "unknown field");
    let out = run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"offsets": {"left": 25.0}}}));
    assert_eq!(out["crop_settings"]["offsets"]["left"], 25.0);
    assert_eq!(out["crop_settings"]["offsets"]["top"], 10.0, "other sides keep theirs");
    // Views that cannot be cropped take none.
    let legend = run(&mut s, "view_create", json!({"kind": "legend"}))["id"].as_u64().unwrap();
    assert!(s.execute("view_set", json!({"view": legend, "crop_settings": {"visible": true}})).is_err());
    assert!(run(&mut s, "view_get", json!({"view": legend}))["crop_settings"].is_null());
}

#[test]
fn a_section_crop_does_not_move_its_line_in_the_plan() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [10.0, 0.0]}));
    let section = run(&mut s, "view_create", json!({"kind": "section", "start": [2.0, -3.0], "end": [2.0, 3.0]}));
    let section = ViewId(section["id"].as_u64().unwrap());
    let mark = |s: &mut Session| {
        let d = s.drawing(plan).unwrap();
        let m = d.sections.iter().find(|m| m.view == section).expect("the section's line");
        (m.start, m.end)
    };
    let before = mark(&mut s);
    // Crop the section to a sliver, then show, hide and switch off its crop.
    run(&mut s, "view_set", json!({"view": section.0, "crop": [[0.0, 0.0], [0.5, 0.5]]}));
    for patch in [json!({"visible": true}), json!({"visible": false}), json!({"active": false})] {
        run(&mut s, "view_set", json!({"view": section.0, "crop_settings": patch}));
        assert_eq!(mark(&mut s), before, "the plan's section line stays");
    }
    assert!(before.0.distance(DVec2::new(2.0, -3.0)) < 1e-9 || before.1.distance(DVec2::new(2.0, -3.0)) < 1e-9);
}

#[test]
fn a_viewport_title_moves_and_stretches_and_its_crop_shows_on_request() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}));
    let sheet = sheet["id"].as_u64().unwrap();
    run(
        &mut s,
        "sheet_place_view",
        json!({"sheet": sheet, "view": plan.0, "center": [200.0, 150.0], "move_from_sheet": true}),
    );
    let viewport = |s: &mut Session| run(s, "view_get", json!({"view": sheet}))["params"]["viewports"][0].clone();
    let mut vp = viewport(&mut s);
    assert!(vp.get("title_offset").is_none() && vp.get("show_crop").is_none(), "defaults are not written: {vp}");
    vp["title_offset"] = json!([12.0, -8.0]);
    vp["title_line"] = json!(45.0);
    vp["show_crop"] = json!(true);
    run(&mut s, "view_set", json!({"view": sheet, "params": {"viewports": [vp]}}));
    let got = viewport(&mut s);
    assert_eq!(got["title_offset"], json!([12.0, -8.0]));
    assert_eq!(got["title_line"], 45.0);
    assert_eq!(got["show_crop"], true);
    assert_eq!(got["center"], json!([200.0, 150.0]), "the viewport stays put");
    // Out of limits.
    for (field, bad) in [("title_line", json!(1.0)), ("title_line", json!(1e6)), ("title_offset", json!([1e7, 0.0]))] {
        let mut wrong = got.clone();
        wrong[field] = bad;
        assert!(s.execute("view_set", json!({"view": sheet, "params": {"viewports": [wrong]}})).is_err(), "{field}");
    }
    run(&mut s, "undo", json!({}));
    assert!(viewport(&mut s).get("title_offset").is_none());
}

/// Issue #756: a viewport goes without its title (name, scale and line).
#[test]
fn a_viewport_title_is_hidden_and_shown_again() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    let name = s.project().view(plan).unwrap().name.clone();
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    run(
        &mut s,
        "sheet_place_view",
        json!({"sheet": sheet, "view": plan.0, "move_from_sheet": true, "show_title": false}),
    );
    // Its viewport's title, and whether the sheet writes the view's name.
    let titled = |s: &mut Session| {
        let sheet = s.sheet(ViewId(sheet)).unwrap();
        let written = sheet.drawing.prims.iter().any(|p| matches!(p, Prim::Text { text, .. } if *text == name));
        (sheet.viewports[0].title.is_some(), written)
    };
    assert_eq!(titled(&mut s), (false, false));
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project(), "saved");
    run(&mut s, "sheet_viewport_set", json!({"sheet": sheet, "view": plan.0, "show_title": true}));
    assert_eq!(titled(&mut s), (true, true));
    let vp = run(&mut s, "view_get", json!({"view": sheet}))["params"]["viewports"][0].clone();
    assert!(vp.get("show_title").is_none(), "the default is not written: {vp}");
}

/// Issue #768: the titles of viewports take their look from the project or
/// from their viewport, and their fields follow the view and the sheet.
#[test]
fn viewport_titles_have_a_style() {
    use cc_views::Anchor;
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "view_set", json!({"view": plan.0, "name": "Ground", "scale": 75}));
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    run(&mut s, "sheet_place_view", json!({"sheet": sheet, "view": plan.0, "move_from_sheet": true}));
    // The text, as its position from the title's line, its size and anchor.
    let text = |s: &mut Session, wanted: &str| {
        let sheet = s.sheet(ViewId(sheet)).unwrap();
        let line = sheet.viewports[0].title.unwrap();
        sheet.drawing.prims.iter().find_map(|p| match p {
            Prim::Text { text, pos, size, anchor, .. } if text == wanted => {
                Some((*pos - line.origin, *size, *anchor, line.line_end.x - line.origin.x))
            }
            _ => None,
        })
    };
    let near = |a: DVec2, b: DVec2| (a - b).length() < 1e-9;
    // As before by default.
    let (at, size, anchor, _) = text(&mut s, "Ground").unwrap();
    assert!(near(at, DVec2::new(0.0, 0.8)) && size == 3.0 && anchor == Anchor::LeftBottom);
    let (at, size, anchor, _) = text(&mut s, "1:75").unwrap();
    assert!(near(at, DVec2::new(0.0, -3.2)) && size == 2.2 && anchor == Anchor::LeftBottom);
    assert_eq!(run(&mut s, "viewport_title_get", json!({}))["name"], "{view_name}");

    // The project's style.
    let style = json!({"name_size": 5.0, "scale_size": 3.0, "label": "SCALE ({paper})", "align": "center",
        "line_weight": 0.3, "line_length": 80.0});
    run(&mut s, "viewport_title_set", json!({"style": style}));
    let (at, size, anchor, line) = text(&mut s, "Ground").unwrap();
    assert_eq!((size, anchor, line.round()), (5.0, Anchor::CenterBottom, 80.0));
    assert!(near(at, DVec2::new(40.0, 0.8)), "{at}");
    let paper = match &s.project().view(ViewId(sheet)).unwrap().kind {
        ViewKind::Sheet { size, .. } => size.label_in(s.project().measurement_system()),
        _ => panic!("not a sheet"),
    };
    let (at, size, anchor, _) = text(&mut s, &format!("SCALE ({paper})")).unwrap();
    assert!(near(at, DVec2::new(0.0, -4.0)) && size == 3.0 && anchor == Anchor::LeftBottom, "{at}");
    let (at, _, anchor, _) = text(&mut s, "1:75").unwrap();
    assert!(near(at, DVec2::new(80.0, -4.0)) && anchor == Anchor::RightBottom, "{at}");
    let pens = |s: &mut Session| {
        let sheet = s.sheet(ViewId(sheet)).unwrap();
        let t = sheet.viewports[0].title.unwrap();
        let on = |p: &&Prim| matches!(p, Prim::Line { a, b, .. } if *a == t.origin && *b == t.line_end);
        match sheet.drawing.prims.iter().find(on) {
            Some(Prim::Line { pen, .. }) => pen.and_then(|p| p.weight),
            _ => panic!("no line"),
        }
    };
    assert_eq!(pens(&mut s), Some(0.3));

    // The texts follow the view.
    run(&mut s, "view_set", json!({"view": plan.0, "name": "Lower", "scale": 50}));
    assert!(text(&mut s, "Lower").is_some() && text(&mut s, "1:50").is_some() && text(&mut s, "Ground").is_none());

    // One of its own, over the project's; saved; and the project's again.
    let set = |s: &mut Session, style: Value| {
        run(s, "sheet_viewport_set", json!({"sheet": sheet, "view": plan.0, "title_style": style}));
    };
    set(&mut s, json!({"name": "{sheet_number}/{view_name}", "align": "right"}));
    let number = match &s.project().view(ViewId(sheet)).unwrap().kind {
        ViewKind::Sheet { number, .. } => number.clone(),
        _ => panic!("not a sheet"),
    };
    let (_, size, anchor, _) = text(&mut s, &format!("{number}/Lower")).unwrap();
    assert_eq!((size, anchor), (5.0, Anchor::RightBottom));
    let saved = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&saved).unwrap(), s.project(), "saved");
    set(&mut s, Value::Null);
    assert_eq!(text(&mut s, "Lower").unwrap().2, Anchor::CenterBottom);

    // Bad values are refused; undo brings the first look back.
    for bad in [json!({"name_size": 0.0}), json!({"align": "up"}), json!({"font": 1}), json!({"line_length": 1.0})] {
        assert!(s.execute("viewport_title_set", json!({"style": bad})).is_err(), "{bad}");
        let args = json!({"sheet": sheet, "view": plan.0, "title_style": bad});
        assert!(s.execute("sheet_viewport_set", args).is_err(), "{bad}");
    }
    for _ in 0..4 {
        run(&mut s, "undo", json!({}));
    }
    assert!(s.project().viewport_title.is_default());
}

/// Issue #768: a detail component as the title, its fields filled in from
/// the view and the sheet, at its size on paper.
#[test]
fn a_detail_component_is_the_title_of_a_viewport() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "view_set", json!({"view": plan.0, "name": "Ground", "scale": 75}));
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    run(&mut s, "sheet_place_view", json!({"sheet": sheet, "view": plan.0, "move_from_sheet": true}));
    let section = run(&mut s, "view_create", json!({"kind": "section", "start": [0, 0], "end": [5, 0]}));
    run(&mut s, "sheet_place_view", json!({"sheet": sheet, "view": section["id"]}));
    // A bar 40 mm long, the detail's number and the name over it.
    let pieces = json!([
        {"kind": "stroke", "points": [{"u": 0, "v": 0}, {"u": 0.04, "v": 0}]},
        {"kind": "text", "x": 0, "y": 0.001, "text": "{detail_number} {view_name} {scale}", "size": 0.004},
    ]);
    run(&mut s, "detail_component_create", json!({"name": "Caption", "pieces": pieces}));
    let id = s.project().types.values().find(|t| t.name == "Caption").unwrap().id.0;
    run(&mut s, "viewport_title_set", json!({"style": {"component": id, "line_length": 60.0, "align": "right"}}));
    let drawn = |s: &mut Session, wanted: &str| {
        let sheet = s.sheet(ViewId(sheet)).unwrap();
        let end = sheet.viewports[0].title.unwrap().line_end;
        sheet.drawing.prims.iter().find_map(|p| match p {
            Prim::Text { text, pos, size, .. } if text == wanted => Some((*pos - end, *size)),
            _ => None,
        })
    };
    let (at, size) = drawn(&mut s, "1 Ground 1:75").expect("the component with its fields");
    assert!((at - DVec2::new(0.0, 1.0)).length() < 1e-6 && (size - 4.0).abs() < 1e-9, "{at} {size}");
    assert!(drawn(&mut s, "Ground").is_none(), "the texts give way to it");
    // The second view has its own number.
    let name = s.project().view(ViewId(section["id"].as_u64().unwrap())).unwrap().name.clone();
    let texts: Vec<String> = s
        .sheet(ViewId(sheet))
        .unwrap()
        .drawing
        .prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|t| t.starts_with(&format!("2 {name}"))), "{texts:?}");
    let saved = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&saved).unwrap(), s.project(), "saved");

    // Only detail components; and without the component, the texts are back.
    let wall = s.project().types.values().find(|t| t.category() == cc_core::Category::Wall).unwrap().id.0;
    let args = json!({"style": {"component": wall}});
    assert!(s.execute("viewport_title_set", args).is_err());
    let own = json!({"sheet": sheet, "view": plan.0, "title_style": {"name_size": 6.0}});
    run(&mut s, "sheet_viewport_set", own);
    run(&mut s, "type_duplicate", json!({"type": id, "name": "Other caption"}));
    run(&mut s, "type_delete", json!({"type": id}));
    assert!(s.project().viewport_title.component.is_none());
    assert_eq!(drawn(&mut s, "Ground").unwrap().1, 6.0);
}

#[test]
fn a_turned_crop_and_an_edited_shape_clip_the_plan() {
    let (mut s, plan) = cropped_plan();
    // Turned a quarter, the 5 x 4 m crop reaches 2 m either side of its center along x.
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"rotation": 90.0}}));
    assert!((rightmost(&mut s, plan) - 3.5).abs() < 1e-6, "{}", rightmost(&mut s, plan));
    // A triangle: the crop becomes its bounds.
    let triangle = json!([[0.0, -1.0], [6.0, -1.0], [0.0, 5.0]]);
    let out = run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"shape": triangle}}));
    assert_eq!(out["crop"], json!([[0.0, -1.0], [6.0, 5.0]]));
    // The wall meets the long side where x + y = 5.
    assert!((rightmost(&mut s, plan) - 5.0).abs() < 0.1, "{}", rightmost(&mut s, plan));
    // Moving the crop carries the shape; resizing it goes back to a rectangle.
    run(&mut s, "view_set", json!({"view": plan.0, "crop": [[1.0, -1.0], [7.0, 5.0]]}));
    let out = run(&mut s, "view_get", json!({"view": plan.0}));
    assert_eq!(out["crop_settings"]["shape"][1], json!([7.0, -1.0]));
    run(&mut s, "view_set", json!({"view": plan.0, "crop": [[1.0, -1.0], [3.0, 5.0]]}));
    let out = run(&mut s, "view_get", json!({"view": plan.0}));
    assert!(out["crop_settings"].get("shape").is_none_or(Value::is_null));
    // A shape that crosses itself is refused.
    let bow = json!([[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]]);
    assert!(s.execute("view_set", json!({"view": plan.0, "crop_settings": {"shape": bow}})).is_err());
}

#[test]
fn view_breaks_close_up_the_view_on_its_sheet() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [20.0, 0.0]}));
    run(&mut s, "view_set", json!({"view": plan.0, "scale": 100, "crop": [[-1.0, -2.0], [21.0, 2.0]]}));
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    run(&mut s, "sheet_place_view", json!({"sheet": sheet, "view": plan.0, "move_from_sheet": true}));
    let width = |s: &mut Session| s.sheet(ViewId(sheet)).unwrap().viewports[0].half.x * 2.0;
    let before = width(&mut s);
    let breaks = json!([{"axis": "vertical", "start": 5.0, "end": 15.0}]);
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"breaks": breaks}}));
    // 10 m left out at 1:100 is 100 mm on paper, less the 6 mm gap.
    assert!((before - width(&mut s) - 94.0).abs() < 1.0, "{before} -> {}", width(&mut s));
    assert!(rightmost(&mut s, plan) > 19.0, "the view itself is drawn whole");
    let bad = json!([{"axis": "vertical", "start": 5.0, "end": 4.0}]);
    assert!(s.execute("view_set", json!({"view": plan.0, "crop_settings": {"breaks": bad}})).is_err());
}

#[test]
fn far_clipping_measures_from_the_elevation_marker() {
    let mut s = Session::default();
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [10.0, 0.0]}));
    let far = run(&mut s, "wall_create", json!({"start": [0.0, 20.0], "end": [10.0, 20.0]}));
    let far = far["id"].as_u64().or_else(|| far["ids"][0].as_u64()).unwrap();
    let views = run(&mut s, "views_list", json!({"category": "elevation"}));
    let south = views
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"].as_str().is_some_and(|n| n.contains("South") || n.contains("Sul")))
        .unwrap_or(&views[0]);
    let south = ViewId(south["id"].as_u64().unwrap());
    let shows_far = |s: &mut Session| {
        let d = s.drawing(south).unwrap();
        d.prims.iter().any(|p| p.element().is_some_and(|e| e.0 == far))
    };
    let all = shows_far(&mut s);
    // The marker stands 1.2 m outside the model: 5 m from it leaves out the wall 20 m behind.
    run(&mut s, "view_set", json!({"view": south.0, "crop_settings": {"far_clip": 5.0}}));
    let clipped = shows_far(&mut s);
    // Moved 18 m in toward the model in the lowest plan, the marker reaches it again.
    let plan = first_plan(&mut s);
    run(&mut s, "mark_move", json!({"plan": plan.0, "view": south.0, "offset": [0.0, 18.0]}));
    let moved = shows_far(&mut s);
    run(&mut s, "mark_move", json!({"plan": plan.0, "view": south.0, "reset": true}));
    assert!(!shows_far(&mut s));
    run(&mut s, "view_set", json!({"view": south.0, "crop_settings": {"far_clip": null}}));
    assert!(all && !clipped && moved && shows_far(&mut s), "far wall: {all} {clipped} {moved}");
    assert!(s.execute("view_set", json!({"view": south.0, "crop_settings": {"far_clip": 0.0}})).is_err());
}

#[test]
fn detail_items_clip_at_the_crop_and_notes_stay_whole() {
    let (mut s, plan) = cropped_plan();
    // The crop runs to x = 4: a detail line to x = 8 is cut there, a note past it stays.
    let line = run(
        &mut s,
        "detail_line_create",
        json!({"view": plan.0, "curves": [{"kind": "line", "start": [0.0, 1.0], "end": [8.0, 1.0]}]}),
    );
    let line = line["created"][0].as_u64().unwrap();
    run(&mut s, "text_create", json!({"view": plan.0, "position": [6.0, 1.5], "text": "NOTE"}));
    let d = s.drawing(plan).unwrap();
    let reach = d
        .prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { a, b, element: Some(e), .. } if e.0 == line => Some(a.x.max(b.x)),
            _ => None,
        })
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((reach - 4.0).abs() < 1e-9, "{reach}");
    assert!(d.prims.iter().any(|p| matches!(p, Prim::Text { text, .. } if text == "NOTE")), "the note is kept");
    // Clip to Crop off: the line runs its whole length.
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"active": false}}));
    let d = s.drawing(plan).unwrap();
    assert!(d.prims.iter().any(|p| matches!(p, Prim::Line { b, element: Some(e), .. } if e.0 == line && b.x > 7.9)));
}

#[test]
fn a_turned_view_turns_on_its_sheet_and_keeps_its_breaks_on_the_crop() {
    let mut s = Session::default();
    let plan = first_plan(&mut s);
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [20.0, 0.0]}));
    // A square crop: turned, it still takes in the whole wall.
    let crop = json!([[-1.0, -11.0], [21.0, 11.0]]);
    run(&mut s, "view_set", json!({"view": plan.0, "scale": 100, "crop": crop}));
    let sheet = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    run(&mut s, "sheet_place_view", json!({"sheet": sheet, "view": plan.0, "move_from_sheet": true}));
    let size = |s: &mut Session| s.sheet(ViewId(sheet)).unwrap().viewports[0].half * 2.0;
    let flat = size(&mut s);
    assert!(flat.x > 200.0 && flat.y < 50.0, "{flat}");
    // A quarter turn: the wall runs up the sheet.
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"rotation": 90.0}}));
    let turned = size(&mut s);
    assert!((turned - DVec2::new(flat.y, flat.x)).abs().max_element() < 0.5, "{flat} -> {turned}");
    let printed = s.printed_drawing(plan).unwrap();
    let (lo, hi) = printed.bounds().unwrap();
    assert!(hi.y - lo.y > 19.0 && hi.x - lo.x < 4.0, "{lo} {hi}");
    // The view itself keeps the model where it is (picking and editing on screen).
    assert!(rightmost(&mut s, plan) > 19.0);
    // A break 6 m in from the crop's left side stays there as the view turns.
    let breaks = json!([{"axis": "vertical", "start": 5.0, "end": 15.0}]);
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"rotation": 0.0, "breaks": breaks}}));
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"rotation": 90.0}}));
    let out = run(&mut s, "view_get", json!({"view": plan.0}));
    let b = &out["crop_settings"]["breaks"][0];
    let rect = cc_core::CropBox::new(DVec2::new(-1.0, -11.0), DVec2::new(21.0, 11.0));
    let left = cc_core::CropSettings { rotation: 90.0, ..Default::default() }.frame_bounds(rect).min.x;
    assert!((b["start"].as_f64().unwrap() - (left + 6.0)).abs() < 1e-9, "{b} {left}");
}

#[test]
fn settings_written_out_whole_go_back_to_no_turn_and_no_breaks() {
    let (mut s, plan) = cropped_plan();
    let breaks = json!([{"axis": "vertical", "start": 1.0, "end": 2.0}]);
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": {"rotation": 30.0, "breaks": breaks}}));
    // As the app sends them: the whole settings, a rotation of 0 and no breaks.
    let plain = cc_engine::commands::views::crop_settings_arg(&cc_core::CropSettings::default());
    assert_eq!(plain["rotation"], json!(0.0));
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": plain}));
    let out = run(&mut s, "view_get", json!({"view": plan.0}));
    assert_eq!(out["crop_settings"]["rotation"], json!(0.0));
    assert_eq!(out["crop_settings"]["breaks"], json!([]));
    // What view_get gives, view_set takes back unchanged.
    let got = out["crop_settings"].clone();
    run(&mut s, "view_set", json!({"view": plan.0, "crop_settings": got.clone()}));
    assert_eq!(run(&mut s, "view_get", json!({"view": plan.0}))["crop_settings"], got);
}

#[test]
fn a_3d_view_crops_about_its_camera() {
    let mut s = Session::default();
    run(&mut s, "wall_create", json!({"start": [0.0, 0.0], "end": [10.0, 0.0]}));
    let three_d = ViewId(run(&mut s, "views_list", json!({"category": "three_d"}))[0]["id"].as_u64().unwrap());
    let whole = s.drawing(three_d).unwrap().bounds().unwrap();
    // A 2 m square about the camera's target, as the camera sees it.
    run(&mut s, "view_set", json!({"view": three_d.0, "crop": [[-1.0, -1.0], [1.0, 1.0]]}));
    let view = s.project().view(three_d).unwrap().clone();
    let rect = view.drawn_crop().unwrap();
    let ViewKind::ThreeD { camera, .. } = &view.kind else { panic!("3D view") };
    assert!(rect.center().distance(cc_core::callout::camera_screen_origin(camera)) < 1e-9);
    let (lo, hi) = s.drawing(three_d).unwrap().bounds().unwrap();
    assert!(lo.cmpge(rect.min - DVec2::splat(1e-6)).all() && hi.cmple(rect.max + DVec2::splat(1e-6)).all());
    assert!((hi - lo).length() < (whole.1 - whole.0).length(), "the crop leaves part of the model out");
    // It turns only with its camera.
    assert!(s.execute("view_set", json!({"view": three_d.0, "crop_settings": {"rotation": 10.0}})).is_err());
    let breaks = json!([{"axis": "vertical", "start": 0.0, "end": 0.5}]);
    assert!(s.execute("view_set", json!({"view": three_d.0, "crop_settings": {"breaks": breaks}})).is_err());
    // And holds no callouts.
    let callout = json!({"parent": three_d.0, "rect": [[-0.5, -0.5], [0.5, 0.5]]});
    assert!(s.execute("callout_create", callout).is_err());
}
