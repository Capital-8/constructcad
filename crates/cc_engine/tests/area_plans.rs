//! Area plans: area schemes, area boundary lines and areas, apart from rooms.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{Category, ElementId, ElementKind};
use cc_engine::{ErrorCode, Session};
use cc_views::Prim;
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

fn area(s: &mut Session, element: u64) -> Option<f64> {
    run(s, "element_get", json!({"id": element}))["derived"]["area"].as_f64()
}

/// Four walls around 8 x 6 m between their center lines, 0.15 m thick
/// (8.15 x 6.15 outside).
fn walls(s: &mut Session) {
    let corners = [[0.0, 0.0], [8.0, 0.0], [8.0, 6.0], [0.0, 6.0]];
    for i in 0..4 {
        run(s, "wall_create", json!({"start": corners[i], "end": corners[(i + 1) % 4], "height": 3.0}));
    }
}

fn areas(s: &Session) -> Vec<(u64, cc_core::area::Area)> {
    s.project()
        .elements
        .values()
        .filter_map(|e| match &e.kind {
            ElementKind::Area(a) => Some((e.id.0, a.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn an_area_plan_starts_with_the_gross_area_outside_the_walls() {
    let mut s = Session::default();
    walls(&mut s);
    assert!(run(&mut s, "area_schemes_list", json!({})).as_array().unwrap().is_empty());
    let out = run(&mut s, "area_plan_create", json!({}));
    let view = out["id"].as_u64().unwrap();
    let schemes = run(&mut s, "area_schemes_list", json!({}));
    assert_eq!(schemes.as_array().unwrap().len(), 2, "the default schemes: {schemes}");
    assert_eq!(schemes[0]["id"], out["scheme"]);
    assert_eq!(schemes[0]["plans"], 1);
    assert_eq!(schemes[0]["boundaries"], 4);
    let v = s.project().view(cc_core::ViewId(view)).unwrap();
    assert_eq!(v.kind.area_scheme().map(|x| x.0), out["scheme"].as_u64());

    let found = areas(&s);
    assert_eq!(found.len(), 1);
    let gross = area(&mut s, found[0].0).unwrap();
    assert!((gross - 8.15 * 6.15).abs() < 1e-6, "{gross}");

    // The area plan fills the area and names it; the level's plain plan shows no area.
    let of = |s: &mut Session, view: cc_core::ViewId| {
        let d = s.drawing(view).unwrap();
        let fills = d
            .prims
            .iter()
            .filter(|p| {
                matches!(p, Prim::Fill { color, .. } if color[3] > 50) && p.element() == Some(ElementId(found[0].0))
            })
            .count();
        let texts = d
            .prims
            .iter()
            .filter(|p| matches!(p, Prim::Text { .. }) && p.element() == Some(ElementId(found[0].0)))
            .count();
        (fills, texts)
    };
    assert_eq!(of(&mut s, cc_core::ViewId(view)), (1, 2));
    let plain = s
        .project()
        .views
        .values()
        .find(|v| matches!(v.kind, cc_core::ViewKind::FloorPlan { area_scheme: None, .. }))
        .map(|v| v.id)
        .unwrap();
    assert_eq!(of(&mut s, plain), (0, 0));
    // One undo step takes the plan, the schemes, the lines and the area away.
    run(&mut s, "undo", json!({}));
    assert!(s.project().area_schemes.is_empty());
    assert!(areas(&s).is_empty());
    assert!(s.project().view(cc_core::ViewId(view)).is_none());
}

#[test]
fn the_legend_of_an_area_plan_is_moved_titled_and_hidden() {
    let mut s = Session::default();
    walls(&mut s);
    let plan = id(&run(&mut s, "area_plan_create", json!({})));
    let legend = |s: &mut Session| s.drawing(cc_core::ViewId(plan)).unwrap().area_legend;
    let texts = |s: &mut Session| {
        let d = s.drawing(cc_core::ViewId(plan)).unwrap();
        d.prims.iter().filter(|p| matches!(p, Prim::Text { .. })).count()
    };
    // Beside the areas to begin with (12 mm at 1:100 from their right side).
    let (_, hi) = legend(&mut s).unwrap();
    let (lo, _) = legend(&mut s).unwrap();
    assert!((lo.x - (8.075 + 1.2)).abs() < 1e-6 && (hi.y - 6.075).abs() < 1e-6, "{lo} {hi}");
    let shown = texts(&mut s);

    let out = run(&mut s, "area_legend_set", json!({"view": plan, "at": [-5, 2], "title": " Areas "}));
    assert_eq!(out, json!({"view": plan, "show": true, "at": [-5.0, 2.0], "placed": true, "title": "Areas"}));
    let (lo, hi) = legend(&mut s).unwrap();
    assert!((lo.x + 5.0).abs() < 1e-9 && (hi.y - 2.0).abs() < 1e-9, "{lo} {hi}");
    assert_eq!(texts(&mut s), shown + 1, "the title");
    let got = run(&mut s, "view_get", json!({"view": plan}));
    assert_eq!(got["area_legend"], json!({"show": true, "at": [-5.0, 2.0], "title": "Areas"}));

    // Hidden, it keeps its place and title, in files too.
    run(&mut s, "area_legend_set", json!({"view": plan, "show": false}));
    assert_eq!(legend(&mut s), None);
    assert_eq!(texts(&mut s), shown - 1);
    let back = cc_core::from_ron(&cc_core::to_ron(s.project()).unwrap()).unwrap();
    let kept = &back.view(cc_core::ViewId(plan)).unwrap().area_legend;
    assert_eq!((kept.show, kept.at, kept.title.as_str()), (false, Some(glam::DVec2::new(-5.0, 2.0)), "Areas"));
    run(&mut s, "undo", json!({}));
    assert!(legend(&mut s).is_some());

    // `null` puts it back beside the areas.
    let out = run(&mut s, "area_legend_set", json!({"view": plan, "at": null}));
    assert_eq!(out["placed"], false);
    assert!((out["at"][0].as_f64().unwrap() - 9.275).abs() < 1e-6, "{out}");

    let long = "x".repeat(201);
    for args in [json!({"view": plan, "at": [1e9, 0]}), json!({"view": plan, "title": long})] {
        assert_eq!(fails(&mut s, "area_legend_set", args), ErrorCode::InvalidArguments);
    }
    let plain = s.project().views.values().find(|v| v.kind.area_scheme().is_none()).unwrap().id.0;
    assert_eq!(fails(&mut s, "area_legend_set", json!({"view": plain, "show": false})), ErrorCode::InvalidArguments);
}

#[test]
fn lines_split_areas_of_their_scheme_only() {
    let mut s = Session::default();
    walls(&mut s);
    let scheme = run(&mut s, "area_scheme_create", json!({"name": "Usable", "description": "Inside the walls"}));
    let other = run(&mut s, "area_scheme_create", json!({"name": "Lots"}));
    assert_eq!(fails(&mut s, "area_scheme_create", json!({"name": " usable "})), ErrorCode::InvalidArguments);
    let usable = id(&scheme);
    let plan = run(&mut s, "area_plan_create", json!({"scheme": "Usable", "from_walls": false}));
    assert_eq!(plan["scheme"], usable);
    assert!(areas(&s).is_empty(), "no lines from walls");

    // A point the scheme's lines do not enclose is refused.
    let at = json!({"point": [2, 2], "scheme": usable});
    assert_eq!(fails(&mut s, "area_create", at.clone()), ErrorCode::Rejected);
    for (a, b) in [([0, 0], [8, 0]), ([8, 0], [8, 6]), ([8, 6], [0, 6]), ([0, 6], [0, 0]), ([5, 0], [5, 6])] {
        run(&mut s, "area_boundary_create", json!({"start": a, "end": b, "scheme": "usable"}));
    }
    let left = id(&run(&mut s, "area_create", at.clone()));
    let right = id(&run(&mut s, "area_create", json!({"point": [6, 2], "scheme": usable, "name": "Office"})));
    assert!((area(&mut s, left).unwrap() - 30.0).abs() < 1e-9);
    assert!((area(&mut s, right).unwrap() - 18.0).abs() < 1e-9);
    assert_eq!(fails(&mut s, "area_create", at), ErrorCode::Rejected, "already placed");
    let numbers: Vec<String> = areas(&s).into_iter().map(|(_, a)| a.number).collect();
    assert_eq!(numbers, ["1", "2"]);
    // The other scheme's lines bound nothing here.
    let elsewhere = json!({"point": [2, 2], "scheme": id(&other)});
    assert_eq!(fails(&mut s, "area_create", elsewhere), ErrorCode::Rejected);

    // Areas follow their lines: moving the split line changes both.
    let split = s
        .project()
        .elements
        .values()
        .find(|e| matches!(&e.kind, ElementKind::AreaBoundary(l) if l.start.x == 5.0 && l.end.x == 5.0))
        .map(|e| e.id.0)
        .unwrap();
    run(&mut s, "elements_move", json!({"ids": [split], "delta": [1, 0]}));
    assert!((area(&mut s, left).unwrap() - 36.0).abs() < 1e-9);

    // The plan's legend gives each name its total area, one row per name.
    run(&mut s, "element_set", json!({"id": left, "params": {"name": "Office"}}));
    let legend: Vec<String> = s
        .drawing(cc_core::ViewId(id(&plan)))
        .unwrap()
        .prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { text, element: None, .. } if text.starts_with("Office") => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(legend.len(), 1, "{legend:?}");
    assert!(legend[0].contains("48"), "{legend:?}");

    // Schedules of areas list them with their scheme.
    let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "area"})));
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    let rows = table["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{table}");
    assert!(rows[0]["cells"].as_array().unwrap().contains(&json!("Usable")), "{table}");

    // Deleting the scheme takes its lines, areas and plans away.
    let gone = run(&mut s, "area_scheme_delete", json!({"scheme": "Usable"}));
    assert_eq!(
        (gone["areas"].clone(), gone["boundaries"].clone(), gone["plans"].clone()),
        (json!(2), json!(5), json!(1))
    );
    assert!(s.project().elements.values().all(|e| e.category() != Category::Area));
    assert!(s.project().elements.values().all(|e| e.category() != Category::AreaBoundary));
    assert_eq!(run(&mut s, "area_schemes_list", json!({})).as_array().unwrap().len(), 1);
}

#[test]
fn files_with_areas_of_a_missing_scheme_are_repaired() {
    let mut s = Session::default();
    walls(&mut s);
    run(&mut s, "area_plan_create", json!({}));
    let mut p = s.project().clone();
    p.area_schemes.remove(0);
    let repairs = p.repair();
    assert!(repairs >= 6, "{repairs}");
    assert!(p.elements.values().all(|e| e.category() != Category::Area && e.category() != Category::AreaBoundary));
    assert!(p.views.values().all(|v| v.kind.area_scheme().is_none()));
    // Saved and read back, the schemes and areas stay.
    let text = cc_core::to_ron(s.project()).unwrap();
    let back = cc_core::from_ron(&text).unwrap();
    assert_eq!(back.area_schemes, s.project().area_schemes);
    assert_eq!(back.elements.values().filter(|e| e.category() == Category::Area).count(), 1);
}
