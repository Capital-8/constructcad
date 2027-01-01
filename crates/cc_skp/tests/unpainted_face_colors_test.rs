#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;

use std::collections::{BTreeMap, BTreeSet};

use cc_skp::create::{DefinitionOptions, FaceOptions, InstanceOptions, LayerOptions, create};
use cc_skp::{Color3, GltfMaterial, LocalPrimitive, ParseOptions, ParseStage, SkpFile};

const FRONT: Color3 = [11, 122, 233];
const BACK: Color3 = [201, 102, 3];

fn rgb_of(materials: &[GltfMaterial], index: usize) -> Color3 {
    let f = materials[index].pbr_metallic_roughness.base_color_factor;
    [(f[0] * 255.0).round() as u8, (f[1] * 255.0).round() as u8, (f[2] * 255.0).round() as u8]
}

type Pt = [i64; 3];
type Tri = [Pt; 3];

fn quantize(x: f32, y: f32, z: f32) -> Pt {
    [(f64::from(x) * 1e5).round() as i64, (f64::from(y) * 1e5).round() as i64, (f64::from(z) * 1e5).round() as i64]
}

fn corners(positions: &[f32], indices: &[u32]) -> Vec<Tri> {
    let mut pts = Vec::with_capacity(positions.len() / 3);
    for p in positions.as_chunks::<3>().0 {
        pts.push(quantize(p[0], p[1], p[2]));
    }
    let mut out = Vec::with_capacity(indices.len() / 3);
    for t in indices.as_chunks::<3>().0 {
        out.push([pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]]);
    }
    out
}

fn same_winding(a: &Tri, b: &Tri) -> bool {
    *b == *a || *b == [a[1], a[2], a[0]] || *b == [a[2], a[0], a[1]]
}

fn quad_at_z(z: f64) -> [[f64; 3]; 4] {
    [[0.0, 0.0, z], [10.0, 0.0, z], [10.0, 10.0, z], [0.0, 10.0, z]]
}

#[test]
fn each_side_shows_models_face_colour_across_versions() {
    let versions = ["v4", "v5", "v6", "2016", "2017", "2018", "2019", "2020", "2021"];
    let opts = ParseOptions::default();
    for v in versions {
        let fname = format!("face_colors_{v}.skp");
        let skp = SkpFile::open(common::fixture(&fname)).unwrap();
        let baked = skp.build_scene(&opts).unwrap();
        let instanced = skp.build_instanced_scene(&opts).unwrap();

        assert_eq!(baked.glb_primitives.len(), 2, "{v}");
        let mut baked_prims = baked.glb_primitives.clone();
        baked_prims.sort_by_key(|p| p.unpainted_back);
        let bp0 = &baked_prims[0];
        let bp1 = &baked_prims[1];
        assert!(!bp0.unpainted_back, "{v}");
        assert!(bp1.unpainted_back, "{v}");
        assert_eq!(rgb_of(&baked.gltf_materials, bp0.material_index), FRONT);
        assert_eq!(rgb_of(&baked.gltf_materials, bp1.material_index), BACK);
        assert!(!baked.gltf_materials[bp0.material_index].double_sided);
        assert!(!baked.gltf_materials[bp1.material_index].double_sided);

        let fronts = corners(&bp0.positions, &bp0.indices);
        let backs = corners(&bp1.positions, &bp1.indices);
        assert!(!fronts.is_empty());
        assert_eq!(fronts.len(), backs.len());
        for (ft, bt) in fronts.iter().zip(&backs) {
            let sa: BTreeSet<Pt> = ft.iter().copied().collect();
            let sb: BTreeSet<Pt> = bt.iter().copied().collect();
            assert_eq!(sa, sb);
            assert!(!same_winding(ft, bt));
        }

        let mut inst_prims: Vec<LocalPrimitive> = Vec::new();
        for r in &instanced.mesh_resources {
            inst_prims.extend(r.primitives.iter().cloned());
        }
        assert_eq!(inst_prims.len(), 2, "{v}");
        inst_prims.sort_by_key(|p| p.unpainted_back);
        let ip0 = &inst_prims[0];
        let ip1 = &inst_prims[1];
        assert!(!ip0.unpainted_back);
        assert!(ip1.unpainted_back);
        assert_eq!(rgb_of(&instanced.gltf_materials, ip0.material_index), FRONT);
        assert_eq!(rgb_of(&instanced.gltf_materials, ip1.material_index), BACK);
        assert!(!instanced.gltf_materials[ip0.material_index].double_sided);
        assert!(!instanced.gltf_materials[ip1.material_index].double_sided);
    }
}

