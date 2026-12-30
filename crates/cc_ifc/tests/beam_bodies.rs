//! Issue 801: beams whose body is several extrusions in line, or a box drawn
//! face by face, come in as native beams; other bodies stay components.

use cc_core::{Category, Element, ElementKind, Project};
use glam::DVec2;

/// An IFC4 file with one `IfcBeam` whose body is `items` (entities from #100
/// on, the representation's items named in `refs`).
fn import(items: &str, refs: &str, kind: &str) -> Project {
    let text = format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\n\
FILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCAXIS2PLACEMENT3D(#1,$,$);\n\
#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-5,#2,$);\n\
#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#5=IFCUNITASSIGNMENT((#4));\n\
#6=IFCPROJECT('0Proj00000000000000001',$,'P',$,$,$,$,(#3),#5);\n\
#7=IFCLOCALPLACEMENT($,#2);\n\
#8=IFCBUILDING('0Proj00000000000000002',$,'B',$,$,#7,$,$,.ELEMENT.,$,$,$);\n\
#9=IFCBUILDINGSTOREY('0Proj00000000000000003',$,'S',$,$,#7,$,$,.ELEMENT.,0.);\n\
#10=IFCRELAGGREGATES('0Proj00000000000000004',$,$,$,#6,(#8));\n\
#11=IFCRELAGGREGATES('0Proj00000000000000005',$,$,$,#8,(#9));\n\
#12=IFCRECTANGLEPROFILEDEF(.AREA.,$,#14,0.14,0.4);\n#13=IFCCARTESIANPOINT((0.,0.));\n\
#14=IFCAXIS2PLACEMENT2D(#13,$);\n#15=IFCDIRECTION((1.,0.,0.));\n#16=IFCDIRECTION((0.,1.,0.));\n\
#17=IFCDIRECTION((0.,0.,1.));\n\
#20=IFCSHAPEREPRESENTATION(#3,'Body','{kind}',({refs}));\n#21=IFCPRODUCTDEFINITIONSHAPE($,$,(#20));\n\
#22=IFCBEAM('0Beam00000000000000007',$,'V1',$,$,#7,#21,'V1',.BEAM.);\n\
#23=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Proj00000000000000006',$,$,$,(#22),#9);\n\
{items}ENDSEC;\nEND-ISO-10303-21;\n"
    );
    cc_ifc::import(&text, Project::from_template()).unwrap().0
}

/// A 14 x 40 cm section extruded `length` along x from `(x, y)`, as entities `id` to `id + 2`.
fn piece(id: u32, x: f64, y: f64, length: f64) -> String {
    format!(
        "#{id}=IFCCARTESIANPOINT(({x:?},{y:?},2.8));\n#{a}=IFCAXIS2PLACEMENT3D(#{id},#15,#16);\n\
#{b}=IFCEXTRUDEDAREASOLID(#12,#{a},#17,{length:?});\n",
        a = id + 1,
        b = id + 2
    )
}

/// A closed box from `lo` to `hi` as a faceted brep `#109`.
fn faceted(corners: [[f64; 3]; 8]) -> String {
    let mut out = String::new();
    for (i, [x, y, z]) in corners.iter().enumerate() {
        out += &format!("#{}=IFCCARTESIANPOINT(({x:?},{y:?},{z:?}));\n", 110 + i);
    }
    let faces = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];
    for (i, f) in faces.iter().enumerate() {
        let k = 120 + 3 * i;
        let [a, b, c, d] = f.map(|v| 110 + v);
        out += &format!(
            "#{k}=IFCPOLYLOOP((#{a},#{b},#{c},#{d}));\n#{}=IFCFACEOUTERBOUND(#{k},.T.);\n#{}=IFCFACE((#{}));\n",
            k + 1,
            k + 2,
            k + 1
        );
    }
    out + "#108=IFCCLOSEDSHELL((#122,#125,#128,#131,#134,#137));\n#109=IFCFACETEDBREP(#108);\n"
}

/// The beams of `p`, by where they start: their two ends in plan, x rising.
fn beams(p: &Project) -> Vec<(DVec2, DVec2)> {
    let mut out: Vec<(DVec2, DVec2)> = p
        .elements
        .values()
        .filter_map(|e| match &e.kind {
            ElementKind::Beam(b) if b.start.x <= b.end.x => Some((b.start, b.end)),
            ElementKind::Beam(b) => Some((b.end, b.start)),
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    out
}

fn components(p: &Project) -> usize {
    p.elements.values().filter(|e| matches!(e.kind, ElementKind::Component(_))).count()
}

fn near(got: &[(DVec2, DVec2)], want: &[[f64; 2]]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for ((a, b), [x0, x1]) in got.iter().zip(want) {
        assert!(a.distance(DVec2::new(*x0, 0.0)) < 1e-6 && b.distance(DVec2::new(*x1, 0.0)) < 1e-6, "{got:?}");
    }
}

#[test]
fn aligned_extrusions_come_in_as_a_beam_each() {
    let p = import(&(piece(103, 2.3, 0.0, 2.7) + &piece(100, 0.0, 0.0, 2.0)), "#105,#102", "SweptSolid");
    near(&beams(&p), &[[0.0, 2.0], [2.3, 5.0]]);
    assert_eq!(components(&p), 0);
    let all: Vec<&Element> = p.elements.values().filter(|e| e.category() == Category::Beam).collect();
    assert_eq!(all[0].type_id, all[1].type_id);
    assert!(all.iter().all(|e| e.mark == "V1"), "{all:?}");
    assert!(all[0].uid != all[1].uid, "each has an identity of its own");
    let g = cc_geom::ModelGeometry::build(&p);
    let volume: f64 = all.iter().map(|e| g.volume(e.id)).sum();
    assert!((volume - 0.14 * 0.4 * 4.7).abs() < 1e-9, "{volume}");

    // Side by side, or one inside the other: a component, as before.
    for (x, y) in [(2.3, 0.5), (1.0, 0.0)] {
        let p = import(&(piece(100, 0.0, 0.0, 2.0) + &piece(103, x, y, 2.7)), "#102,#105", "SweptSolid");
        assert_eq!((beams(&p).len(), components(&p)), (0, 1), "{x} {y}");
    }
}

#[test]
fn a_box_drawn_by_its_faces_is_a_beam() {
    let (y, z) = (0.07, (2.6, 3.0));
    let ring = |z: f64| [[0.0, -y, z], [5.0, -y, z], [5.0, y, z], [0.0, y, z]];
    let (low, high) = (ring(z.0), ring(z.1));
    let mut corners = [low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3]];
    let p = import(&faceted(corners), "#109", "Brep");
    near(&beams(&p), &[[0.0, 5.0]]);
    let g = cc_geom::ModelGeometry::build(&p);
    let beam = p.elements.values().find(|e| e.category() == Category::Beam).unwrap();
    assert!((g.volume(beam.id) - 5.0 * 0.14 * 0.4).abs() < 1e-9);
    assert_eq!(g.beams[&beam.id].z_bounds(), z);
    // With one corner pulled down it is no box.
    corners[6][2] = 2.9;
    let p = import(&faceted(corners), "#109", "Brep");
    assert_eq!((beams(&p).len(), components(&p)), (0, 1));
}
