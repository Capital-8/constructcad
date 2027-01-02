//! Translated parameter names and labels of components (issue #749): the
//! canonical name is what files and elements keep, and the translated one
//! is accepted wherever a name is read.

use cc_core::{ElementId, ElementKind, TypeData};
use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).expect_err("should fail").code
}

const SCRIPT: &str = "
param.length { 'Altura', default = 0.5 }
param.boolean { 'Porta', default = true }
param.choice { 'Seta', { { 'esquerda', 'Esquerda' }, { 'direita', 'Direita' } }, instance = true }
function geometry(p)
  local n = 0
  for _ in pairs(p) do n = n + 1 end
  local w = p.Arrow == 'direita' and 2 or 1
  if p.Door ~= true then error('not a boolean') end
  return { box { width = w, depth = 1, height = p.Height } }
end";

/// A box `Largura` wide and a scripted box, with English names.
fn component(s: &mut Session) -> u64 {
    let def = json!({
        "params": [{"name": "Largura", "value": 1.2, "kind": "Length", "instance": true}],
        "items": [{"name": "Box", "material": "", "shape": {"Box": {
            "x": "0", "y": "0", "z": "0", "width": "Largura", "depth": "0.5", "height": "0.5"}}}],
    });
    let ty = run(s, "component_create", json!({"name": "Caixa", "def": def}))["id"].as_u64().unwrap();
    run(s, "component_script_set", json!({"type": ty, "source": SCRIPT}));
    for (param, name) in [("Largura", "Width"), ("Altura", "Height"), ("Porta", "Door")] {
        run(s, "component_translation_set", json!({"type": ty, "language": "en", "param": param, "name": name}));
    }
    let arrow = json!({"type": ty, "language": "en", "param": "Seta", "name": "Arrow", "label": "Arrow side",
        "choices": {"esquerda": "Left", "direita": "Right"}});
    run(s, "component_translation_set", arrow);
    ty
}

fn def(s: &Session, ty: u64) -> cc_core::ComponentDef {
    match &s.project().element_type(cc_core::ElementTypeId(ty)).unwrap().data {
        TypeData::Component { def, .. } => def.clone(),
        other => panic!("{other:?}"),
    }
}

fn volume(s: &mut Session, id: u64) -> f64 {
    run(s, "element_get", json!({"id": id}))["derived"]["volume"].as_f64().unwrap()
}

#[test]
fn translated_names_stand_for_the_canonical_ones() {
    let mut s = Session::default();
    let ty = component(&mut s);
    let placed = run(&mut s, "component_place", json!({"type": ty, "position": [0, 0]}))["id"].as_u64().unwrap();
    // The script reads its parameters by the translated names, booleans and choices too.
    let v = volume(&mut s, placed);
    assert!((v - (1.2 * 0.25 + 0.5)).abs() < 1e-6, "{v}");
    // Values are set by either name and kept under the canonical one.
    run(&mut s, "component_params_set", json!({"elements": [placed], "name": "Arrow", "value": "direita"}));
    run(&mut s, "component_params_set", json!({"type": ty, "name": "Height", "value": 1.0}));
    run(&mut s, "element_set", json!({"id": placed, "params": {"overrides": {"Width": 2.0}}}));
    let ElementKind::Component(c) = &s.project().element(ElementId(placed)).unwrap().kind else { panic!() };
    assert_eq!(c.overrides.keys().collect::<Vec<_>>(), ["Largura"]);
    assert_eq!(c.text_overrides.keys().collect::<Vec<_>>(), ["Seta"]);
    assert!((volume(&mut s, placed) - (2.0 * 0.25 + 2.0)).abs() < 1e-6);
    // An expression written with a translated name is stored with the canonical one.
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "Width / 2", "name": "Right"}));
    assert_eq!(def(&s, ty).ref_planes[0].at, "Largura / 2");
    // And one a file holds reads the same value.
    let mut by_hand = def(&s, ty);
    by_hand.ref_planes[0].at = "Width / 2".into();
    assert_eq!(by_hand.scope(&Default::default(), &[]).get("Right"), Some(0.6));
}

#[test]
fn the_texts_of_a_language_are_shown_in_it() {
    let mut s = Session::default();
    let ty = component(&mut s);
    let d = def(&s, ty);
    let shown = |lang: &str, name: &str| d.localized(d.param(name).unwrap(), lang).into_owned();
    assert_eq!(shown("en", "Largura").display(), "Width");
    assert_eq!(shown("en", "Seta").display(), "Arrow side");
    assert_eq!(shown("en", "Seta").choices[1].label, "Right");
    assert_eq!(shown("de", "Largura").display(), "Largura");
    assert_eq!(shown("de", "Seta").choices[1].label, "Direita");
    // They survive a save.
    let text = cc_core::to_ron(s.project()).unwrap();
    let back = cc_core::from_ron(&text).unwrap();
    let TypeData::Component { def: again, .. } = &back.element_type(cc_core::ElementTypeId(ty)).unwrap().data else {
        panic!()
    };
    assert_eq!(again.i18n, d.i18n);
    // A renamed parameter keeps its translation; a deleted one loses it.
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "rename": "Largo"}));
    assert_eq!(def(&s, ty).aliases().get("Width").map(String::as_str), Some("Largo"));
    let mut d = def(&s, ty);
    d.params.retain(|p| p.name != "Largo");
    assert_eq!(d.prune_translations(), 1);
    // An empty text removes a name.
    run(&mut s, "component_translation_set", json!({"type": ty, "language": "en", "param": "Largo", "name": ""}));
    assert!(!def(&s, ty).aliases().contains_key("Width"));
}

#[test]
fn names_that_clash_are_refused() {
    let mut s = Session::default();
    let ty = component(&mut s);
    let set = |param: &str, name: &str| json!({"type": ty, "language": "en", "param": param, "name": name});
    for name in ["Altura", "Height", "CenterX", "WallThickness", "two words"] {
        let code = fails(&mut s, "component_translation_set", set("Largura", name));
        assert_eq!(code, ErrorCode::InvalidArguments, "{name}");
    }
    assert_eq!(fails(&mut s, "component_translation_set", set("Nada", "Nothing")), ErrorCode::NotFound);
    let bad = json!({"type": ty, "language": "en", "param": "Seta", "choices": {"cima": "Up"}});
    assert_eq!(fails(&mut s, "component_translation_set", bad), ErrorCode::InvalidArguments);
    let bad = json!({"type": ty, "language": "xx", "param": "Seta", "name": "Arrow"});
    assert_eq!(fails(&mut s, "component_translation_set", bad), ErrorCode::InvalidArguments);
    // A new parameter cannot take a translated name.
    assert!(s.execute("component_param_add", json!({"type": ty, "name": "Width"})).is_err());
    // The same word for another parameter in another language stands for neither.
    let de = json!({"type": ty, "language": "de", "param": "Altura", "name": "Width"});
    run(&mut s, "component_translation_set", de);
    assert!(!def(&s, ty).aliases().contains_key("Width"));
    assert_eq!(def(&s, ty).aliases().get("Height").map(String::as_str), Some("Altura"));
}
