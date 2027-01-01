//! The crate's integration tests as one binary (one link instead of one per
//! file). Each file in this folder is a module here; `every_test_file_is_a_module`
//! fails when one is left out.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod annotation_materials_test;
mod arc_curves_test;
mod attribute_string_whitespace_test;
mod blank_document_test;
mod classic_instance_attrs_test;
mod common;
mod create_attribute_dicts_test;
mod create_hardening_test;
mod create_non_finite_test;
mod create_reference_test;
mod create_roundtrip_test;
mod create_scenes_test;
mod create_test;
mod create_vff_template_test;
mod definition_attribute_dictionaries_test;
mod definition_is_group_test;
mod edge_casts_shadows_test;
mod edit_test;
mod face_attribute_dictionaries_test;
mod guide_attribute_dictionaries_test;
mod hard_edge_normals_test;
mod inflate_test;
mod inherited_texture_test;
mod instanced_hidden_test;
mod instanced_scene_test;
mod layer_ids_test;
mod legacy_attribute_dictionaries_test;
mod legacy_def_backref_test;
mod legacy_guide_line_trailer_test;
mod legacy_image_guid_and_def_count_test;
mod legacy_layer_anchor_def_count_test;
mod legacy_leaderless_text_and_edge_refs_test;
mod legacy_recursion_limit_test;
mod legacy_scenes_test;
mod legacy_single_material_test;
mod legacy_styles_test;
mod legacy_text_inline_anchor_test;
mod legacy_textured_colorize_test;
mod legacy_unread_root_entities_test;
mod legacy_v20_test;
mod legacy_v345_def_thumbnail_test;
mod legacy_v3_format_test;
mod legacy_v4_v5_v2019_test;
mod legacy_v6_attribute_trailer_test;
mod material_color_alpha_test;
mod model_face_colors_test;
mod model_info_and_single_surface_test;
mod model_test;
mod native_compatibility_test;
mod no_scale_mask_test;
mod observability_test;
mod original_textures_test;
mod parser_test;
mod per_mesh_origin_test;
mod polyline_speed_test;
mod public_api_surface_test;
mod public_geometry_apis_test;
mod same_size_textures_test;
mod scene_capture_flags_test;
mod scene_hidden_and_back_uv_test;
mod scene_hidden_entities_test;
mod scene_pages_test;
mod scene_without_camera_test;
mod section_plane_active_test;
mod text_leaders_test;
mod texture_test;
mod triangulator_test;
mod unpainted_face_colors_test;
mod vff_layer_materials_test;
mod vff_package_guard_test;

/// Every `.rs` file of `tests/` is declared above, so none is skipped.
#[test]
fn every_test_file_is_a_module() {
    let main = include_str!("main.rs");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) =
            path.file_stem().and_then(|s| s.to_str()).filter(|_| path.extension().is_some_and(|e| e == "rs"))
        else {
            continue;
        };
        assert!(
            stem == "main" || main.contains(&format!("\nmod {stem};")),
            "tests/{stem}.rs is not a module of tests/main.rs"
        );
    }
}
