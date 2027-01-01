#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;

use std::collections::BTreeMap;

use cc_skp::{
    DefinitionOptions, FaceOptions, InstanceOptions, InstancedMeshResource, InstancedNode, InstancedScene,
    ParseOptions, SkpFile, create, world_positions,
};

const INCHES_PER_METRE: f64 = 1.0 / 0.0254;
const BOX_W_IN: f64 = 10.0; // 254 mm
const BOX_D_IN: f64 = 20.0; // 508 mm
const BOX_H_IN: f64 = 10.0; // 254 mm
const FAR_M: f64 = 3_000_000.0; // 3,000 km

const IDENTITY_MAT: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];

fn add_box_faces<F>(mut add_face: F, x0: f64, y0: f64, z0: f64, dx: f64, dy: f64, dz: f64)
where
    F: FnMut(&[[f64; 3]]),
{
    let (x1, y1, z1) = (x0 + dx, y0 + dy, z0 + dz);
    add_face(&[[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]]);
    add_face(&[[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]);
    add_face(&[[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]);
    add_face(&[[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]]);
    add_face(&[[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]]);
    add_face(&[[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]);
}

fn make_box_skp(offset_x_m: f64) -> Vec<u8> {
    let mut b = create();
    let off_in = offset_x_m * INCHES_PER_METRE;
    let mut def = b.add_component_definition("Box", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            def.add_face(pts, &FaceOptions::default()).unwrap();
        },
        0.0,
        0.0,
        0.0,
        BOX_W_IN,
        BOX_D_IN,
        BOX_H_IN,
    );
    let def_h = def.close().unwrap();
    let opts = InstanceOptions { name: Some("Box1".into()), translation: [off_in, 0.0, 0.0], ..Default::default() };
    b.add_instance(def_h, &opts).unwrap();
    b.to_bytes().unwrap()
}

fn mul4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut s = 0.0;
            for k in 0..4 {
                s += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = s;
        }
    }
    out
}

fn transform_pt(m: &[f64; 16], x: f64, y: f64, z: f64) -> [f64; 3] {
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

fn instanced_world_bounds_by_name(scene: &InstancedScene) -> BTreeMap<String, ([f64; 3], [f64; 3])> {
    let res_by_id: BTreeMap<&str, &InstancedMeshResource> =
        scene.mesh_resources.iter().map(|r| (r.id.as_str(), r)).collect();
    let mut out = BTreeMap::new();

    fn walk(
        node: &InstancedNode,
        parent: &[f64; 16],
        res_by_id: &BTreeMap<&str, &InstancedMeshResource>,
        out: &mut BTreeMap<String, ([f64; 3], [f64; 3])>,
    ) {
        let world = mul4(parent, &node.matrix);
        if let Some(rid) = &node.mesh_resource_id
            && let Some(res) = res_by_id.get(rid.as_str())
        {
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for p in &res.primitives {
                for chunk in p.positions.as_chunks::<3>().0 {
                    let pt = transform_pt(&world, f64::from(chunk[0]), f64::from(chunk[1]), f64::from(chunk[2]));
                    for k in 0..3 {
                        lo[k] = lo[k].min(pt[k]);
                        hi[k] = hi[k].max(pt[k]);
                    }
                }
            }
            out.insert(node.name.clone(), (lo, hi));
        }
        for ch in &node.children {
            walk(ch, &world, res_by_id, out);
        }
    }

    walk(&scene.scene_hierarchy, &IDENTITY_MAT, &res_by_id, &mut out);
    out
}

fn assert_near(actual: f64, expected: f64, tol: f64) {
    assert!((actual - expected).abs() <= tol, "expected {expected} ± {tol}, got {actual}");
}

#[test]
fn instanced_far_definition_preserves_millimetres_and_bounds() {
    let mut b = create();
    let off_in = FAR_M * INCHES_PER_METRE;
    let mut def = b.add_component_definition("FarBox", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            def.add_face(pts, &FaceOptions::default()).unwrap();
        },
        off_in,
        0.0,
        0.0,
        BOX_W_IN,
        BOX_D_IN,
        BOX_H_IN,
    );
    let def_h = def.close().unwrap();
    b.add_instance(def_h, &InstanceOptions { name: Some("FarBox1".into()), ..Default::default() }).unwrap();

    let inst = SkpFile::from_buffer(b.to_bytes().unwrap()).build_instanced_scene(&ParseOptions::default()).unwrap();
    assert_eq!(inst.mesh_resources.len(), 1);
    assert_eq!(inst.mesh_resources[0].origin, [FAR_M, 0.0, 0.0]);
    assert_eq!(inst.scene_hierarchy.children[0].mesh_origin, [FAR_M, 0.0, 0.0]);
    let bounds = inst.bounds.unwrap();
    assert_near(bounds.min[0], FAR_M, 1e-4);
    assert_near(bounds.size[0], 0.254, 1e-4);
    assert_near(bounds.size[1], 0.254, 1e-4);
    assert_near(bounds.size[2], 0.508, 1e-4);
}