#[test]
fn tag_option_is_old_behaviour() {
    let opts = ParseOptions::new().with_unpainted_faces("tag");
    for v in ["v4", "2017", "2021"] {
        let fname = format!("face_colors_{v}.skp");
        let skp = SkpFile::open(common::fixture(&fname)).unwrap();
        let layer_rgb = skp.parse(&opts).unwrap().layers[0].color;

        let baked = skp.build_scene(&opts).unwrap();
        assert_eq!(baked.glb_primitives.len(), 1);
        let bp = &baked.glb_primitives[0];
        assert_eq!(rgb_of(&baked.gltf_materials, bp.material_index), layer_rgb);
        assert!(baked.gltf_materials[bp.material_index].double_sided);
        assert!(!bp.unpainted_back);

        let instanced = skp.build_instanced_scene(&opts).unwrap();
        assert_eq!(instanced.mesh_resources.len(), 1);
        assert_eq!(instanced.mesh_resources[0].primitives.len(), 1);
        let prim = &instanced.mesh_resources[0].primitives[0];
        let ip_rgb = rgb_of(&instanced.gltf_materials, prim.material_index);
        assert_eq!(ip_rgb, layer_rgb);
        assert!(instanced.gltf_materials[prim.material_index].double_sided);
        assert!(!prim.unpainted_back);
    }
}

#[test]
fn file_without_face_colours_uses_tag_colour() {
    let path = common::fixture("legacy_v3_synthetic.skp");
    let skp = SkpFile::open(path).unwrap();
    let style_opts = ParseOptions::default();
    let tag_opts = ParseOptions::new().with_unpainted_faces("tag");
    assert_eq!(skp.parse(&style_opts).unwrap().face_front_color, None);

    let style_baked = skp.build_scene(&style_opts).unwrap();
    let tag_baked = skp.build_scene(&tag_opts).unwrap();
    let style_prims = &style_baked.glb_primitives;
    let tag_prims = &tag_baked.glb_primitives;
    assert_eq!(style_prims.len(), tag_prims.len());
    for (sp, tp) in style_prims.iter().zip(tag_prims) {
        let sc = rgb_of(&style_baked.gltf_materials, sp.material_index);
        let tc = rgb_of(&tag_baked.gltf_materials, tp.material_index);
        assert_eq!(sc, tc);
        assert!(!sp.unpainted_back);
    }

    let style_inst = skp.build_instanced_scene(&style_opts).unwrap();
    let tag_inst = skp.build_instanced_scene(&tag_opts).unwrap();
    assert_eq!(style_inst.mesh_resources.len(), tag_inst.mesh_resources.len());
    for r in &style_inst.mesh_resources {
        for p in &r.primitives {
            assert!(!p.unpainted_back);
        }
    }
}

#[test]
fn unknown_option_returns_parse_error() {
    let skp = SkpFile::open(common::fixture("face_colors_2017.skp")).unwrap();
    let bad_opts = ParseOptions::new().with_unpainted_faces("layer");
    let err1 = skp.build_scene(&bad_opts).unwrap_err();
    assert_eq!(err1.stage(), Some(ParseStage::BuildScene));
    let err2 = skp.build_instanced_scene(&bad_opts).unwrap_err();
    assert_eq!(err2.stage(), Some(ParseStage::BuildScene));
}

