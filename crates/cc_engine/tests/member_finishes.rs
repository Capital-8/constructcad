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
