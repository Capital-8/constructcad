//! Profiles that slope, extruded vertically: no native element drawn in plan
//! holds them, so they keep their elevations as meshes. The rounding of a
//! file's directions is no slope.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementKind, Project, RoofShape};
use cc_geom::{ModelGeometry, Ray};
use glam::DVec3;

const TRIANGLE: &str = "(0.,0.),(2.,0.),(0.,2.)";
const SQUARE: &str = "(0.,0.),(0.4,0.),(0.4,0.4),(0.,0.4)";
const STRIP: &str = "(0.,0.),(4.,0.),(4.,0.2),(0.,0.2)";

/// A file with one product of `class` (its attributes after the shape in
/// `rest`): the polygon `points` (or a profile definition), in a plane through the origin turned
/// `slope` radians about X, extruded `depth` straight up. `axis` is an
/// optional polyline in plan.
fn file(class: &str, rest: &str, points: &str, axis: Option<&str>, slope: f64, depth: f64) -> String {
    let mut extra = String::new();
    let mut polyline = |first: usize, points: &str, close: bool| {
        let mut ids = Vec::new();
        for (i, p) in points.trim_matches(['(', ')']).split("),(").enumerate() {
            extra += &format!("#{}=IFCCARTESIANPOINT(({p}));\n", first + 1 + i);
            ids.push(format!("#{}", first + 1 + i));
        }
        if close {
            ids.push(ids[0].clone());
        }
        extra += &format!("#{first}=IFCPOLYLINE(({}));\n", ids.join(","));
    };
    let profile = if points.starts_with("IFC") {
        points
    } else {
        polyline(100, points, true);
        "IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#100)"
    };
    let mut shapes = "#19".to_string();
    if let Some(axis) = axis {
        polyline(200, axis, false);
        extra += "#30=IFCSHAPEREPRESENTATION(#2,'Axis','Curve2D',(#200));\n";
        shapes = "#30,#19".to_string();
    }
    let (s, c) = slope.sin_cos();
    format!(
        "ISO-10303-21;
HEADER; FILE_SCHEMA(('IFC2X3')); ENDSEC;
DATA;
#1=IFCPROJECT('0YvctVUKr0kugbFTf53O9L',$,'Test',$,$,$,$,(#2),#3);
#2=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#7,$);
#3=IFCUNITASSIGNMENT((#4));
#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#6=IFCLOCALPLACEMENT($,#7);
#7=IFCAXIS2PLACEMENT3D(#8,$,$);
#8=IFCCARTESIANPOINT((0.,0.,0.));
#13={profile};
#14=IFCDIRECTION((0.,{:.16},{c:.16}));
#15=IFCDIRECTION((1.,0.,0.));
#16=IFCAXIS2PLACEMENT3D(#8,#14,#15);
#17=IFCDIRECTION((0.,{s:.16},{c:.16}));
#18=IFCEXTRUDEDAREASOLID(#13,#16,#17,{depth:.6});
#19=IFCSHAPEREPRESENTATION(#2,'Body','SweptSolid',(#18));
#20=IFCPRODUCTDEFINITIONSHAPE($,$,({shapes}));
#21={class}('2AvctVUKr0kugbFTf53O9L',$,'Slope',$,$,#6,#20,${rest});
{extra}ENDSEC; END-ISO-10303-21;",
        -s
    )
}

/// The project and the kind of the only product of the file.
fn imported(text: &str) -> (Project, ElementKind) {
    let (project, report) = cc_ifc::import(text, Project::from_template()).unwrap();
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    let mut kinds = project.elements.values().map(|e| e.kind.clone());
    let kind = kinds.next().unwrap();
    assert!(kinds.next().is_none(), "one product makes one element");
    (project, kind)
}