#[test]
fn two_level_nested_far_definitions_stay_in_place() {
    let mut b = create();
    let box_in = 1.0 * INCHES_PER_METRE;

    let mut inner = b.add_component_definition("InnerFar", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            inner.add_face(pts, &FaceOptions::default()).unwrap();
        },
        200.0 * INCHES_PER_METRE,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    let inner_h = inner.close().unwrap();

    let mut outer = b.add_component_definition("OuterFar", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            outer.add_face(pts, &FaceOptions::default()).unwrap();
        },
        1000.0 * INCHES_PER_METRE,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    outer
        .add_instance(
            inner_h,
            &InstanceOptions {
                name: Some("InnerFarInst".into()),
                translation: [5.0 * INCHES_PER_METRE, 0.0, 0.0],
                ..Default::default()
            },
        )
        .unwrap();
    let outer_h = outer.close().unwrap();

    b.add_instance(
        outer_h,
        &InstanceOptions {
            name: Some("OuterFarInst".into()),
            translation: [10.0 * INCHES_PER_METRE, 0.0, 0.0],
            ..Default::default()
        },
    )
    .unwrap();

    let inst = SkpFile::from_buffer(b.to_bytes().unwrap()).build_instanced_scene(&ParseOptions::default()).unwrap();
    let by_name = instanced_world_bounds_by_name(&inst);
    assert_near(by_name["OuterFarInst"].0[0], 1010.0, 1e-4);
    assert_near(by_name["InnerFarInst"].0[0], 215.0, 1e-4);
    assert_near(by_name["InnerFarInst"].1[0], 216.0, 1e-4);
}

#[test]
fn rotated_and_scaled_far_definition_matches_baked_bounds() {
    let mut b = create();
    let box_in = 1.0 * INCHES_PER_METRE;

    let mut inner = b.add_component_definition("Inner", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            inner.add_face(pts, &FaceOptions::default()).unwrap();
        },
        0.0,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    let inner_h = inner.close().unwrap();

    let mut outer = b.add_component_definition("Outer", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            outer.add_face(pts, &FaceOptions::default()).unwrap();
        },
        1000.0 * INCHES_PER_METRE,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    outer
        .add_instance(
            inner_h,
            &InstanceOptions {
                name: Some("InnerInst".into()),
                translation: [5.0 * INCHES_PER_METRE, 0.0, 0.0],
                ..Default::default()
            },
        )
        .unwrap();
    let outer_h = outer.close().unwrap();

    b.add_instance(
        outer_h,
        &InstanceOptions {
            name: Some("OuterInst".into()),
            translation: [10.0 * INCHES_PER_METRE, 0.0, 0.0],
            matrix3x3: Some([0.0, -2.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 2.0]),
            ..Default::default()
        },
    )
    .unwrap();

    let bytes = b.to_bytes().unwrap();
    let baked = SkpFile::from_buffer(bytes.clone()).build_scene(&ParseOptions::default()).unwrap();
    let inst = SkpFile::from_buffer(bytes).build_instanced_scene(&ParseOptions::default()).unwrap();

    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in baked.surface_primitives() {
        let wp = world_positions(p);
        for chunk in wp.as_chunks::<3>().0 {
            for k in 0..3 {
                lo[k] = lo[k].min(chunk[k]);
                hi[k] = hi[k].max(chunk[k]);
            }
        }
    }
    let bounds = inst.bounds.unwrap();
    for k in 0..3 {
        assert_near(bounds.min[k], lo[k], 1e-3);
        assert_near(bounds.max[k], hi[k], 1e-3);
    }
}

