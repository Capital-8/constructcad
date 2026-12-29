//! Linked models: other projects and IFC files shown where a link places
//! them, in plans, sections and 3D, read again on reload, never picked.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};
use std::path::PathBuf;

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cc_links_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A project with one wall along X from the origin, saved at `path`.
fn save_linked(path: &PathBuf, walls: usize) {
    let mut s = Session::default();
    for i in 0..walls {
        let y = i as f64 * 3.0;
        run(&mut s, "wall_create", json!({"start": [0, y], "end": [4, y]}));
    }
    run(&mut s, "project_save", json!({"path": path}));
}

fn view_named(s: &mut Session, kind: &str) -> cc_core::ViewId {
    let views = run(s, "views_list", json!({}));
    let v = views.as_array().unwrap().iter().find(|v| v["category"] == kind).unwrap_or_else(|| panic!("no {kind}"));
    cc_core::ViewId(v["id"].as_u64().unwrap())
}

/// Lines of a view's drawing that belong to no element, inside `x` (meters
/// in a plan).
fn unowned_lines(s: &mut Session, view: cc_core::ViewId, x: (f64, f64)) -> usize {
    let d = s.drawing(view).unwrap();
    d.prims
        .iter()
        .filter(|p| match p {
            cc_views::Prim::Line { a, b, element: None, .. } => [a, b].iter().all(|q| q.x > x.0 && q.x < x.1),
            _ => false,
        })
        .count()
}

