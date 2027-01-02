//! Finishes on the sides of columns and beams (issue #808).

use cc_core::{ElementId, ElementKind, ViewId};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// A finish of a 15 mm and a 5 mm layer, and its id.
fn plaster(s: &mut Session, name: &str) -> u64 {
    let materials = run(s, "materials_list", json!({}));
    let material = materials[0]["name"].as_str().unwrap().to_string();
    let args = json!({"name": name, "surface": "wall", "unit": "square_metre", "build_up": {"layers": [
        {"name": "Render", "role": "plaster", "thickness": 0.015, "material": material},
        {"name": "Skim", "role": "finish", "thickness": 0.005, "material": material},
        {"name": "Paint", "role": "paint"},
    ]}});
    run(s, "finish_create", args)["id"].as_u64().unwrap()
}

fn near(v: &Value, want: f64) -> bool {
    (v.as_f64().unwrap() - want).abs() < 1e-6
}

/// A column far from everything else, its section's width and depth, its
/// height and its volume.
fn column(s: &mut Session) -> (u64, f64, f64, f64, f64) {
    let id = run(s, "column_create", json!({"position": [60.0, 60.0], "rotation": 20.0}))["id"].as_u64().unwrap();
    let p = s.project();
    let e = p.element(ElementId(id)).unwrap();
    let (lo, hi) = p.type_section(&p.element_type(e.type_id).unwrap().data).unwrap().outline.bbox();
    let ElementKind::Column(c) = &e.kind else { panic!("column") };
    let (base, top) = p.column_span(e, c);
    let volume = s.geometry().volume(ElementId(id));
    (id, hi.x - lo.x, hi.y - lo.y, top - base, volume)
}

#[test]
fn a_column_is_finished_around_its_body() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let (id, w, d, h, volume) = column(&mut s);
    let out = run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish}));
    let f = &out["elements"][0]["side_finishes"];
    assert_eq!(f["layers"].as_array().unwrap().len(), 2, "the paint has no thickness: {f}");
    assert!(near(&f["area"], 2.0 * (w + d) * h), "{f}");
    let ring = |t: f64| (w + 2.0 * t) * (d + 2.0 * t) - w * d;
    assert!(near(&f["layers"][0]["volume"], ring(0.015) * h) && near(&f["volume"], ring(0.02) * h), "{f}");
    // The structural body keeps its volume.
    assert!((s.geometry().volume(ElementId(id)) - volume).abs() < 1e-9);
    assert_eq!(
        run(&mut s, "element_get", json!({"id": id}))["derived"]["side_finishes"]["sides"]["x_max"]["id"],
        finish
    );

    // Another finish on one side; its own area, none of it lost.
    let other = plaster(&mut s, "Tile");
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": other, "sides": ["x_max"]}));
    let got = run(&mut s, "element_get", json!({"id": id}))["derived"]["side_finishes"].clone();
    assert_eq!(got["layers"].as_array().unwrap().len(), 4);
    assert!(near(&got["area"], 2.0 * (w + d) * h) && near(&got["volume"], ring(0.02) * h), "{got}");

    // Saved, in schedules, and refused to be deleted while in use.
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    let view = run(&mut s, "view_create", json!({"kind": "schedule", "category": "column"}))["id"].as_u64().unwrap();
    let fields = json!(["SideFinishes", "SideFinishArea", "SideFinishVolume"]);
    run(&mut s, "schedule_set", json!({"view": view, "fields": fields}));
    let table = run(&mut s, "schedule_table", json!({"view": view})).to_string();
    assert!(table.contains("Plaster") && table.contains("Tile"), "{table}");
    assert!(s.execute("finish_delete", json!({"finish": other})).is_err());
    let bare = run(&mut s, "finish_create", json!({"name": "Bare", "surface": "wall", "unit": "square_metre"}))["id"]
        .as_u64()
        .unwrap();
    let args = json!({"finish": other, "replace_with": bare});
    assert!(s.execute("finish_delete", args).is_err(), "it has no layers to lay around the column");
    run(&mut s, "finish_delete", json!({"finish": other, "replace_with": finish}));
    let e = s.project().element(ElementId(id)).unwrap();
    assert!(e.side_finishes.len() == 4 && e.side_finishes.values().all(|f| f.0 == finish));

    // Copied and pasted with its finishes; taken off.
    let set = run(&mut s, "elements_export", json!({"ids": [id]}));
    let pasted = run(&mut s, "elements_paste", json!({"elements": set["elements"], "delta": [5.0, 0.0]}));
    let new = pasted["created"][0].as_u64().unwrap_or_else(|| panic!("{pasted}"));
    assert_eq!(s.project().element(ElementId(new)).unwrap().side_finishes.len(), 4);
    run(&mut s, "member_finish_set", json!({"elements": [id]}));
    assert!(s.project().element(ElementId(id)).unwrap().side_finishes.is_empty());
    assert!(!s.geometry().member_finishes.contains_key(&ElementId(id)));
}