/// A sloping triangular profile extruded vertically, as used for terrain facets.
#[test]
fn sloping_profiles_keep_their_mesh_and_are_selectable() {
    let slope = std::f64::consts::FRAC_PI_4;
    let (project, kind) = imported(&file("IFCSLAB", ",.FLOOR.", TRIANGLE, None, slope, 0.3));
    assert!(matches!(kind, ElementKind::Component(_)));
    let geometry = ModelGeometry::build(&project);
    let ray = Ray { origin: DVec3::new(0.25, 0.25, 5.0), dir: -DVec3::Z };
    let (picked, distance) = geometry.pick(ray, &[]).unwrap();
    assert!(project.elements.contains_key(&picked));
    let expected_height = 0.25 + 0.3;
    assert!((5.0 - distance - expected_height).abs() < 1e-6);
}

/// Directions written with rounding noise still make a native floor.
#[test]
fn rounded_directions_are_no_slope() {
    for noise in [1e-7, -1e-6, 1e-5] {
        let (_, kind) = imported(&file("IFCSLAB", ",.FLOOR.", TRIANGLE, None, noise, 0.3));
        assert!(matches!(kind, ElementKind::Floor(_)), "{noise}: {kind:?}");
    }
    // The slope counts by the height it makes: 2 mm over this slab are one.
    let (_, kind) = imported(&file("IFCSLAB", ",.FLOOR.", TRIANGLE, None, 1e-3, 0.3));
    assert!(matches!(kind, ElementKind::Component(_)), "{kind:?}");
}

/// Every class drawn in plan is native when level and keeps its mesh when sloping.
#[test]
fn no_class_flattens_a_sloping_profile() {
    // A band about a circle of 5 m, and that circle's arc as the beam's axis.
    let arc = |r: f64| (0..=12).map(move |i| (r, f64::from(i) * 5f64.to_radians()));
    let text = |pts: Vec<(f64, f64)>| {
        let pts: Vec<String> = pts.iter().map(|(r, a)| format!("({:.9},{:.9})", r * a.cos(), r * a.sin())).collect();
        pts.join(",")
    };
    let band = text(arc(5.15).chain(arc(4.85).collect::<Vec<_>>().into_iter().rev()).collect());
    let axis = text(arc(5.0).collect());
    let straight = "(0.,0.1),(4.,0.1)";
    let cases: [(&str, &str, &str, Option<&str>, f64); 8] = [
        ("IFCFOOTING", ",.PAD_FOOTING.", SQUARE, None, 0.3),
        ("IFCFOOTING", ",.STRIP_FOOTING.", STRIP, None, 0.3),
        ("IFCPILE", ",.FRICTION.,$", "IFCCIRCLEPROFILEDEF(.AREA.,$,$,0.2)", None, 6.0),
        ("IFCCOLUMN", "", SQUARE, None, 3.0),
        ("IFCWALLSTANDARDCASE", "", STRIP, Some(straight), 3.0),
        ("IFCBEAM", "", &band, Some(&axis), 0.5),
        ("IFCBEAM", "", STRIP, Some(straight), 0.5),
        ("IFCCOVERING", ",.CEILING.", TRIANGLE, None, 0.02),
    ];
    for (class, rest, points, axis, depth) in cases {
        let (_, level) = imported(&file(class, rest, points, axis, 0.0, depth));
        assert!(!matches!(level, ElementKind::Component(_)), "{class}{rest} level");
        let (_, sloping) = imported(&file(class, rest, points, axis, 0.1, depth));
        assert!(matches!(sloping, ElementKind::Component(_)), "{class}{rest} sloping: {sloping:?}");
    }
}

/// A roof's sloping profile is a shed roof, however gentle its slope.
#[test]
fn gently_sloping_roofs_are_sheds() {
    let slope = 0.01_f64;
    let (_, kind) = imported(&file("IFCROOF", ",.SHED_ROOF.", TRIANGLE, None, slope, 0.2));
    let ElementKind::Roof(roof) = kind else { panic!("{kind:?}") };
    let RoofShape::Shed { slope: read, .. } = roof.shape else { panic!("{:?}", roof.shape) };
    assert!((read - slope.tan()).abs() < 1e-9);
}