#[test]
fn paint_wins_over_face_colours() {
    let mut b = create();
    let red = b.add_material("Red", [200u8, 10, 10], None).unwrap();
    let mut comp_builder = b.add_component_definition("Painted", &DefinitionOptions::default()).unwrap();
    comp_builder.add_face(&quad_at_z(9.0), &FaceOptions::default()).unwrap();
    let comp = comp_builder.close().unwrap();

    b.add_face(&quad_at_z(0.0), &FaceOptions { material: Some(red), ..Default::default() }).unwrap();
    b.add_face(&quad_at_z(5.0), &FaceOptions { back_material: Some(red), ..Default::default() }).unwrap();
    b.add_instance(comp, &InstanceOptions { material: Some(red), ..Default::default() }).unwrap();

    let opts = ParseOptions::default();
    let skp = SkpFile::from_buffer(b.to_bytes().unwrap());
    let model = skp.parse(&opts).unwrap();
    let front = model.face_front_color.unwrap();
    let back = model.face_back_color.unwrap();
    assert_ne!(front, back);

    let baked = skp.build_scene(&opts).unwrap();
    let mut baked_sides: BTreeSet<(Color3, bool, bool)> = BTreeSet::new();
    for p in &baked.glb_primitives {
        assert!(!p.unpainted_back);
        let c = rgb_of(&baked.gltf_materials, p.material_index);
        let ds = baked.gltf_materials[p.material_index].double_sided;
        baked_sides.insert((c, ds, p.unpainted_back));
    }
    assert!(baked_sides.contains(&([200, 10, 10], true, false)));
    assert!(baked_sides.contains(&(front, false, false)));
    assert!(baked_sides.contains(&(back, false, false)));

    let instanced = skp.build_instanced_scene(&opts).unwrap();
    let mut inst_sides: BTreeSet<(Color3, bool, bool)> = BTreeSet::new();
    for r in &instanced.mesh_resources {
        for p in &r.primitives {
            assert!(!p.unpainted_back);
            let c = rgb_of(&instanced.gltf_materials, p.material_index);
            let ds = instanced.gltf_materials[p.material_index].double_sided;
            inst_sides.insert((c, ds, p.unpainted_back));
        }
    }
    assert!(inst_sides.contains(&([200, 10, 10], true, false)));
    assert!(inst_sides.contains(&(front, false, false)));
    assert!(inst_sides.contains(&(back, false, false)));
}

#[test]
fn component_on_two_tags_is_one_mesh_resource() {
    let mut b = create();
    let tag_a = b.add_layer("A", &LayerOptions { color: Some([255, 0, 0, 255]), ..Default::default() }).unwrap();
    let tag_b = b.add_layer("B", &LayerOptions { color: Some([0, 0, 255, 255]), ..Default::default() }).unwrap();

    let mut part_builder = b.add_component_definition("Part", &DefinitionOptions::default()).unwrap();
    let unit_sq = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    part_builder.add_face(&unit_sq, &FaceOptions::default()).unwrap();
    let part = part_builder.close().unwrap();

    b.add_instance(part, &InstanceOptions { layer: Some(tag_a), ..Default::default() }).unwrap();
    b.add_instance(part, &InstanceOptions { layer: Some(tag_b), translation: [5.0, 0.0, 0.0], ..Default::default() })
        .unwrap();

    let skp = SkpFile::from_buffer(b.to_bytes().unwrap());
    let inst = skp.build_instanced_scene(&ParseOptions::default()).unwrap();
    assert_eq!(inst.mesh_resources.len(), 1);
}