type Points = Vec<[f64; 3]>;

fn assert_same_runs(mut got: Vec<Points>, mut want: Vec<Points>) {
    let by_first = |a: &Points, b: &Points| {
        if (a[0][0] - b[0][0]).abs() > 1e-4 { a[0][0].total_cmp(&b[0][0]) } else { a[0][1].total_cmp(&b[0][1]) }
    };
    got.sort_by(by_first);
    want.sort_by(by_first);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(&want) {
        assert_eq!(g.len(), w.len());
        for (p, q) in g.iter().zip(w) {
            for k in 0..3 {
                assert_near(p[k], q[k], 2e-6);
            }
        }
    }
}

#[test]
fn loose_edges_of_far_definitions_are_where_the_baked_scene_puts_them() {
    // The same face, polyline and arc 1 km from the origin of a turned component
    // and 2 km out in the model itself, plus a component with loose edges only.
    let file = SkpFile::open(common::fixture("far_loose_edges_2017.skp")).unwrap();
    let options = ParseOptions::default();
    let baked = file.build_scene(&options).unwrap();
    let scene = file.build_instanced_scene(&options).unwrap();

    fn walk(
        scene: &InstancedScene,
        node: &InstancedNode,
        parent: &[f64; 16],
        runs: &mut Vec<Points>,
        arcs: &mut Vec<Points>,
    ) {
        let world = mul4(parent, &node.matrix);
        let place =
            |points: &[[f64; 3]]| -> Points { points.iter().map(|p| transform_pt(&world, p[0], p[1], p[2])).collect() };
        if let Some(id) = &node.curve_resource_id {
            let resource = scene.curve_resources.iter().find(|r| &r.id == id).unwrap();
            assert_eq!(resource.origin, node.mesh_origin);
            for curve in &resource.curves {
                runs.push(place(&curve.points_m));
                if let Some(arc) = &curve.arc {
                    arcs.push(place(&arc.points));
                }
            }
        }
        for child in &node.children {
            walk(scene, child, &world, runs, arcs);
        }
    }
    let (mut runs, mut arcs) = (Vec::new(), Vec::new());
    walk(&scene, &scene.scene_hierarchy, &IDENTITY_MAT, &mut runs, &mut arcs);

    assert_eq!((runs.len(), arcs.len()), (5, 2));
    assert_same_runs(runs, baked.curve_sets.iter().map(|c| c.points_m.clone()).collect());
    assert_same_runs(arcs, baked.curve_sets.iter().filter_map(|c| c.arc.as_ref().map(|a| a.points.clone())).collect());

    let origin_x = |name: &str| scene.curve_resources.iter().find(|r| r.definition_name == name).unwrap().origin[0];
    assert_eq!(origin_x("Lines only"), 0.0);
    assert_near(origin_x("Far part"), 1000.0, 1.0);
    assert_near(origin_x("ROOT_MODEL"), 2000.0, 1.0);
}

#[test]
fn near_origin_keeps_zero_origin() {
    let scene = SkpFile::from_buffer(make_box_skp(0.0)).build_scene(&ParseOptions::default()).unwrap();
    assert!(!scene.surface_primitives().is_empty());
    for prim in &scene.glb_primitives {
        assert_eq!(prim.origin, [0.0, 0.0, 0.0]);
        assert_eq!(scene.mesh_index[&prim.geom_name].origin, [0.0, 0.0, 0.0]);
    }
}