/// A straight wall along Y, 4 m by 20 cm, its base and top sloping along it.
const WALL: &str = "(0.,0.),(0.2,0.),(0.2,4.),(0.,4.)";

/// A wall that slopes along its length is a native wall whose elevation
/// profile follows the slope, uphill or downhill, with or without an axis.
#[test]
fn walls_sloping_along_their_length_are_native() {
    for slope in [0.1_f64, -0.1] {
        let length = 4.0 * slope.cos();
        let axis = format!("(0.1,0.),(0.1,{length:.12})");
        for axis in [None, Some(axis.as_str())] {
            let (project, kind) = imported(&file("IFCWALLSTANDARDCASE", "", WALL, axis, slope, 3.0));
            let ElementKind::Wall(wall) = kind else { panic!("{slope} {axis:?}: {kind:?}") };
            let element = project.elements.values().next().unwrap();
            let base = project.wall_base_z(element, &wall);
            // The base stands at the lowest point; the profile is the file's plane.
            assert!((base - (4.0 * slope.sin()).min(0.0)).abs() < 1e-6, "{base}");
            let (dir, profile) = ((wall.end - wall.start).normalize(), wall.profile.as_ref().unwrap());
            for p in &profile.outline {
                let ground = (wall.start + dir * p.x).y * slope.tan();
                let above = base + p.y - ground;
                assert!(above.abs() < 1e-6 || (above - 3.0).abs() < 1e-6, "{p}: {above}");
            }
            let volume = ModelGeometry::build(&project).volume(element.id);
            assert!((volume - 0.2 * length * 3.0).abs() < 1e-6, "{volume}");
        }
    }
}

/// A window in a sloping wall stays native, hosted in it at its own height.
#[test]
fn windows_of_sloping_walls_are_hosted() {
    let opening = "#300=IFCRECTANGLEPROFILEDEF(.AREA.,$,#301,1.,1.);
#301=IFCAXIS2PLACEMENT2D(#302,$);
#302=IFCCARTESIANPOINT((0.1,2.));
#303=IFCAXIS2PLACEMENT3D(#304,$,$);
#304=IFCCARTESIANPOINT((0.,0.,1.5));
#305=IFCDIRECTION((0.,0.,1.));
#306=IFCEXTRUDEDAREASOLID(#300,#303,#305,1.);
#307=IFCSHAPEREPRESENTATION(#2,'Body','SweptSolid',(#306));
#308=IFCPRODUCTDEFINITIONSHAPE($,$,(#307));
#309=IFCOPENINGELEMENT('3AvctVUKr0kugbFTf53O9L',$,$,$,$,#6,#308,$);
#310=IFCWINDOW('1AvctVUKr0kugbFTf53O9L',$,'Window',$,$,#6,$,$,1.,1.);
#311=IFCRELVOIDSELEMENT('0BvctVUKr0kugbFTf53O9L',$,$,$,#21,#309);
#312=IFCRELFILLSELEMENT('0CvctVUKr0kugbFTf53O9L',$,$,$,#309,#310);
ENDSEC; END-ISO";
    let slope = 0.1_f64;
    let text = file("IFCWALLSTANDARDCASE", "", WALL, None, slope, 3.0).replace("ENDSEC; END-ISO", opening);
    let (project, _) = cc_ifc::import(&text, Project::from_template()).unwrap();
    let wall = project.elements.values().find(|e| e.as_wall().is_some_and(|w| w.profile.is_some())).unwrap();
    let window = project.elements.values().find_map(|e| match &e.kind {
        ElementKind::Window(h) => Some(h.clone()),
        _ => None,
    });
    let window = window.unwrap();
    assert_eq!(window.host, wall.id);
    assert!((window.sill_height - 1.5).abs() < 1e-6, "{}", window.sill_height);
    let volume = ModelGeometry::build(&project).volume(wall.id);
    assert!((volume - 0.2 * (4.0 * slope.cos() * 3.0 - 1.0)).abs() < 1e-6, "{volume}");
}