#[test]
fn tag_mode_resolves_each_faces_own_tag_colour() {
    let rgb_a: Color3 = [220, 40, 50];
    let rgb_b: Color3 = [40, 180, 70];
    let rgb_c: Color3 = [50, 90, 230];
    let rgb_d: Color3 = [190, 140, 30];

    let mut b = create();
    let tag_a = b
        .add_layer("TagA", &LayerOptions { color: Some([rgb_a[0], rgb_a[1], rgb_a[2], 255]), ..Default::default() })
        .unwrap();
    let tag_b = b
        .add_layer("TagB", &LayerOptions { color: Some([rgb_b[0], rgb_b[1], rgb_b[2], 255]), ..Default::default() })
        .unwrap();
    let tag_c = b
        .add_layer("TagC", &LayerOptions { color: Some([rgb_c[0], rgb_c[1], rgb_c[2], 255]), ..Default::default() })
        .unwrap();
    let tag_d = b
        .add_layer("TagD", &LayerOptions { color: Some([rgb_d[0], rgb_d[1], rgb_d[2], 255]), ..Default::default() })
        .unwrap();

    let mut panel_builder = b.add_component_definition("Panel", &DefinitionOptions::default()).unwrap();
    panel_builder.add_face(&quad_at_z(0.0), &FaceOptions { layer: Some(tag_a), ..Default::default() }).unwrap();
    panel_builder.add_face(&quad_at_z(10.0), &FaceOptions { layer: Some(tag_b), ..Default::default() }).unwrap();
    panel_builder.add_face(&quad_at_z(20.0), &FaceOptions::default()).unwrap();
    let panel = panel_builder.close().unwrap();

    b.add_instance(panel, &InstanceOptions { layer: Some(tag_c), ..Default::default() }).unwrap();
    b.add_instance(
        panel,
        &InstanceOptions { layer: Some(tag_d), translation: [0.0, 0.0, 100.0], ..Default::default() },
    )
    .unwrap();

    let tmp_path = std::env::temp_dir().join(format!("openskp_697_{}.skp", std::process::id()));
    b.save(&tmp_path).unwrap();
    let skp = SkpFile::open(&tmp_path).unwrap();
    let _ = std::fs::remove_file(&tmp_path);

    let style_opts = ParseOptions::default();
    let tag_opts = ParseOptions::new().with_unpainted_faces("tag");
    let model = skp.parse(&style_opts).unwrap();

    let baked = skp.build_scene(&tag_opts).unwrap();
    let mut baked_by_z: BTreeMap<i32, (Color3, bool, bool)> = BTreeMap::new();
    for p in &baked.glb_primitives {
        let z_in = (f64::from(p.positions[1]) / 0.0254).round() as i32;
        baked_by_z.insert(
            z_in,
            (
                rgb_of(&baked.gltf_materials, p.material_index),
                baked.gltf_materials[p.material_index].double_sided,
                p.unpainted_back,
            ),
        );
    }
    assert_eq!(
        baked_by_z,
        BTreeMap::from([
            (0, (rgb_a, true, false)),
            (10, (rgb_b, true, false)),
            (20, (rgb_c, true, false)),
            (100, (rgb_a, true, false)),
            (110, (rgb_b, true, false)),
            (120, (rgb_d, true, false)),
        ])
    );

    let instanced = skp.build_instanced_scene(&tag_opts).unwrap();
    assert_eq!(instanced.mesh_resources.len(), 2);
    let res_by_z: Vec<BTreeMap<i32, (Color3, bool, bool)>> = instanced
        .mesh_resources
        .iter()
        .map(|r| {
            r.primitives
                .iter()
                .map(|p| {
                    let z_in = (f64::from(p.positions[1]) / 0.0254).round() as i32;
                    (
                        z_in,
                        (
                            rgb_of(&instanced.gltf_materials, p.material_index),
                            instanced.gltf_materials[p.material_index].double_sided,
                            p.unpainted_back,
                        ),
                    )
                })
                .collect()
        })
        .collect();
    assert_eq!(
        res_by_z,
        vec![
            BTreeMap::from([(0, (rgb_a, true, false)), (10, (rgb_b, true, false)), (20, (rgb_c, true, false)),]),
            BTreeMap::from([(0, (rgb_a, true, false)), (10, (rgb_b, true, false)), (20, (rgb_d, true, false)),]),
        ]
    );

    let style_inst = skp.build_instanced_scene(&style_opts).unwrap();
    assert_eq!(style_inst.mesh_resources.len(), 1);
    let mut style_sides: Vec<(Color3, bool)> = style_inst.mesh_resources[0]
        .primitives
        .iter()
        .map(|p| (rgb_of(&style_inst.gltf_materials, p.material_index), p.unpainted_back))
        .collect();
    style_sides.sort_by_key(|&(_, back)| back);
    assert_eq!(style_sides, vec![(model.face_front_color.unwrap(), false), (model.face_back_color.unwrap(), true),]);
}

