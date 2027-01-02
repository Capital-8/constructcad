//! Dimensions as native `DIMENSION`s in a view's DXF (issue #766).

use cc_core::cad::CadPrim;
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The view's DXF, and its entities as group code / value pairs.
fn export(s: &mut Session, view: u64, name: &str) -> (Vec<u8>, Vec<Vec<(i32, String)>>) {
    let path = std::env::temp_dir().join(format!("cc_dxf_dims_{}_{name}.dxf", std::process::id()));
    run(s, "view_export", json!({"view": view, "path": path}));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let text: String = bytes.iter().map(|&b| char::from(b)).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Vec<(i32, String)>> = Vec::new();
    for pair in lines.chunks(2) {
        let (code, value) = (pair[0].trim().parse().unwrap(), pair[1].to_string());
        if code == 0 {
            out.push(Vec::new());
        }
        out.last_mut().unwrap().push((code, value));
    }
    (bytes, out)
}

fn of<'a>(entities: &'a [Vec<(i32, String)>], kind: &str) -> Vec<&'a Vec<(i32, String)>> {
    entities.iter().filter(|e| e[0].1 == kind).collect()
}

fn real(e: &[(i32, String)], code: i32) -> f64 {
    e.iter().find(|p| p.0 == code).unwrap_or_else(|| panic!("{code} in {e:?}")).1.parse().unwrap()
}

fn text(e: &[(i32, String)], code: i32) -> &str {
    &e.iter().find(|p| p.0 == code).unwrap().1
}

fn plan(s: &Session) -> u64 {
    s.project().views.values().find(|v| matches!(v.kind, cc_core::ViewKind::FloorPlan { .. })).unwrap().id.0
}

fn dimension(s: &mut Session, view: u64, mut args: Value) {
    args["view"] = json!(view);
    run(s, "dimension_create", args);
}

#[test]
fn a_views_dimensions_are_native_and_measure_in_the_project_unit() {
    let mut s = Session::default();
    let view = plan(&s);
    dimension(&mut s, view, json!({"a": [20, 20], "b": [23, 24], "offset": 1, "kind": "aligned"}));
    dimension(
        &mut s,
        view,
        json!({"a": [20, 20], "b": [23, 24], "offset": -1, "kind": "linear", "direction": "horizontal"}),
    );
    dimension(&mut s, view, json!({"a": [25, 20], "b": [20, 25], "vertex": [20, 20], "offset": 2, "kind": "angular"}));
    dimension(&mut s, view, json!({"a": [30, 30], "b": [32, 30], "kind": "radial"}));
    dimension(&mut s, view, json!({"a": [30, 30], "b": [32, 30], "kind": "diameter"}));
    dimension(&mut s, view, json!({"a": [20, 20], "b": [23, 20], "kind": "ordinate"}));
    let (bytes, entities) = export(&mut s, view, "kinds");
    let dims = of(&entities, "DIMENSION");
    let kinds: Vec<f64> = dims.iter().map(|d| real(d, 70)).collect();
    assert_eq!(kinds, [1.0, 0.0, 5.0, 4.0, 3.0], "the running one stays drawn");
    // Each has its block and its style.
    for d in &dims {
        assert!(of(&entities, "BLOCK").iter().any(|b| text(b, 2) == text(d, 2) && real(b, 70) == 1.0));
        assert!(of(&entities, "DIMSTYLE").iter().any(|t| text(t, 2) == text(d, 3)));
    }
    let linear = dims[1];
    assert_eq!((real(linear, 13), real(linear, 14), real(linear, 24)), (20_000.0, 23_000.0, 24_000.0));
    assert_eq!((real(linear, 20), real(linear, 50)), (19_000.0, 0.0), "the line is a meter below");
    assert_eq!((real(dims[4], 10), real(dims[4], 15)), (28_000.0, 32_000.0));
    // Meters, from a drawing in millimeters.
    assert_eq!(real(of(&entities, "DIMSTYLE")[0], 144), 0.001);
    // Read back, every dimension is drawn.
    let import = cc_cad::read(&bytes, &cc_cad::Limits::default()).unwrap().drawing;
    let value = |v: &str| import.prims.iter().any(|p| matches!(p, CadPrim::Text { text, .. } if text.contains(v)));
    assert!(value("5") && value("3") && value("90"), "{:?}", import.prims);
}

#[test]
fn feet_and_inches_are_written_from_inches() {
    let mut s = Session::default();
    run(&mut s, "units_set", json!({"preset": "imperial"}));
    let view = plan(&s);
    dimension(&mut s, view, json!({"a": [20, 20], "b": [23.048, 20]}));
    let (_, entities) = export(&mut s, view, "feet");
    assert!((real(of(&entities, "DIMSTYLE")[0], 144) - 1.0 / 25.4).abs() < 1e-5);
}

#[test]
fn a_dimension_showing_only_its_value_stays_a_text() {
    let mut s = Session::default();
    let view = plan(&s);
    dimension(&mut s, view, json!({"a": [20, 20], "b": [23, 20]}));
    let id = s.project().elements.values().find(|e| e.category() == cc_core::Category::Dimension).unwrap().id.0;
    run(&mut s, "element_set", json!({"id": id, "params": {"text_only": true}}));
    let (_, entities) = export(&mut s, view, "text");
    assert!(of(&entities, "DIMENSION").is_empty() && of(&entities, "DIMSTYLE").is_empty());
}

/// A plan turned on paper turns its dimensions with it.
#[test]
fn a_turned_plan_turns_its_dimensions() {
    let mut s = Session::default();
    let view = plan(&s);
    dimension(&mut s, view, json!({"a": [20, 20], "b": [23, 20], "kind": "linear", "direction": "horizontal"}));
    let args = json!({"view": view, "crop": [[0, 0], [40, 40]], "crop_settings": {"rotation": 90.0}});
    run(&mut s, "view_set", args);
    let (_, entities) = export(&mut s, view, "turned");
    let dims = of(&entities, "DIMENSION");
    let d = dims[0];
    let (run, rise) = (real(d, 14) - real(d, 13), real(d, 24) - real(d, 23));
    assert!(run.abs() < 1e-3 && (rise.abs() - 3000.0).abs() < 1e-3, "{d:?}");
    assert!((real(d, 50).abs() - 90.0).abs() < 1e-6, "{d:?}");
}