#[test]
fn far_baked_box_preserves_millimetre_dimensions() {
    let scene = SkpFile::from_buffer(make_box_skp(FAR_M)).build_scene(&ParseOptions::default()).unwrap();
    let prims = scene.surface_primitives();
    assert!(!prims.is_empty());

    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for prim in prims {
        assert_eq!(prim.origin, [FAR_M, 0.0, 0.0]);
        assert_eq!(scene.mesh_index[&prim.geom_name].origin, prim.origin);
        let wp = world_positions(prim);
        for chunk in wp.as_chunks::<3>().0 {
            for k in 0..3 {
                lo[k] = lo[k].min(chunk[k]);
                hi[k] = hi[k].max(chunk[k]);
            }
        }
    }
    assert_near(lo[0], FAR_M, 1e-5);
    assert_near(hi[0] - lo[0], 0.254, 1e-5);
    assert_near(hi[1] - lo[1], 0.254, 1e-5);
    assert_near(hi[2] - lo[2], 0.508, 1e-5);
}

#[test]
fn issue_903_nested_inner_stays_in_place_under_far_outer() {
    let mut b = create();
    let box_in = 1.0 * INCHES_PER_METRE;

    let mut inner = b.add_component_definition("Inner", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            inner.add_face(pts, &FaceOptions::default()).unwrap();
        },
        0.0,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    let inner_h = inner.close().unwrap();

    let mut outer = b.add_component_definition("Outer", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            outer.add_face(pts, &FaceOptions::default()).unwrap();
        },
        1000.0 * INCHES_PER_METRE,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    outer
        .add_instance(
            inner_h,
            &InstanceOptions {
                name: Some("InnerInst".into()),
                translation: [5.0 * INCHES_PER_METRE, 0.0, 0.0],
                ..Default::default()
            },
        )
        .unwrap();
    let outer_h = outer.close().unwrap();

    b.add_instance(outer_h, &InstanceOptions { name: Some("OuterInst".into()), ..Default::default() }).unwrap();

    let inst = SkpFile::from_buffer(b.to_bytes().unwrap()).build_instanced_scene(&ParseOptions::default()).unwrap();
    let by_name = instanced_world_bounds_by_name(&inst);
    assert_near(by_name["OuterInst"].0[0], 1000.0, 1e-4);
    assert_near(by_name["OuterInst"].1[0], 1001.0, 1e-4);
    assert_near(by_name["InnerInst"].0[0], 5.0, 1e-4);
    assert_near(by_name["InnerInst"].1[0], 6.0, 1e-4);
    let bounds = inst.bounds.unwrap();
    assert_near(bounds.min[0], 5.0, 1e-4);
    assert_near(bounds.max[0], 1001.0, 1e-4);
}

#[test]
fn root_far_loose_geometry_does_not_shift_child_instances() {
    let mut b = create();
    let box_in = 1.0 * INCHES_PER_METRE;

    let mut child = b.add_component_definition("NearChild", &DefinitionOptions::default()).unwrap();
    add_box_faces(
        |pts| {
            child.add_face(pts, &FaceOptions::default()).unwrap();
        },
        0.0,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    let child_h = child.close().unwrap();

    add_box_faces(
        |pts| {
            b.add_face(pts, &FaceOptions::default()).unwrap();
        },
        1000.0 * INCHES_PER_METRE,
        0.0,
        0.0,
        box_in,
        box_in,
        box_in,
    );
    b.add_instance(
        child_h,
        &InstanceOptions {
            name: Some("NearChildInst".into()),
            translation: [5.0 * INCHES_PER_METRE, 0.0, 0.0],
            ..Default::default()
        },
    )
    .unwrap();

    let inst = SkpFile::from_buffer(b.to_bytes().unwrap()).build_instanced_scene(&ParseOptions::default()).unwrap();
    assert_eq!(inst.scene_hierarchy.mesh_origin, [1000.0, 0.0, 0.0]);
    let by_name = instanced_world_bounds_by_name(&inst);
    assert_near(by_name["ROOT"].0[0], 1000.0, 1e-4);
    assert_near(by_name["NearChildInst"].0[0], 5.0, 1e-4);
    assert_near(by_name["NearChildInst"].1[0], 6.0, 1e-4);
}