#[test]
fn a_plan_shows_the_layers_around_the_column() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let (id, ..) = column(&mut s);
    let level = s.project().element(ElementId(id)).unwrap().level;
    let plan = s.project().views.values().find(|v| v.level() == Some(level)).unwrap().id;
    let count = |s: &mut Session, plan: ViewId| {
        let drawing = s.drawing(plan).unwrap();
        let of = |e: &Option<ElementId>| *e == Some(ElementId(id));
        let fills = drawing.prims.iter().filter(|p| matches!(p, Prim::Fill { element, .. } if of(element))).count();
        let thin = |p: &&Prim| matches!(p, Prim::Line { element, style: LineStyle::Thin, .. } if of(element));
        (fills, drawing.prims.iter().filter(thin).count())
    };
    let (fills, thin) = count(&mut s, plan);
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish}));
    assert_eq!(count(&mut s, plan), (fills + 2, thin + 16), "two rings");
}

#[test]
fn a_beam_loses_what_the_slab_over_it_takes() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let beam = run(&mut s, "beam_create", json!({"start": [60.0, 60.0], "end": [64.0, 60.0]}));
    let id = ElementId(beam["id"].as_u64().unwrap());
    let g = s.geometry().beams[&id].clone();
    let (lo, hi) = g.section.bbox();
    let (w, h, length) = (hi.x - lo.x, hi.y - lo.y, g.cut_length());
    let set = |s: &mut Session| {
        run(s, "member_finish_set", json!({"elements": [id.0], "finish": finish}))["elements"][0]["side_finishes"]
            .clone()
    };
    let f = set(&mut s);
    assert!(f["sides"].get("top").is_none() && near(&f["area"], (w + 2.0 * h) * length), "{f}");
    // A slab 10 cm deep into the beam's sides.
    let level = s.project().element(id).unwrap().level;
    let boundary = json!([[59.0, 58.0], [65.0, 58.0], [65.0, 62.0], [59.0, 62.0]]);
    let offset = g.z_range.1 - s.project().level_elevation(level);
    let args = json!({"boundary": boundary, "level": level.0, "offset": offset});
    let floor = ElementId(run(&mut s, "floor_create", args)["id"].as_u64().unwrap());
    let (low, high) = s.geometry().solids_of(floor).filter_map(|b| b.bounds()).next().unwrap();
    assert!((high.z - g.z_range.1).abs() < 1e-9 && low.z > g.z_range.0, "level with the beam's top");
    let after = run(&mut s, "element_get", json!({"id": id.0}))["derived"]["side_finishes"].clone();
    let taken = 2.0 * (high.z - low.z) * 0.02 * length;
    let lost = f["volume"].as_f64().unwrap() - after["volume"].as_f64().unwrap();
    assert!((lost - taken).abs() < 1e-6, "lost {lost}, the slab takes {taken}");
}

