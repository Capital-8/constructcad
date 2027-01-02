//! The crate's integration tests as one binary (one link instead of one per
//! file). Each file in this folder is a module here; `every_test_file_is_a_module`
//! fails when one is left out.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod align;
mod analytical_arcs;
mod analytical_supports;
mod arc_beams;
mod arc_strip_footings;
mod area_plans;
mod auto_dimension;
mod bar_marks;
mod beam_anchorage;
mod beam_bar_extents;
mod beams_under_slabs;
mod bracing;
mod browser_org;
mod buried_pipes;
mod cad;
mod cad_explode;
mod callouts;
mod camera_projection;
mod clash;
mod column_sections;
mod columns_through_plans;
mod commands;
mod component_array;
mod component_env;
mod component_host;
mod component_i18n;
mod component_interact;
mod component_nested;
mod component_script;
mod concrete_walls;
mod connections;
mod crop_settings;
mod curtain;
mod curved_wall_hiding;
mod design_options;
mod detail;
mod detail_components;
mod detail_lines;
mod dimension_lock;
mod dimension_slabs;
mod dimension_types;
mod drafting;
mod dxf_dimensions;
mod dxf_hidden_lines;
mod dxf_modern;
mod events;
mod extension;
mod fill_patterns;
mod finishes;
mod french_doors;
mod global_params;
mod gltf;
mod gltf_export;
mod graph;
mod graphics;
mod grid_from_walls;
mod grid_heads;
mod groups;
mod hydraulics;
mod image;
mod imperial_text;
mod interior_elevations;
mod jobs;
mod joined_wall_volumes;
mod level_heads;
mod level_heights;
mod level_rename;
mod lightning_cabling;
mod links;
mod live;
mod macro_editor;
mod macros;
mod mark_visibility;
mod mass_labels;
mod mass_material;
mod material_libraries;
mod member_finishes;
mod mep_trays_valves;
mod mirror;
mod multi_edit;
mod niche;
mod nudge;
mod obj;
mod pad;
mod pad_rebar;
mod phases;
mod pile_rebar;
mod piles;
mod pipe_fittings;
mod pipe_supports;
mod pipe_tags;
mod pipe_takeoff;
mod pipe_transition;
mod pipes;
mod plan_view_depth;
mod plugin_data;
mod plugin_scope;
mod profiles;
mod project_parameters;
mod project_templates;
mod property_lines;
mod rebar_3d_view;
mod rebar_copy;
mod rebar_in_views;
mod regions;
mod render;
mod render_settings;
mod revisions;
mod ring_footings;
mod roof_edge_overhangs;
mod roof_join;
mod roof_notch;
mod roof_plans;
mod room_colors;
mod room_separators;
mod rvt;
mod schedule_def;
mod schedule_split;
mod section_box;
mod section_mark_graphics;
mod section_marks;
mod shaft;
mod sheet_numbers;
mod skp;
mod slab_plans;
mod slab_rebar;
mod slanted_walls;
mod sloped_pads;
mod spline_walls;
mod splines;
mod spot_dimensions;
mod staggered_splices;
mod stair_plans;
mod steel_building;
mod step;
mod stirrup_hooks;
mod stirrup_legs;
mod structure_materials;
mod structure_stress;
mod sun;
mod surface_patterns;
mod sweep_curves;
mod tags;
mod text_fonts;
mod textures_paint;
mod tie_hooks;
mod title_block_migration;
mod title_blocks;
mod topography;
mod trenches;
mod truss;
mod underlay;
mod unknown_params;
mod view_detailing;
mod view_marks;
mod view_tags;
mod visual_style;
mod wall_attach;
mod wall_crossings;
mod wall_draw;
mod wall_flip;
mod wall_framing;
mod wall_history;
mod wall_layer_extents;
mod wall_location_joins;
mod wall_opening;
mod wall_profiles;
mod wall_rebar;
mod wall_sweeps;
mod window_operation;
mod zones;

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