#[test]
fn linked_projects_show_where_they_are_placed() {
    let dir = temp_dir("ccad");
    let linked = dir.join("structure.ccad");
    save_linked(&linked, 1);
    let mut s = Session::default();
    run(&mut s, "project_save", json!({"path": dir.join("host.ccad")}));
    let plan = view_named(&mut s, "floor_plan");
    assert_eq!(unowned_lines(&mut s, plan, (9.5, 14.5)), 0);

    let l = run(&mut s, "link_add", json!({"path": linked, "offset": [10.0, 0.0, 0.0]}));
    assert_eq!((l["name"].as_str(), l["path"].as_str()), (Some("structure"), Some("structure.ccad")), "{l}");
    assert_eq!((l["loaded"].as_bool(), l["elements"].as_u64()), (Some(true), Some(1)), "{l}");
    // The linked wall is drawn 10 m east, belonging to no element of the host.
    let drawn = unowned_lines(&mut s, plan, (9.5, 14.5));
    assert!(drawn >= 2, "{drawn}");
    assert!(!s.geometry().linked_solids().is_empty());
    assert!(s.geometry().solids.iter().all(|x| x.element != cc_geom::link::LINKED_ELEMENT));

    // Turned a quarter about its origin, it runs north from (10, 0).
    run(&mut s, "link_set", json!({"link": "structure", "rotation": 90.0}));
    assert_eq!(unowned_lines(&mut s, plan, (11.0, 15.0)), 0);
    assert!(unowned_lines(&mut s, plan, (9.0, 11.0)) >= 2);
    // Hidden, it is not drawn; shown again, it is.
    run(&mut s, "link_set", json!({"link": "structure", "visible": false, "rotation": 0.0}));
    assert_eq!(unowned_lines(&mut s, plan, (9.5, 14.5)), 0);
    assert!(s.geometry().linked_solids().is_empty());
    run(&mut s, "link_set", json!({"link": "structure", "visible": true}));
    assert_eq!(unowned_lines(&mut s, plan, (9.5, 14.5)), drawn);

    // A section across it draws it too.
    let section = run(&mut s, "view_create", json!({"kind": "section", "start": [12, -3], "end": [12, 3], "depth": 5}));
    let section = cc_core::ViewId(section["id"].as_u64().unwrap());
    let cut = s.drawing(section).unwrap().prims.iter().filter(|p| p.element().is_none()).count();
    run(&mut s, "link_set", json!({"link": "structure", "visible": false}));
    let without = s.drawing(section).unwrap().prims.iter().filter(|p| p.element().is_none()).count();
    // The plan draws the section's mark there now, with no element either.
    let marks = unowned_lines(&mut s, plan, (9.5, 14.5));
    assert!(cut > without, "{cut} vs {without}");
    run(&mut s, "link_set", json!({"link": "structure", "visible": true}));

    // The file changes: a reload reads it again.
    save_linked(&linked, 2);
    let listed = run(&mut s, "link_reload", json!({}));
    assert_eq!(listed[0]["elements"].as_u64(), Some(2), "{listed}");

    // Names are unique; a project cannot link itself, nor a file that is not there.
    assert_eq!(fails(&mut s, "link_add", json!({"path": linked})), ErrorCode::Rejected);
    assert_eq!(
        fails(&mut s, "link_add", json!({"path": dir.join("host.ccad"), "name": "Me"})),
        ErrorCode::InvalidArguments
    );
    assert_ne!(fails(&mut s, "link_add", json!({"path": dir.join("none.ccad"), "name": "None"})), ErrorCode::Rejected);
    assert_eq!(
        fails(&mut s, "link_set", json!({"link": "structure", "offset": [f64::MAX, 0.0, 0.0]})),
        ErrorCode::InvalidArguments
    );

    // A missing file leaves the link, with why it is not shown.
    std::fs::remove_file(&linked).unwrap();
    let listed = run(&mut s, "link_reload", json!({}));
    assert_eq!(listed[0]["loaded"].as_bool(), Some(false));
    assert!(listed[0]["error"].is_string(), "{listed}");
    assert_eq!(unowned_lines(&mut s, plan, (9.5, 14.5)), marks);

    run(&mut s, "link_remove", json!({"link": "structure"}));
    assert_eq!(run(&mut s, "links_list", json!({})), json!([]));
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "links_list", json!({})).as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ifc_models_link_too() {
    let dir = temp_dir("ifc");
    let mut other = Session::default();
    run(&mut other, "wall_create", json!({"start": [0, 0], "end": [4, 0]}));
    let ifc = dir.join("model.ifc");
    run(&mut other, "ifc_export", json!({"path": ifc}));
    let mut s = Session::default();
    let l = run(&mut s, "link_add", json!({"path": ifc, "name": "Architecture", "halftone": true}));
    assert_eq!(l["loaded"].as_bool(), Some(true), "{l}");
    // Unsaved, the host keeps the path as given.
    assert_eq!(l["path"].as_str(), Some(ifc.to_string_lossy().as_ref()));
    let plan = view_named(&mut s, "floor_plan");
    let d = s.drawing(plan).unwrap();
    let faint = d
        .prims
        .iter()
        .filter(|p| matches!(p, cc_views::Prim::Line { element: None, style: cc_views::LineStyle::Faint, .. }))
        .count();
    assert!(faint >= 2, "{faint}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The beam of a linked model and the walls of the host in a section, as in
/// the report of #792: the beam stands behind the wall seen, not over it.
fn beam_behind_a_wall(tag: &str, linked: bool) -> (Session, cc_core::ViewId, PathBuf) {
    let dir = temp_dir(tag);
    let beam = json!({"start": [1, 4], "end": [5, 4]});
    let mut other = Session::default();
    run(&mut other, "beam_create", beam.clone());
    let file = dir.join("frame.ccad");
    run(&mut other, "project_save", json!({"path": file}));
    let mut s = Session::default();
    run(&mut s, "wall_create", json!({"start": [0, 2], "end": [6, 2]}));
    if linked {
        run(&mut s, "link_add", json!({"path": file}));
    } else {
        run(&mut s, "beam_create", beam);
    }
    let v = run(&mut s, "view_create", json!({"kind": "section", "start": [6.5, 1], "end": [-0.5, 1], "depth": 6}));
    (s, cc_core::ViewId(v["id"].as_u64().unwrap()), dir)
}

/// Whether the last opaque fill over the middle of the beam of
/// [`beam_behind_a_wall`] is the host wall's, and how many primitives the
/// drawing has.
fn covered_by_the_wall(s: &mut Session, view: cc_core::ViewId) -> (bool, usize) {
    let wall = s.project().elements.values().find(|e| e.as_wall().is_some()).unwrap().id;
    let (lo, hi) = {
        let geom = s.geometry();
        let own = geom.solids.iter().find(|x| x.category == cc_core::Category::Beam).cloned();
        own.or_else(|| geom.linked_solids().into_iter().next()).unwrap().bounds().unwrap()
    };
    let frame = cc_views::view_frame(s.project().view(view).unwrap()).unwrap();
    let at = frame.project((lo + hi) * 0.5);
    let d = s.drawing(view).unwrap();
    let top = d.prims.iter().rev().find_map(|p| match p {
        cc_views::Prim::Fill { pts, color, element, .. } if color[3] == 255 && cc_geom::polygon::contains(pts, at) => {
            Some(*element)
        }
        _ => None,
    });
    (top == Some(Some(wall)), d.prims.len())
}

#[test]
fn host_walls_hide_the_linked_model_behind_them() {
    let (mut own, view, a) = beam_behind_a_wall("own", false);
    let (mut linked, linked_view, b) = beam_behind_a_wall("behind", true);
    // As the same beam in the host is.
    let expected = covered_by_the_wall(&mut own, view);
    assert!(expected.0);
    assert_eq!(covered_by_the_wall(&mut linked, linked_view), expected);
    // Moved in front of the wall, the linked beam covers it.
    run(&mut linked, "link_set", json!({"link": "frame", "offset": [0, -2.6, 0]}));
    assert!(!covered_by_the_wall(&mut linked, linked_view).0);
    for dir in [a, b] {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What `view` draws of linked models (nothing else of these projects has no
/// element within the box).
fn linked_prims(s: &mut Session, view: cc_core::ViewId) -> usize {
    unowned_lines(s, view, (49.0, 57.0))
}

#[test]
fn views_choose_what_they_show_of_linked_models() {
    let dir = temp_dir("views");
    let mut other = Session::default();
    run(&mut other, "beam_create", json!({"start": [1, 4], "end": [5, 4]}));
    let file = dir.join("frame.ccad");
    run(&mut other, "project_save", json!({"path": file}));
    let mut s = Session::default();
    let id = run(&mut s, "link_add", json!({"path": file, "offset": [50, 0, 0]}))["id"].as_u64().unwrap();
    let level = s.project().levels[0].id.0;
    let mut plan = |name: &str| {
        let v = run(&mut s, "view_create", json!({"kind": "floor_plan", "name": name, "level": level}));
        cc_core::ViewId(v["id"].as_u64().unwrap())
    };
    let (one, two) = (plan("One"), plan("Two"));
    let all = linked_prims(&mut s, one);
    assert!(all > 0);
    // The view's categories apply to linked elements: the other view keeps them.
    let beams = |s: &mut Session, args: Value| {
        let mut set = json!({"view": "One", "category": "beam"});
        set.as_object_mut().unwrap().extend(args.as_object().unwrap().clone());
        run(s, "view_graphics_set", set);
    };
    beams(&mut s, json!({"visible": false}));
    assert_eq!((linked_prims(&mut s, one), linked_prims(&mut s, two)), (0, all));
    let red = json!({"projection_lines": {"color": [255, 0, 0]}, "cut_lines": {"color": [255, 0, 0]}});
    beams(&mut s, json!({"visible": true, "overrides": red}));
    let d = s.drawing(one).unwrap();
    let reds = d.prims.iter().filter(
        |p| matches!(p, cc_views::Prim::Line { element: None, pen: Some(pen), .. } if pen.color == Some([255, 0, 0])),
    );
    assert!(reds.count() > 0);
    // So do its filters.
    run(&mut s, "filter_create", json!({"name": "Beams", "categories": ["beam"]}));
    run(&mut s, "view_filter_add", json!({"view": "Two", "filter": "Beams", "visible": false}));
    assert_eq!((linked_prims(&mut s, one), linked_prims(&mut s, two)), (all, 0));
    run(&mut s, "view_filter_remove", json!({"view": "Two", "filter": "Beams"}));
    // A link hidden in one view shows in the others, in 3D too.
    let g = run(&mut s, "view_link_set", json!({"view": "One", "link": "frame", "visible": false}));
    assert_eq!(g["hidden_links"], json!([id]));
    assert_eq!((linked_prims(&mut s, one), linked_prims(&mut s, two)), (0, all));
    s.geometry();
    let element = s.geom().linked_solids()[0].element;
    let styled = |s: &Session, view| {
        let v = s.project().view(view).unwrap();
        cc_views::graphics::Resolver::new(s.project(), s.geom(), v, None).style(element).is_some()
    };
    assert!(!styled(&s, one) && styled(&s, two));
    // A template takes it to its views, and refuses changes of their own.
    run(&mut s, "template_create", json!({"name": "No frame", "view": "One"}));
    run(&mut s, "view_template_assign", json!({"views": ["Two"], "template": "No frame"}));
    assert_eq!(linked_prims(&mut s, two), 0);
    let own = json!({"view": "Two", "link": "frame", "visible": true});
    assert_eq!(fails(&mut s, "view_link_set", own), ErrorCode::Rejected);
    run(&mut s, "view_link_set", json!({"template": "No frame", "link": "frame", "visible": true}));
    assert_eq!(linked_prims(&mut s, two), all);
    // Removing the link forgets it everywhere; the file keeps no reference to it.
    run(&mut s, "view_link_set", json!({"template": "No frame", "link": "frame", "visible": false}));
    run(&mut s, "link_remove", json!({"link": "frame"}));
    let p = s.project();
    assert!(p.views.values().all(|v| v.graphics.hidden_links.is_empty()));
    assert!(p.templates.values().all(|t| t.graphics.hidden_links.is_empty()));
    let _ = std::fs::remove_dir_all(&dir);
}