#[test]
fn bad_requests_are_refused() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let bare = run(&mut s, "finish_create", json!({"name": "Bare", "surface": "wall", "unit": "square_metre"}))["id"]
        .as_u64()
        .unwrap();
    let (id, ..) = column(&mut s);
    let wall = s.project().elements.values().find(|e| matches!(e.kind, ElementKind::Wall(_))).map(|e| e.id.0);
    for bad in [
        json!({"elements": [id], "finish": bare}),
        json!({"elements": [id], "finish": 999999}),
        json!({"elements": [id], "finish": finish, "sides": ["left"]}),
        json!({"elements": [], "finish": finish}),
        json!({"elements": [wall.unwrap_or(999999)], "finish": finish}),
    ] {
        assert!(s.execute("member_finish_set", bad.clone()).is_err(), "{bad}");
    }
}

/// The ends of dimension `id`.
fn value(s: &Session, id: u64) -> f64 {
    let ElementKind::Dimension(d) = &s.project().element(ElementId(id)).unwrap().kind else { panic!("dimension") };
    d.value()
}

/// Change the thickness of the first layer of `finish`.
fn thicken(s: &mut Session, finish: u64, first: f64) -> Result<Value, cc_engine::EngineError> {
    let layers = json!([{"name": "Render", "role": "plaster", "thickness": first},
        {"name": "Skim", "role": "finish", "thickness": 0.005}]);
    s.execute("finish_set", json!({"finish": finish, "build_up": {"layers": layers}}))
}

/// A dimension over the finish and one over the body follow each its faces
/// as the finish, and the section, change.
#[test]
fn dimensions_follow_the_finished_and_the_structural_faces() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let id = run(&mut s, "column_create", json!({"position": [60.0, 60.0]}))["id"].as_u64().unwrap();
    let width = |s: &Session, ty: cc_core::ElementTypeId| {
        let p = s.project();
        let (lo, hi) = p.type_section(&p.element_type(ty).unwrap().data).unwrap().outline.bbox();
        hi.x - lo.x
    };
    let w = width(&s, s.project().element(ElementId(id)).unwrap().type_id);
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish}));
    let level = s.project().element(ElementId(id)).unwrap().level;
    let plan = s.project().views.values().find(|v| v.level() == Some(level)).unwrap().id.0;
    let over = |s: &mut Session, half: f64| {
        let args = json!({"view": plan, "a": [60.0 - half, 60.0], "b": [60.0 + half, 60.0], "offset": 1.0});
        run(s, "dimension_create", args)["id"].as_u64().unwrap()
    };
    let (body, finished) = (over(&mut s, w / 2.0), over(&mut s, w / 2.0 + 0.02));
    let check = |s: &Session, b: f64, f: f64| {
        assert!((value(s, body) - b).abs() < 1e-9, "body {}", value(s, body));
        assert!((value(s, finished) - f).abs() < 1e-9, "finished {}", value(s, finished));
    };
    check(&s, w, w + 0.04);
    thicken(&mut s, finish, 0.025).unwrap();
    check(&s, w, w + 0.06);
    // Another section: both follow.
    let types = run(&mut s, "types_list", json!({"category": "column"}));
    let ids = types.as_array().unwrap().iter().map(|t| cc_core::ElementTypeId(t["id"].as_u64().unwrap()));
    let other = ids.into_iter().find(|t| (width(&s, *t) - w).abs() > 0.01).unwrap();
    let w2 = width(&s, other);
    run(&mut s, "element_set", json!({"id": id, "type": other.0}));
    check(&s, w2, w2 + 0.06);
    // Without the finish its face is the body's, and it comes back with it.
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": null}));
    check(&s, w2, w2);
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish}));
    check(&s, w2, w2 + 0.06);
    // Saved and read back, the ends are still on their faces.
    let text = cc_core::to_ron(s.project()).unwrap();
    let mut s = Session::new(cc_core::Document::new(cc_core::from_ron(&text).unwrap()));
    thicken(&mut s, finish, 0.015).unwrap();
    check(&s, w2, w2 + 0.04);
}

