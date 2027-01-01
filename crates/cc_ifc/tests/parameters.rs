//! Project parameters in IFC: their values go out in the property sets the
//! parameters name, and come back into the parameters a project defines
//! (or that the default set adds).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::parameter::{DEFAULT_PSET, ParamType, ParamValue, ProjectParameter};
use cc_core::{Category, ParameterId, Project, Uid};

fn parameter(
    p: &mut Project,
    name: &str,
    kind: ParamType,
    category: Category,
    by_type: bool,
    pset: &str,
) -> ParameterId {
    let id = ParameterId(p.alloc_id());
    p.parameters.push(ProjectParameter {
        id,
        uid: Uid::generate(),
        name: name.into(),
        kind,
        categories: [category].into(),
        by_type,
        group: String::new(),
        pset: pset.into(),
        description: String::new(),
    });
    id
}

fn project() -> (Project, [ParameterId; 4]) {
    let mut p = cc_core::from_ron(include_str!("../../../examples/casa_simples.ccad")).unwrap();
    let zone = parameter(&mut p, "Zone", ParamType::Text, Category::Wall, false, "");
    let offset = parameter(&mut p, "Offset", ParamType::Length, Category::Wall, false, "");
    let fire = parameter(&mut p, "Fire rated", ParamType::YesNo, Category::Wall, true, "");
    let slope = parameter(&mut p, "Tilt", ParamType::Angle, Category::Wall, false, "Studio_Extra");
    let walls: Vec<_> = p.walls().map(|(e, _)| e.id).collect();
    for (i, id) in walls.iter().enumerate() {
        let e = p.elements.get_mut(id).unwrap();
        e.params.insert(zone, ParamValue::Text(format!("Z{i}")));
        e.params.insert(offset, ParamValue::Number(0.25 * i as f64));
        e.params.insert(slope, ParamValue::Number(30.0));
    }
    let ty = p.element(walls[0]).unwrap().type_id;
    p.types.get_mut(&ty).unwrap().info.params.insert(fire, ParamValue::Bool(true));
    (p, [zone, offset, fire, slope])
}

fn export(p: &Project) -> String {
    let options = cc_ifc::ExportOptions { time_stamp: Some("2026-01-01T00:00:00".into()), file_name: "t.ifc".into() };
    cc_ifc::export(p, &options)
}

#[test]
fn values_go_out_in_their_property_sets() {
    let (p, _) = project();
    let text = export(&p);
    assert!(text.contains(&format!("'{DEFAULT_PSET}'")), "the default set is written");
    assert!(text.contains("'Studio_Extra'"), "a named set is written");
    assert!(text.contains("IFCPROPERTYSINGLEVALUE('Zone',$,IFCLABEL('Z0'),$)"));
    assert!(text.contains("IFCPROPERTYSINGLEVALUE('Fire rated',$,IFCBOOLEAN(.T.),$)"));
    let angle = text.lines().find(|l| l.contains("IFCPLANEANGLEMEASURE")).unwrap_or_default();
    assert!(angle.contains("IFCPLANEANGLEMEASURE(0.5235987"), "angles in radians: {angle}");
}

#[test]
fn values_come_back_by_name() {
    let (p, [zone, offset, _, slope]) = project();
    let text = export(&p);

    // A project with no parameters gets those of the default set, but not the others.
    let (got, _) = cc_ifc::import(&text, Project::from_template()).unwrap();
    let names: Vec<&str> = got.parameters.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(!names.contains(&"Tilt"));
    let zone_in = got.parameter_named("Zone").unwrap();
    assert_eq!((zone_in.kind, zone_in.by_type), (ParamType::Text, false));
    assert_eq!(zone_in.categories, [Category::Wall].into());
    assert_eq!(got.parameter_named("Offset").unwrap().kind, ParamType::Length);
    assert!(got.parameter_named("Fire rated").unwrap().by_type);

    let by_uid = |q: &Project| q.walls().map(|(e, _)| (e.uid, e.clone())).collect::<std::collections::HashMap<_, _>>();
    let walls = by_uid(&got);
    let mut fire_types = 0;
    for (e, _) in p.walls() {
        let back = &walls[&e.uid];
        for (from, name) in [(zone, "Zone"), (offset, "Offset")] {
            let id = got.parameter_named(name).unwrap().id;
            match (e.params.get(&from).unwrap(), back.params.get(&id).unwrap()) {
                (ParamValue::Number(a), ParamValue::Number(b)) => assert!((a - b).abs() < 1e-9),
                (a, b) => assert_eq!(a, b),
            }
        }
        let fire_in = got.parameter_named("Fire rated").unwrap().id;
        if got.element_type(back.type_id).unwrap().info.params.get(&fire_in) == Some(&ParamValue::Bool(true)) {
            fire_types += 1;
        }
    }
    assert!(fire_types > 0);
    assert!(got.parameters.iter().all(|x| x.check().is_none()));

    // A project that defines the parameter of the named set reads it back too.
    let mut base = Project::from_template();
    let tilt = parameter(&mut base, "tilt", ParamType::Angle, Category::Wall, false, "studio_extra");
    let (got, _) = cc_ifc::import(&text, base).unwrap();
    let wall = got.walls().next().unwrap().0;
    match wall.params.get(&tilt) {
        Some(ParamValue::Number(v)) => assert!((v - 30.0).abs() < 1e-6, "{v}"),
        other => panic!("{other:?}"),
    }
    let _ = slope;
}

/// Issue 798: a parameter the import adds applies to every category its
/// values are found on, not only to the first one's.
#[test]
fn an_added_parameter_takes_every_category_it_is_found_on() {
    let mut p = cc_core::from_ron(include_str!("../../../examples/casa_simples.ccad")).unwrap();
    let sheet = parameter(&mut p, "Prancha", ParamType::Text, Category::Wall, false, "");
    p.parameters.last_mut().unwrap().categories = [Category::Wall, Category::Door, Category::Floor].into();
    let wanted = [Category::Wall, Category::Door, Category::Floor];
    for e in p.elements.values_mut().filter(|e| wanted.contains(&e.category())) {
        e.params.insert(sheet, ParamValue::Text(format!("{:?}", e.category())));
    }
    let (back, _) = cc_ifc::import(&export(&p), Project::from_template()).unwrap();
    let got = back.parameter_named("Prancha").unwrap();
    assert_eq!(got.categories, wanted.into());
    for category in wanted {
        let mut of = back.elements.values().filter(|e| e.category() == category).peekable();
        assert!(of.peek().is_some());
        assert!(of.all(|e| e.params.get(&got.id) == Some(&ParamValue::Text(format!("{category:?}")))), "{category:?}");
    }
}