#[test]
fn different_materials_with_same_colour_stay_separate() {
    const PNG_2X2: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00,
        0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x08, 0x02, 0x00, 0x00, 0x00, 0xfd, 0xd4, 0x9a, 0x73, 0x00, 0x00, 0x00,
        0x16, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xb8, 0x63, 0xa3, 0xa1, 0x51, 0x71, 0x87, 0xc1, 0x66, 0x4b,
        0xc0, 0x87, 0x13, 0x1a, 0x00, 0x27, 0x1e, 0x05, 0xdd, 0x1c, 0x14, 0xe9, 0x23, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    let tmp_dir = std::env::temp_dir();
    let pid = std::process::id();
    let png_path = tmp_dir.join(format!("openskp_697_tex_{pid}.png"));
    let skp_path = tmp_dir.join(format!("openskp_697_same_color_diff_mat_{pid}.skp"));

    struct TempGuard(std::path::PathBuf, std::path::PathBuf);
    impl Drop for TempGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
            let _ = std::fs::remove_file(&self.1);
        }
    }
    let _guard = TempGuard(png_path.clone(), skp_path.clone());
    std::fs::write(&png_path, PNG_2X2).unwrap();

    let mut b = create();
    let tex_front = b.add_texture_material("TexFront", &png_path, Some(10.0), Some(10.0), None).unwrap();
    let plain_back = b.add_material("PlainBack", [140u8, 140, 95], None).unwrap();
    let plain_blue = b.add_material("PlainBlue", [40u8, 90, 200], None).unwrap();
    let tag_white =
        b.add_layer("TagWhite", &LayerOptions { color: Some([140, 140, 95, 255]), ..Default::default() }).unwrap();
    let tag_green =
        b.add_layer("TagGreen", &LayerOptions { color: Some([50, 170, 80, 255]), ..Default::default() }).unwrap();

    let mut comp_b = b.add_component_definition("PaintedComp", &DefinitionOptions::default()).unwrap();
    comp_b.add_face(&quad_at_z(40.0), &FaceOptions::default()).unwrap();
    let comp = comp_b.close().unwrap();

    b.add_face(
        &quad_at_z(0.0),
        &FaceOptions { material: Some(tex_front), back_material: Some(plain_back), ..Default::default() },
    )
    .unwrap();
    b.add_face(
        &quad_at_z(10.0),
        &FaceOptions { material: Some(tex_front), layer: Some(tag_white), ..Default::default() },
    )
    .unwrap();
    b.add_face(
        &quad_at_z(20.0),
        &FaceOptions { material: Some(tex_front), back_material: Some(tex_front), ..Default::default() },
    )
    .unwrap();
    b.add_face(
        &quad_at_z(30.0),
        &FaceOptions { material: Some(plain_blue), back_material: Some(plain_blue), ..Default::default() },
    )
    .unwrap();
    b.add_instance(comp, &InstanceOptions { material: Some(tex_front), ..Default::default() }).unwrap();
    b.add_face(&quad_at_z(50.0), &FaceOptions { layer: Some(tag_green), ..Default::default() }).unwrap();

    b.save(&skp_path).unwrap();
    let skp = SkpFile::open(&skp_path).unwrap();
    let style_opts = ParseOptions::default();
    let tag_opts = ParseOptions::new().with_unpainted_faces("tag");
    let model = skp.parse(&style_opts).unwrap();
    let white: Color3 = [140, 140, 95];
    let blue: Color3 = [40, 90, 200];
    let green: Color3 = [50, 170, 80];

    type TriSide = (Color3, bool, bool, bool, bool);

    #[allow(clippy::too_many_arguments)]
    fn collect_prim(
        mats: &[GltfMaterial],
        pos: &[f32],
        idx: &[u32],
        back_tris: &[u32],
        mat_idx: usize,
        unp_back: bool,
        by_z: &mut BTreeMap<i32, Vec<TriSide>>,
        c_by_z: &mut BTreeMap<(i32, bool), Vec<Tri>>,
    ) {
        let mat = &mats[mat_idx];
        let has_tex = mat.pbr_metallic_roughness.base_color_texture.is_some();
        let rgb = rgb_of(mats, mat_idx);
        let back_set: BTreeSet<u32> = back_tris.iter().copied().collect();
        let tris = corners(pos, idx);
        for (t, tri) in tris.into_iter().enumerate() {
            let z = (f64::from(pos[idx[3 * t] as usize * 3 + 1]) / 0.0254).round() as i32;
            let is_back = back_set.contains(&(t as u32));
            by_z.entry(z).or_default().push((rgb, mat.double_sided, has_tex, is_back, unp_back));
            c_by_z.entry((z, is_back)).or_default().push(tri);
        }
    }

    fn sorted_vec(mut v: Vec<TriSide>) -> Vec<TriSide> {
        v.sort();
        v
    }

    let check_style = |by_z: &BTreeMap<i32, Vec<TriSide>>, c_by_z: &BTreeMap<(i32, bool), Vec<Tri>>| {
        assert_eq!(
            by_z[&0],
            sorted_vec(vec![
                (white, false, true, false, false),
                (white, false, true, false, false),
                (white, false, false, true, false),
                (white, false, false, true, false),
            ])
        );
        let fronts = &c_by_z[&(0, false)];
        let backs = &c_by_z[&(0, true)];
        assert_eq!(fronts.len(), backs.len());
        for (fa, ba) in fronts.iter().zip(backs) {
            let fs: BTreeSet<Pt> = fa.iter().copied().collect();
            let bs: BTreeSet<Pt> = ba.iter().copied().collect();
            assert_eq!(fs, bs);
            assert!(!same_winding(fa, ba));
        }
        let fb = model.face_back_color.unwrap();
        let ff = model.face_front_color.unwrap();
        assert_eq!(
            by_z[&10],
            sorted_vec(vec![
                (white, false, true, false, false),
                (white, false, true, false, false),
                (fb, false, false, true, false),
                (fb, false, false, true, false),
            ])
        );
        assert_eq!(by_z[&20], vec![(white, true, true, false, false); 2]);
        assert_eq!(by_z[&30], vec![(blue, true, false, false, false); 2]);
        assert_eq!(by_z[&40], vec![(white, true, true, false, false); 2]);
        assert_eq!(
            by_z[&50],
            sorted_vec(vec![
                (ff, false, false, false, false),
                (ff, false, false, false, false),
                (fb, false, false, true, true),
                (fb, false, false, true, true),
            ])
        );
    };

    let baked = skp.build_scene(&style_opts).unwrap();
    let mut by_z = BTreeMap::new();
    let mut c_by_z = BTreeMap::new();
    for p in &baked.glb_primitives {
        collect_prim(
            &baked.gltf_materials,
            &p.positions,
            &p.indices,
            &p.back_triangles,
            p.material_index,
            p.unpainted_back,
            &mut by_z,
            &mut c_by_z,
        );
    }
    for v in by_z.values_mut() {
        v.sort();
    }
    check_style(&by_z, &c_by_z);

    let inst = skp.build_instanced_scene(&style_opts).unwrap();
    by_z.clear();
    c_by_z.clear();
    for r in &inst.mesh_resources {
        for p in &r.primitives {
            collect_prim(
                &inst.gltf_materials,
                &p.positions,
                &p.indices,
                &p.back_triangles,
                p.material_index,
                p.unpainted_back,
                &mut by_z,
                &mut c_by_z,
            );
        }
    }
    for v in by_z.values_mut() {
        v.sort();
    }
    check_style(&by_z, &c_by_z);

    let check_tag = |by_z: &BTreeMap<i32, Vec<TriSide>>| {
        let split_white = sorted_vec(vec![
            (white, false, true, false, false),
            (white, false, true, false, false),
            (white, false, false, true, false),
            (white, false, false, true, false),
        ]);
        assert_eq!(by_z[&0], split_white);
        assert_eq!(by_z[&10], split_white);
        assert_eq!(by_z[&20], vec![(white, true, true, false, false); 2]);
        assert_eq!(by_z[&30], vec![(blue, true, false, false, false); 2]);
        assert_eq!(by_z[&40], vec![(white, true, true, false, false); 2]);
        assert_eq!(by_z[&50], vec![(green, true, false, false, false); 2]);
    };

    let baked_tag = skp.build_scene(&tag_opts).unwrap();
    by_z.clear();
    c_by_z.clear();
    for p in &baked_tag.glb_primitives {
        collect_prim(
            &baked_tag.gltf_materials,
            &p.positions,
            &p.indices,
            &p.back_triangles,
            p.material_index,
            p.unpainted_back,
            &mut by_z,
            &mut c_by_z,
        );
    }
    for v in by_z.values_mut() {
        v.sort();
    }
    check_tag(&by_z);

    let inst_tag = skp.build_instanced_scene(&tag_opts).unwrap();
    by_z.clear();
    c_by_z.clear();
    for r in &inst_tag.mesh_resources {
        for p in &r.primitives {
            collect_prim(
                &inst_tag.gltf_materials,
                &p.positions,
                &p.indices,
                &p.back_triangles,
                p.material_index,
                p.unpainted_back,
                &mut by_z,
                &mut c_by_z,
            );
        }
    }
    for v in by_z.values_mut() {
        v.sort();
    }
    check_tag(&by_z);
}