/// In a section across a beam, the dimension of its finished depth follows
/// the finish under it.
#[test]
fn a_section_dimension_follows_the_finish_under_a_beam() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let args = json!({"start": [60.0, 60.0], "end": [66.0, 60.0]});
    let id = run(&mut s, "beam_create", args)["id"].as_u64().unwrap();
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish}));
    let (bottom, top) = {
        let e = s.project().element(ElementId(id)).unwrap();
        let ElementKind::Beam(b) = &e.kind else { panic!("beam") };
        s.project().beam_z(e, b)
    };
    let args = json!({"kind": "section", "start": [63.0, 58.0], "end": [63.0, 62.0]});
    let view = run(&mut s, "view_create", args)["id"].as_u64().unwrap();
    let x = {
        let v = s.project().view(ViewId(view)).unwrap();
        v.projection().unwrap().project(glam::DVec2::new(63.0, 60.0), 0.0).x
    };
    let args = json!({"view": view, "a": [x, bottom - 0.02], "b": [x, top], "offset": 1.0});
    let dim = run(&mut s, "dimension_create", args)["id"].as_u64().unwrap();
    thicken(&mut s, finish, 0.035).unwrap();
    assert!((value(&s, dim) - (top - bottom + 0.04)).abs() < 1e-9, "{}", value(&s, dim));
}

/// A mirrored column takes its finished face along.
#[test]
fn a_mirror_keeps_dimensions_on_their_faces() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let id = run(&mut s, "column_create", json!({"position": [60.0, 60.0]}))["id"].as_u64().unwrap();
    run(&mut s, "member_finish_set", json!({"elements": [id], "finish": finish, "sides": ["y_max"]}));
    let (lo, hi) = {
        let p = s.project();
        let ty = p.element(ElementId(id)).unwrap().type_id;
        p.type_section(&p.element_type(ty).unwrap().data).unwrap().outline.bbox()
    };
    let level = s.project().element(ElementId(id)).unwrap().level;
    let plan = s.project().views.values().find(|v| v.level() == Some(level)).unwrap().id.0;
    let args = json!({"view": plan, "a": [60.0, 60.0 + lo.y], "b": [60.0, 60.0 + hi.y + 0.02], "offset": 1.0});
    let dim = run(&mut s, "dimension_create", args)["id"].as_u64().unwrap();
    run(&mut s, "elements_mirror", json!({"ids": [id, dim], "axis": [[0.0, 50.0], [1.0, 50.0]], "copy": false}));
    thicken(&mut s, finish, 0.025).unwrap();
    assert!((value(&s, dim) - (hi.y - lo.y + 0.03)).abs() < 1e-9, "{}", value(&s, dim));
}

/// A locked dimension on a finished face refuses a finish that breaks it.
#[test]
fn a_locked_finished_size_refuses_a_thicker_finish() {
    let mut s = Session::default();
    let finish = plaster(&mut s, "Plaster");
    let ids =
        [60.0, 62.0].map(|x| run(&mut s, "column_create", json!({"position": [x, 60.0]}))["id"].as_u64().unwrap());
    run(&mut s, "member_finish_set", json!({"elements": ids, "finish": finish}));
    let p = s.project();
    let e = p.element(ElementId(ids[0])).unwrap();
    let (lo, hi) = p.type_section(&p.element_type(e.type_id).unwrap().data).unwrap().outline.bbox();
    let plan = p.views.values().find(|v| v.level() == Some(e.level)).unwrap().id.0;
    let args = json!({"view": plan, "a": [60.0 + hi.x + 0.02, 60.0], "b": [62.0 + lo.x - 0.02, 60.0], "offset": 1.0});
    let dim = run(&mut s, "dimension_create", args)["id"].as_u64().unwrap();
    run(&mut s, "dimension_lock", json!({"ids": [dim], "locked": true}));
    let before = value(&s, dim);
    thicken(&mut s, finish, 0.03).unwrap_err();
    assert!((value(&s, dim) - before).abs() < 1e-9);
    run(&mut s, "dimension_lock", json!({"ids": [dim], "locked": false}));
    thicken(&mut s, finish, 0.03).unwrap();
    assert!((value(&s, dim) - (before - 0.03)).abs() < 1e-9);
}
