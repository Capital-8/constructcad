//! Issue #757: the surface pattern of a material (tiles on a floor or a
//! wall, painted or by type) draws in plans, elevations and sections in
//! every style that fills faces, at its real size and hidden by what stands
//! in front of it.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

const JOINT: [u8; 3] = [180, 170, 160];

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// A material tiled 0.6 x 0.6 m.
fn tiles(s: &mut Session) -> Value {
    let pattern = run(
        s,
        "fill_pattern_create",
        json!({"name": "60x60", "kind": "model", "lines": [
            {"angle": 0, "offset": [0, 600]}, {"angle": 90, "offset": [0, 600]}
        ]}),
    );
    let name = run(s, "material_create", json!({"name": "Piso", "color": [230, 230, 230]}))["name"].clone();
    let surface = json!({"foreground": pattern["value"], "foreground_color": JOINT});
    run(s, "material_set", json!({"material": name, "values": {"graphics": {"surface": surface}}}));
    name
}

/// The joints `view` draws.
fn joints(s: &mut Session, view: u64) -> Vec<(DVec2, DVec2)> {
    let d = s.drawing(cc_core::ViewId(view)).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { a, b, style: LineStyle::Thin, pen: Some(pen), .. } if pen.color == Some(JOINT) => {
                Some((*a, *b))
            }
            _ => None,
        })
        .collect()
}

/// Whether a joint passes through `p`.
fn at(joints: &[(DVec2, DVec2)], p: DVec2) -> bool {
    joints.iter().any(|(a, b)| cc_geom::polygon::closest_on_segment(*a, *b, p).0.distance(p) < 1e-6)
}

#[test]
fn floor_tiles_draw_in_plans_and_furniture_hides_them() {
    let mut s = Session::default();
    let material = tiles(&mut s);
    let floor =
        id(&run(&mut s, "floor_create", json!({"boundary": [[0, 0], [6, 0], [6, 6], [0, 6]], "level": "Térreo"})));
    let plan = id(&run(&mut s, "view_create", json!({"kind": "floor_plan", "level": "Térreo"})));
    assert!(joints(&mut s, plan).is_empty(), "no pattern, no joints");
    run(&mut s, "paint", json!({"element": floor, "point": [3, 3, 0], "normal": [0, 0, 1], "material": material}));
    let open = DVec2::new(0.6, 0.9);
    for style in ["hidden_line", "consistent_colors", "shaded", "textures"] {
        run(&mut s, "view_set", json!({"view": plan, "visual_style": style}));
        let lines = joints(&mut s, plan);
        assert!(at(&lines, open) && at(&lines, DVec2::new(0.9, 1.2)), "{style}: 0.6 m apart");
        assert!(!at(&lines, DVec2::new(0.9, 0.9)), "{style}: nothing within a tile");
    }
    run(&mut s, "view_set", json!({"view": plan, "visual_style": "wireframe"}));
    assert!(joints(&mut s, plan).is_empty(), "the wireframe draws no patterns");

    // A cabinet over the tiles hides them, in the style without fills too.
    run(&mut s, "view_set", json!({"view": plan, "visual_style": "hidden_line"}));
    let cabinet = run(
        &mut s,
        "component_create",
        json!({"name": "Armário", "def": {"kind": "Furniture", "params": [], "items": [
            {"name": "Caixa", "material": "", "in_plan": true,
             "shape": {"Box": {"x": "-1", "y": "-1", "z": "0", "width": "2", "depth": "2", "height": "0.9"}}}
        ]}}),
    );
    let place = json!({"type": id(&cabinet), "position": [3, 3], "level": "Térreo"});
    run(&mut s, "component_place", place);
    let lines = joints(&mut s, plan);
    assert!(at(&lines, open) && at(&lines, DVec2::new(1.5, 3.0)), "beside the cabinet");
    assert!(!at(&lines, DVec2::new(3.0, 3.0)) && !at(&lines, DVec2::new(2.4, 3.3)), "under it");
    // The plan of the level above does not see through to the story below.
    let above = id(&run(&mut s, "view_create", json!({"kind": "floor_plan", "level": "Pavimento 1"})));
    assert!(joints(&mut s, above).is_empty());
}

#[test]
fn wall_tiles_draw_in_elevations_and_sections_but_not_in_3d_views() {
    let mut s = Session::default();
    let material = tiles(&mut s);
    let wall = id(&run(&mut s, "wall_create", json!({"start": [0, 0], "end": [6, 0], "height": 3.0})));
    let half = run(&mut s, "element_get", json!({"id": wall}))["derived"]["thickness"].as_f64().unwrap() / 2.0;
    run(
        &mut s,
        "paint",
        json!({"element": wall, "point": [3, -half, 1.5], "normal": [0, -1, 0], "material": material}),
    );
    let section = run(&mut s, "view_create", json!({"kind": "section", "start": [7, -2], "end": [-1, -2]}));
    let section = id(&section);
    for style in ["hidden_line", "consistent_colors", "shaded"] {
        run(&mut s, "view_set", json!({"view": section, "visual_style": style}));
        let lines = joints(&mut s, section);
        let level = lines.iter().filter(|(a, b)| (a.y - b.y).abs() < 1e-9 && (a.y - 1.2).abs() < 1e-6);
        assert!(level.count() > 0, "{style}: a joint 1.2 m up: {lines:?}");
    }
    let three = id(&run(&mut s, "view_create", json!({"kind": "three_d"})));
    run(&mut s, "view_set", json!({"view": three, "visual_style": "shaded"}));
    assert!(joints(&mut s, three).is_empty(), "3D views draw patterns with their textures only");
}
