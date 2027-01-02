//! The component modeling commands: parameters, reference planes and lines,
//! and dimensions that parameters drive.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// A bench: one box piece, 1.2 m wide, centered.
fn bench(s: &mut Session) -> Value {
    let def = json!({
        "params": [{"name": "Width", "value": 1.2}],
        "items": [{"name": "Seat", "shape": {"Box": {
            "x": "-Width/2", "y": "-0.2", "z": "0.4", "width": "Width", "depth": "0.4", "height": "0.05"
        }}}]
    });
    run(s, "component_create", json!({"name": "Bench", "def": def}))
}

fn plane(c: &Value, name: &str) -> f64 {
    let planes = c["planes"].as_array().unwrap();
    f(&planes.iter().find(|p| p["name"] == name).unwrap_or_else(|| panic!("no plane {name}"))["value"])
}

#[test]
fn reference_planes_driven_by_labeled_dimensions() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    // The origin planes are always there.
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["component"], "Bench");
    for name in ["CenterX", "CenterY", "Base"] {
        assert_eq!(plane(&c, name), 0.0);
    }
    // Left and right planes, the right one reading the left.
    let left = run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "-0.6", "name": "Left"}));
    assert_eq!(left["name"], "Left");
    let right = run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "Left + 1"}));
    assert_eq!(right["name"], "Plane1");
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Plane1", "rename": "Right"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(plane(&c, "Right"), 0.4);

    // A dimension labeled with Width drives the right plane.
    let depth = s.doc.undo_depth();
    let dim = run(
        &mut s,
        "component_dimension_add",
        json!({"type": ty, "view": "plan", "from": "Left", "to": "Right", "label": "Width", "place": -0.5}),
    );
    assert_eq!(s.doc.undo_depth(), depth + 1, "one undo step");
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.6).abs() < 1e-12, "{c}");
    assert!((f(&c["dimensions"][0]["value"]) - 1.2).abs() < 1e-12);
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    // A new value for the dimension changes the parameter, and the plane follows.
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": dim["index"], "value": 1.5}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.9).abs() < 1e-12);
    assert_eq!(c["types"][0]["values"]["Width"], 1.5);

    // A label that does not exist yet is created with the current distance.
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "z", "at": "0.45", "name": "Top"}));
    run(&mut s, "component_dimension_add", json!({"type": ty, "view": "front", "from": "Top", "to": "Base"}));
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": 1, "label": "Height"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    // The origin plane stays: the label moves Top.
    assert_eq!(c["types"][0]["values"]["Height"], 0.45);
    let top = c["def"]["ref_planes"].as_array().unwrap().iter().find(|p| p["name"] == "Top").unwrap().clone();
    assert_eq!(top["at"], "Base + Height");
    // Taking the label off keeps the plane where it is.
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Height", "value": 0.5}));
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": 1, "label": ""}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Top") - 0.5).abs() < 1e-12);
    assert!(c["dimensions"][1]["dimension"]["label"].is_null());
    // An unlabeled dimension moves its plane directly.
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": 1, "value": 0.42}));
    assert!((plane(&run(&mut s, "component_get", json!({"type": ty})), "Top") - 0.42).abs() < 1e-12);
}

#[test]
fn pieces_follow_planes_and_renames_reach_every_expression() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "-Width/2", "name": "Left"}));
    // A piece reads the plane (pieces are edited through the definition until the sketch tools).
    let mut def = run(&mut s, "component_get", json!({"type": ty}))["def"].clone();
    def["items"][0]["shape"]["Box"]["x"] = json!("Left");
    run(&mut s, "type_set", json!({"type": ty, "params": {"def": def}}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Left", "rename": "LeftFace"}));
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "rename": "W"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["def"]["items"][0]["shape"]["Box"]["x"], "LeftFace");
    assert_eq!(c["def"]["ref_planes"][0]["at"], "-W/2");
    // A plane or parameter in use cannot go.
    assert_eq!(
        fails(&mut s, "component_ref_plane_delete", json!({"type": ty, "name": "LeftFace"})),
        ErrorCode::Rejected
    );
    assert_eq!(fails(&mut s, "component_param_delete", json!({"type": ty, "name": "W"})), ErrorCode::Rejected);
    // Origin planes cannot be moved or removed.
    assert_eq!(
        fails(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Base", "at": "1"})),
        ErrorCode::Rejected
    );
    assert_eq!(
        fails(&mut s, "component_ref_plane_delete", json!({"type": ty, "name": "CenterX"})),
        ErrorCode::Rejected
    );
    // Names must be valid and free; expressions must evaluate; no cycles.
    let depth = s.doc.undo_depth();
    for (cmd, args) in [
        ("component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "0", "name": "W"})),
        ("component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "0", "name": "Base"})),
        ("component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "0", "name": "2nd"})),
        ("component_ref_plane_add", json!({"type": ty, "axis": "w", "at": "0"})),
        ("component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "Missing + 1"})),
        ("component_ref_plane_set", json!({"type": ty, "name": "LeftFace", "at": "LeftFace + 1"})),
        ("component_param_add", json!({"type": ty, "name": "LeftFace"})),
        ("component_dimension_add", json!({"type": ty, "view": "side", "from": "LeftFace", "to": "CenterX"})),
        ("component_dimension_add", json!({"type": ty, "view": "plan", "from": "LeftFace", "to": "Base"})),
        ("component_ref_line_add", json!({"type": ty, "plane": "front", "start": ["0", "0"], "end": ["Nope", "1"]})),
    ] {
        assert_eq!(fails(&mut s, cmd, args.clone()), ErrorCode::InvalidArguments, "{cmd} {args}");
    }
    assert_eq!(s.doc.undo_depth(), depth, "refused commands change nothing");
    // A reference line on the front plane, then removed.
    let line = run(
        &mut s,
        "component_ref_line_add",
        json!({"type": ty, "plane": "front", "start": ["LeftFace", "0"], "end": ["0", "0.4"]}),
    );
    assert_eq!(line["name"], "Line1");
    run(&mut s, "component_ref_line_delete", json!({"type": ty, "name": "Line1"}));
    assert!(run(&mut s, "component_get", json!({"type": ty}))["def"]["ref_lines"].is_null());
}

#[test]
fn every_type_of_the_component_follows_but_keeps_its_values() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    let wide = run(&mut s, "type_duplicate", json!({"type": ty, "name": "Bench wide"}));
    run(&mut s, "component_param_set", json!({"type": wide["id"], "name": "Width", "value": 2.0}));
    run(&mut s, "component_param_add", json!({"type": ty, "name": "Depth", "value": 0.4, "instance": true}));
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "rename": "W"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let types = c["types"].as_array().unwrap();
    assert_eq!(types.len(), 2);
    assert_eq!(types[0]["values"], json!({"W": 1.2, "Depth": 0.4}));
    assert_eq!(types[1]["values"], json!({"W": 2.0, "Depth": 0.4}));
    // One undo takes the rename back from both.
    run(&mut s, "undo", json!({}));
    let c = run(&mut s, "component_get", json!({"type": wide["id"]}));
    assert_eq!(c["types"][0]["values"]["Width"], 2.0);
    // Not a component type.
    let wall = run(&mut s, "types_list", json!({"category": "wall"}))[0]["id"].clone();
    assert_eq!(fails(&mut s, "component_get", json!({"type": wall})), ErrorCode::InvalidArguments);
}

/// The example bench, modeled with commands only: sketched pieces locked to
/// planes follow the parameters, and the void cuts the seat.
#[test]
fn the_example_bench_is_built_and_follows_its_parameters() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/component_bench.ccmacro");
    let steps = cc_engine::script::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut s = Session::default();
    cc_engine::script::run(&mut s, &steps).unwrap_or_else(|(_, e)| panic!("step {}: {}", e.index + 1, e.error));
    let c = run(&mut s, "component_get", json!({"type": "Bench"}));
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    let items = c["def"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    assert_eq!(items[0]["shape"]["Profile"]["offset"], "Under");
    assert_eq!(items[0]["shape"]["Profile"]["depth"], "Top - Under");
    let width = |s: &mut Session| {
        let ty = s.project().types.values().find(|t| t.name == "Bench").unwrap().clone();
        let cc_core::TypeData::Component { def, .. } = &ty.data else { panic!() };
        let solids = cc_geom::resolve_component(def, &Default::default());
        let xs = solids
            .iter()
            .flat_map(|p| p.footprint.iter().map(|q| q.x))
            .chain(solids.iter().flat_map(|p| p.faces.iter().flatten().map(|q| q.x)));
        let (lo, hi) = xs.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        (hi - lo, solids.len())
    };
    let (w, solids) = width(&mut s);
    assert!((w - 1.2).abs() < 1e-9, "{w}");
    // Seat (cut by the hole) and two legs.
    assert!(solids >= 3, "{solids}");
    run(&mut s, "component_param_set", json!({"type": "Bench", "name": "Width", "value": 1.6}));
    assert!((width(&mut s).0 - 1.6).abs() < 1e-9);
    let c = run(&mut s, "component_get", json!({"type": "Bench"}));
    assert!((plane(&c, "Right") - 0.8).abs() < 1e-12);
}

#[test]
fn sketched_pieces_extrude_revolve_and_change() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "z", "at": "0.4", "name": "Seat"}));
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "0.5", "name": "Post"}));
    // A turned foot: a rectangle on the front plane revolved about the Post plane.
    let foot = run(
        &mut s,
        "component_piece_add",
        json!({"type": ty, "kind": "revolution", "plane": "front", "axis": "Post",
               "points": [{"u": "Post", "v": 0}, {"u": "Post + 0.03", "v": 0}, {"u": "Post + 0.03", "v": "Seat"}, {"u": "Post", "v": "Seat"}]}),
    );
    assert_eq!(foot["index"], 1);
    // An extrusion's end can be moved alone; its start stays.
    let slab = run(
        &mut s,
        "component_piece_add",
        json!({"type": ty, "plane": "plan", "start": "Base", "end": "Seat",
               "points": [{"u": -0.1, "v": -0.1}, {"u": 0.1, "v": -0.1}, {"u": 0.1, "v": 0.1}, {"u": -0.1, "v": 0.1}]}),
    );
    run(
        &mut s,
        "component_piece_set",
        json!({"type": ty, "index": slab["index"], "end": "Seat - 0.05", "void": true, "name": "Pocket"}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let item = &c["def"]["items"][2];
    assert_eq!(item["name"], "Pocket");
    assert_eq!(item["void"], true);
    assert_eq!(item["shape"]["Profile"]["offset"], "Base");
    assert_eq!(item["shape"]["Profile"]["depth"], "(Seat - 0.05) - Base");
    run(&mut s, "component_piece_set", json!({"type": ty, "index": 2, "start": 0.1}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["def"]["items"][2]["shape"]["Profile"]["depth"], "(Seat - 0.05) - 0.1");
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    // Moving the post plane moves the turned foot.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Post", "at": "0.55"}));
    // Refused: bad kinds, too few points, unknown names, a revolution without an axis,
    // axis on an extrusion, a box given a sketch, a piece that is not there.
    let depth = s.doc.undo_depth();
    for (cmd, args) in [
        (
            "component_piece_add",
            json!({"type": ty, "kind": "loft", "plane": "plan", "points": [{"u": 0, "v": 0}, {"u": 1, "v": 0}]}),
        ),
        ("component_piece_add", json!({"type": ty, "plane": "plan", "points": [{"u": 0, "v": 0}]})),
        (
            "component_piece_add",
            json!({"type": ty, "plane": "plan", "points": [{"u": "Nope", "v": 0}, {"u": 1, "v": 0}, {"u": 1, "v": 1}]}),
        ),
        (
            "component_piece_add",
            json!({"type": ty, "kind": "revolution", "plane": "front", "points": [{"u": 0.1, "v": 0}, {"u": 0.2, "v": 0}, {"u": 0.2, "v": 1}]}),
        ),
        ("component_piece_set", json!({"type": ty, "index": 2, "axis": 0})),
        ("component_piece_set", json!({"type": ty, "index": 0, "end": 1})),
        ("component_piece_set", json!({"type": ty, "index": 9, "void": true})),
    ] {
        let code = fails(&mut s, cmd, args.clone());
        assert!(matches!(code, ErrorCode::InvalidArguments | ErrorCode::NotFound), "{cmd} {args}: {code:?}");
    }
    run(&mut s, "component_piece_delete", json!({"type": ty, "index": 2}));
    run(&mut s, "component_piece_delete", json!({"type": ty, "index": 1}));
    // The last piece too: a component may be empty while it is shaped.
    run(&mut s, "component_piece_delete", json!({"type": ty, "index": 0}));
    assert_eq!(fails(&mut s, "component_piece_delete", json!({"type": ty, "index": 0})), ErrorCode::NotFound);
    assert_eq!(s.doc.undo_depth(), depth + 3);
}

#[test]
fn sweeps_follow_paths_and_blends_join_outlines() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "0.5", "name": "Edge"}));
    let square = |h: f64| json!([{"u": -h, "v": -h}, {"u": h, "v": -h}, {"u": h, "v": h}, {"u": -h, "v": h}]);
    // A rail: a 4 cm square section along an L path that ends on the Edge plane.
    let rail = run(
        &mut s,
        "component_piece_add",
        json!({"type": ty, "kind": "sweep", "plane": "plan", "start": 0.6, "points": square(0.02),
               "path": [{"u": -0.5, "v": 0}, {"u": 0, "v": 0, "radius": 0.4}, {"u": "Edge", "v": 0.3}]}),
    );
    // A tapered foot: a square blended into a circle.
    let foot = run(
        &mut s,
        "component_piece_add",
        json!({"type": ty, "kind": "blend", "plane": "plan", "start": 0, "end": 0.3, "points": square(0.05),
               "top": [{"u": -0.02, "v": 0, "radius": 0.02}, {"u": 0.02, "v": 0, "radius": 0.02}]}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    assert!(c["def"]["items"][rail["index"].as_u64().unwrap() as usize]["shape"]["Sweep"].is_object());
    let blend = &c["def"]["items"][foot["index"].as_u64().unwrap() as usize]["shape"]["Blend"];
    assert_eq!(blend["depth"], "0.3");
    // The pieces resolve to closed solids with volume.
    let ty_data = s.project().types.values().find(|t| t.name == "Bench").unwrap().data.clone();
    let cc_core::TypeData::Component { def, .. } = ty_data else { panic!() };
    let (parts, errors) = def.resolve(&Default::default());
    assert!(errors.is_empty(), "{errors:?}");
    for p in parts.iter().filter(|p| !p.faces.is_empty()) {
        assert!(cc_core::sweep::volume(&p.faces) > 0.0);
    }
    // Moving the Edge plane moves the rail's end; the blend's top and end change.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Edge", "at": "0.6"}));
    run(&mut s, "component_piece_set", json!({"type": ty, "index": foot["index"], "end": 0.4, "top": square(0.03)}));
    run(
        &mut s,
        "component_piece_set",
        json!({"type": ty, "index": rail["index"], "path": [{"u": 0, "v": 0}, {"u": 0, "v": 0.4}]}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    // Paths only on sweeps, tops only on blends; a sweep needs a path, a blend a top.
    for (cmd, args) in [
        ("component_piece_set", json!({"type": ty, "index": 0, "path": [{"u": 0, "v": 0}, {"u": 1, "v": 0}]})),
        ("component_piece_set", json!({"type": ty, "index": rail["index"], "top": square(0.1)})),
        ("component_piece_set", json!({"type": ty, "index": rail["index"], "end": 1})),
        ("component_piece_add", json!({"type": ty, "kind": "sweep", "plane": "plan", "points": square(0.02)})),
        ("component_piece_add", json!({"type": ty, "kind": "blend", "plane": "plan", "points": square(0.02)})),
        (
            "component_piece_add",
            json!({"type": ty, "kind": "sweep", "plane": "plan", "points": square(0.02),
                                        "path": [{"u": 0, "v": 0}, {"u": 0, "v": 0}]}),
        ),
    ] {
        assert_eq!(fails(&mut s, cmd, args.clone()), ErrorCode::InvalidArguments, "{cmd} {args}");
    }
}

#[test]
fn equalities_keep_a_plane_halfway_as_the_others_move() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    for (name, at) in [("Left", "-0.6"), ("Right", "0.4"), ("Mid", "0")] {
        run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": at, "name": name}));
    }
    let depth = s.doc.undo_depth();
    let eq = run(
        &mut s,
        "component_equal_add",
        json!({"type": ty, "view": "plan", "a": "Left", "middle": "Mid", "b": "Right", "place": 0.5}),
    );
    assert_eq!(eq["index"], 0);
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Mid") + 0.1).abs() < 1e-12);
    // A labeled dimension drives Right; Mid follows.
    run(
        &mut s,
        "component_dimension_add",
        json!({"type": ty, "view": "plan", "from": "Left", "to": "Right", "label": "Width"}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.6).abs() < 1e-12 && plane(&c, "Mid").abs() < 1e-12, "{c}");
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    // Moving the middle by hand would break it: refused.
    assert_eq!(
        fails(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Mid", "at": "0.2"})),
        ErrorCode::InvalidArguments
    );
    assert_eq!(
        fails(
            &mut s,
            "component_equal_add",
            json!({"type": ty, "view": "front", "a": "Left", "middle": "Mid", "b": "Mid"})
        ),
        ErrorCode::InvalidArguments
    );
    // Deleting the equality keeps Mid halfway; deleting one of its planes takes the equality too.
    run(&mut s, "component_equal_delete", json!({"type": ty, "index": 0}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Mid", "at": "0.2"}));
    run(&mut s, "component_equal_add", json!({"type": ty, "view": "plan", "a": "Left", "middle": "Mid", "b": "Right"}));
    run(&mut s, "component_ref_plane_delete", json!({"type": ty, "name": "Mid"}));
    assert!(run(&mut s, "component_get", json!({"type": ty}))["def"]["equals"].is_null());
}

/// #499: an equality whose middle cannot move (an origin plane, or one a
/// dimension drives) moves an outer plane instead.
#[test]
fn equalities_about_a_fixed_middle_move_an_outer_plane() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    for (name, at) in [("Left", "-0.3"), ("Right", "Left + 1")] {
        run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": at, "name": name}));
    }
    // Width labels Left–Right: centered on CenterX, Left goes half of it to the left.
    let width = json!({"type": ty, "view": "plan", "from": "Left", "to": "Right", "label": "Width"});
    run(&mut s, "component_dimension_add", width);
    let eq = json!({"type": ty, "view": "plan", "a": "Left", "middle": "CenterX", "b": "Right"});
    assert_eq!(run(&mut s, "component_equal_add", eq)["index"], 0);
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Left") + 0.6).abs() < 1e-12 && (plane(&c, "Right") - 0.6).abs() < 1e-12, "{c}");
    assert!(c["problems"].as_array().unwrap().is_empty(), "{}", c["problems"]);
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "value": 2.0}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Left") + 1.0).abs() < 1e-12 && (plane(&c, "Right") - 1.0).abs() < 1e-12, "{c}");

    // With no dimension between them, one outer plane mirrors the other.
    for (name, at) in [("Back", "-0.1"), ("Front", "0.5")] {
        run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "y", "at": at, "name": name}));
    }
    let eq = json!({"type": ty, "view": "plan", "a": "Back", "middle": "CenterY", "b": "Front"});
    run(&mut s, "component_equal_add", eq);
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Front") - 0.1).abs() < 1e-12, "{c}");

    // Nothing can move: both outer planes driven by labels from the middle.
    for (name, at) in [("Low", "0.2"), ("High", "0.9")] {
        run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "z", "at": at, "name": name}));
    }
    for (to, label) in [("Low", "Sill"), ("High", "Head")] {
        let dim = json!({"type": ty, "view": "front", "from": "Base", "to": to, "label": label});
        run(&mut s, "component_dimension_add", dim);
    }
    let eq = json!({"type": ty, "view": "front", "a": "Low", "middle": "Base", "b": "High"});
    assert_eq!(fails(&mut s, "component_equal_add", eq), ErrorCode::Rejected);
}

/// #499: a locked dimension keeps its distance; its moving plane follows.
#[test]
fn locked_dimensions_keep_their_distance() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    for (name, at) in [("Left", "-0.6"), ("Right", "0.4")] {
        run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": at, "name": name}));
    }
    let dim = json!({"type": ty, "view": "plan", "from": "Left", "to": "Right", "locked": true});
    let index = run(&mut s, "component_dimension_add", dim)["index"].clone();
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["def"]["dimensions"][0]["locked"], true);
    // Moving Left moves Right.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Left", "at": "-0.2"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.8).abs() < 1e-12, "{c}");
    // A new value is kept too.
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": index, "value": 0.5}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Left", "at": "0"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.5).abs() < 1e-12, "{c}");
    // Unlocked, Right stays where it is and no longer follows.
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": index, "locked": false}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Left", "at": "0.1"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.5).abs() < 1e-12, "{c}");
    assert!(c["def"]["dimensions"][0]["locked"].is_null(), "{c}");
    // A plane another expression sets cannot be locked over.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Right", "at": "Left * 3"}));
    let lock = json!({"type": ty, "index": index, "locked": true});
    assert_eq!(fails(&mut s, "component_dimension_set", lock), ErrorCode::Rejected);
    // Deleting a locked dimension leaves its plane where it is.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Right", "at": "0.7"}));
    run(&mut s, "component_dimension_set", json!({"type": ty, "index": index, "locked": true}));
    run(&mut s, "component_dimension_delete", json!({"type": ty, "index": index}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Left", "at": "-0.5"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert!((plane(&c, "Right") - 0.7).abs() < 1e-12, "{c}");
}

#[test]
fn pieces_take_parts_of_ellipses() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    // An elliptical plate 2 Width by 0.6, drawn as two halves of the ellipse.
    let half = |u: &str| json!({"u": u, "v": 0, "ellipse": {"u": 0, "v": 0, "rx": "Width", "ry": 0.3}});
    let plate = run(
        &mut s,
        "component_piece_add",
        json!({"type": ty, "plane": "plan", "start": "0", "end": "0.02", "points": [half("Width"), half("-Width")]}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let points = &c["def"]["items"][plate["index"].as_u64().unwrap() as usize]["shape"]["Profile"]["points"];
    assert_eq!(points[0]["ellipse"]["rx"], "Width", "{c}");
    // Renaming the parameter reaches the ellipse.
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "rename": "W"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let points = &c["def"]["items"][plate["index"].as_u64().unwrap() as usize]["shape"]["Profile"]["points"];
    assert_eq!((points[0]["u"].clone(), points[1]["ellipse"]["rx"].clone()), (json!("W"), json!("W")));
    // A bad expression in an ellipse is refused.
    let bad = json!({"u": 1, "v": 0, "ellipse": {"u": 0, "v": 0, "rx": "Nope", "ry": 0.3}});
    assert_eq!(
        fails(&mut s, "component_piece_add", json!({"type": ty, "plane": "plan", "points": [bad, half("-1")]})),
        ErrorCode::InvalidArguments
    );
}

/// Connectors added, changed and removed by commands: locked to a plane
/// they follow it, renaming the plane keeps the lock, and bad values are
/// refused without an undo step.
#[test]
fn connectors_are_added_locked_to_planes_and_removed() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "Width/2", "name": "Right"}));
    let depth = s.doc.undo_depth();
    let added = run(
        &mut s,
        "component_connector_add",
        json!({"type": ty, "system": "cold_water", "x": "Right", "y": 0.1, "z": 0.3, "direction": "back",
               "diameter": 0.02}),
    );
    assert_eq!((added["index"].as_u64(), added["name"].as_str()), (Some(0), Some("Connector1")));
    assert_eq!(s.doc.undo_depth(), depth + 1, "one undo step");
    let second = run(&mut s, "component_connector_add", json!({"type": ty, "name": "Drain", "system": "sanitary"}));
    assert_eq!(second["index"], 1);
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let k = &c["connectors"][0];
    assert_eq!((k["system"].as_str(), k["direction"].as_str()), (Some("cold_water"), Some("back")));
    assert_eq!(k["point"], json!([0.6, 0.1, 0.3]));
    assert_eq!(k["diameter"], 0.02);
    assert_eq!(c["connectors"][1]["point"], json!([0.0, 0.0, 0.0]));

    // Locked to Right: a wider bench moves it, and a renamed plane keeps it.
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "value": 2.0}));
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Right", "rename": "Edge"}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["def"]["connectors"][0]["x"], "Edge");
    assert!((f(&c["connectors"][0]["point"][0]) - 1.0).abs() < 1e-12, "{}", c["connectors"]);

    // Changes: name, system, height, direction; an empty diameter clears it.
    run(
        &mut s,
        "component_connector_set",
        json!({"type": ty, "index": 0, "name": "Supply", "system": "hot_water", "z": "0.2 + 0.05",
               "direction": "down", "diameter": ""}),
    );
    let c = run(&mut s, "component_get", json!({"type": ty}));
    let k = &c["connectors"][0];
    assert_eq!((k["name"].as_str(), k["system"].as_str()), (Some("Supply"), Some("hot_water")));
    assert!((f(&k["point"][2]) - 0.25).abs() < 1e-12 && k["direction"] == "down" && k["diameter"].is_null());

    // Refused: unknown names, a taken name, an expression that does not
    // resolve, a missing connector; none leaves an undo step.
    let depth = s.doc.undo_depth();
    let bad = [
        ("component_connector_add", json!({"type": ty, "system": "steam"})),
        ("component_connector_add", json!({"type": ty, "direction": "sideways"})),
        ("component_connector_add", json!({"type": ty, "name": "Drain"})),
        ("component_connector_add", json!({"type": ty, "x": "Nowhere"})),
        ("component_connector_set", json!({"type": ty, "index": 0, "name": "Drain"})),
        ("component_connector_set", json!({"type": ty, "index": 9, "z": 1})),
        ("component_connector_delete", json!({"type": ty, "index": 9})),
    ];
    for (name, args) in bad {
        let code = fails(&mut s, name, args.clone());
        assert!(matches!(code, ErrorCode::InvalidArguments | ErrorCode::NotFound), "{name} {args}: {code:?}");
    }
    assert_eq!(s.doc.undo_depth(), depth);
    // Deleting the plane it is locked to is refused while the connector reads it.
    assert_eq!(fails(&mut s, "component_ref_plane_delete", json!({"type": ty, "name": "Edge"})), ErrorCode::Rejected);

    run(&mut s, "component_connector_delete", json!({"type": ty, "index": 0}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["connectors"].as_array().map(Vec::len), Some(1));
    assert_eq!(c["connectors"][0]["name"], "Drain");
    run(&mut s, "undo", json!({}));
    let c = run(&mut s, "component_get", json!({"type": ty}));
    assert_eq!(c["connectors"].as_array().map(Vec::len), Some(2));
}

/// A generic component starts with no pieces (users kept trying to delete
/// the starting box and could not): it is not placed until it has one, and
/// its last piece may be deleted again.
#[test]
fn a_generic_component_starts_empty() {
    let mut s = Session::default();
    let ty = s.execute("component_create", json!({"name": "Peça", "kind": "Generic"})).unwrap()["id"].as_u64().unwrap();
    let got = s.execute("component_get", json!({"type": ty})).unwrap();
    assert!(got["def"]["items"].as_array().is_none_or(Vec::is_empty), "{}", got["def"]);
    let place = json!({"type": ty, "position": [1.0, 1.0]});
    assert_eq!(s.execute("component_place", place.clone()).unwrap_err().code, ErrorCode::InvalidArguments);

    let square = json!([{"u": 0, "v": 0}, {"u": 0.5, "v": 0}, {"u": 0.5, "v": 0.5}, {"u": 0, "v": 0.5}]);
    s.execute("component_piece_add", json!({"type": ty, "plane": "plan", "points": square, "end": 0.4})).unwrap();
    s.execute("component_place", place).unwrap();
    s.execute("component_piece_delete", json!({"type": ty, "index": 0})).unwrap();
    let got = s.execute("component_get", json!({"type": ty})).unwrap();
    assert!(got["def"]["items"].as_array().is_none_or(Vec::is_empty));
}

/// The least and greatest corner of every solid of a placed component.
fn corners(s: &mut Session) -> Vec<([f64; 3], [f64; 3])> {
    let g = s.geometry();
    let mut out: Vec<([f64; 3], [f64; 3])> = Vec::new();
    for solid in &g.solids {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in solid.faces.iter().flat_map(|f| &f.verts) {
            for (k, v) in p.to_array().into_iter().enumerate() {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        out.push((lo, hi));
    }
    out
}

fn near(got: ([f64; 3], [f64; 3]), lo: [f64; 3], hi: [f64; 3]) {
    let ok = (0..3).all(|k| (got.0[k] - lo[k]).abs() < 1e-6 && (got.1[k] - hi[k]).abs() < 1e-6);
    assert!(ok, "{got:?} instead of {lo:?} {hi:?}");
}

/// Finished pieces are moved, copied and mirrored (#716), and what follows
/// a plane keeps following it.
#[test]
fn finished_pieces_move_copy_and_mirror() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "x", "at": "1", "name": "Side"}));
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "z", "at": "0.4", "name": "Under"}));
    // A wedge beside the plane, up to the seat.
    let wedge = json!({"type": ty, "kind": "extrusion", "plane": "plan", "name": "Wedge", "start": "0", "end": "Under",
        "points": [{"u": "Side", "v": 0}, {"u": 1.3, "v": 0}, {"u": "Side", "v": 0.2, "radius": -0.5}]});
    run(&mut s, "component_piece_add", wedge);
    run(&mut s, "component_place", json!({"type": ty, "position": [0, 0]}));
    let before = corners(&mut s);
    near(before[0], [-0.6, -0.2, 0.4], [0.6, 0.2, 0.45]);

    let got = run(&mut s, "component_piece_move", json!({"type": ty, "pieces": [0, 1], "dx": 0.1, "dz": 0.05}));
    assert_eq!(got["pieces"], json!([0, 1]));
    let after = corners(&mut s);
    for (b, a) in before.iter().zip(&after) {
        let by = |c: [f64; 3]| [c[0] + 0.1, c[1], c[2] + 0.05];
        near(*a, by(b.0), by(b.1));
    }
    // It still follows the planes and the width.
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Under", "at": "0.5"}));
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "value": 1.0}));
    let moved = corners(&mut s);
    near(moved[0], [-0.4, -0.2, 0.45], [0.6, 0.2, 0.5]);
    assert!((moved[1].1[2] - 0.55).abs() < 1e-9 && (moved[1].0[2] - 0.05).abs() < 1e-9, "{moved:?}");

    // A copy is added after the others.
    let got = run(&mut s, "component_piece_move", json!({"type": ty, "pieces": [0], "dy": 1, "copy": true}));
    assert_eq!(got["pieces"], json!([2]));
    let all = corners(&mut s);
    assert_eq!(all.len(), 3);
    near(all[0], moved[0].0, moved[0].1);

    // Mirrored about a plane, and back: the same solids.
    let mirror = json!({"type": ty, "pieces": [0, 1, 2], "plane": "Side"});
    run(&mut s, "component_piece_mirror", mirror.clone());
    for (b, a) in all.iter().zip(&corners(&mut s)) {
        near(*a, [2.0 - b.1[0], b.0[1], b.0[2]], [2.0 - b.0[0], b.1[1], b.1[2]]);
    }
    run(&mut s, "component_piece_mirror", mirror);
    for (b, a) in all.iter().zip(&corners(&mut s)) {
        near(*a, b.0, b.1);
    }
    for axis in ["y", "z"] {
        let k = if axis == "y" { 1 } else { 2 };
        run(&mut s, "component_piece_mirror", json!({"type": ty, "pieces": [0, 1, 2], "axis": axis, "at": 0.3}));
        for (b, a) in all.iter().zip(&corners(&mut s)) {
            let (mut lo, mut hi) = *b;
            (lo[k], hi[k]) = (0.6 - b.1[k], 0.6 - b.0[k]);
            near(*a, lo, hi);
        }
        run(&mut s, "component_piece_mirror", json!({"type": ty, "pieces": [0, 1, 2], "axis": axis, "at": 0.3}));
    }

    for args in [
        json!({"type": ty, "pieces": [], "plane": "Side"}),
        json!({"type": ty, "pieces": [9], "plane": "Side"}),
        json!({"type": ty, "pieces": [0], "plane": "Nowhere"}),
        json!({"type": ty, "pieces": [0]}),
        json!({"type": ty, "pieces": [0], "axis": "w"}),
    ] {
        fails(&mut s, "component_piece_mirror", args);
    }
}

/// Revolutions, sweeps and blends mirror to the shape seen in the mirror:
/// every vertex of one has its image in the other.
#[test]
fn every_kind_of_sketch_mirrors() {
    let p = |u: f64, v: f64| json!({"u": u, "v": v});
    let square = json!([p(0.3, 0.1), p(0.6, 0.1), {"u": 0.6, "v": 0.3, "radius": 0.2}, p(0.3, 0.4)]);
    let small = json!([p(0.0, 0.0), p(0.05, 0.0), p(0.02, 0.1)]);
    let pieces = [
        json!({"kind": "revolution", "points": square, "axis": 0.1, "angle": 70, "start": 0.2}),
        json!({"kind": "sweep", "points": small, "start": 0.2,
            "path": [p(0.0, 0.0), {"u": 1.0, "v": 0.0, "radius": 0.9}, p(1.5, 0.6)]}),
        json!({"kind": "blend", "points": [p(0.3, 0.1), p(0.6, 0.1), p(0.6, 0.3), p(0.3, 0.4)], "top": [p(0.4, 0.2), p(0.5, 0.2), p(0.5, 0.3), p(0.4, 0.3)],
            "start": 0.2, "end": 0.9}),
    ];
    for plane in ["plan", "front", "side"] {
        for (piece, (k, axis)) in
            pieces.iter().flat_map(|p| ["x", "y", "z"].into_iter().enumerate().map(move |a| (p, a)))
        {
            let mut s = Session::default();
            let ty = bench(&mut s)["id"].clone();
            let mut args = piece.clone();
            args["type"] = ty.clone();
            args["plane"] = json!(plane);
            run(&mut s, "component_piece_add", args);
            run(&mut s, "component_piece_delete", json!({"type": ty, "index": 0}));
            run(&mut s, "component_place", json!({"type": ty, "position": [0, 0]}));
            let points = |s: &mut Session| -> Vec<[f64; 3]> {
                s.geometry().solids.iter().flat_map(|x| &x.faces).flat_map(|f| &f.verts).map(|p| p.to_array()).collect()
            };
            let before = points(&mut s);
            assert!(!before.is_empty());
            run(&mut s, "component_piece_mirror", json!({"type": ty, "pieces": [0], "axis": axis, "at": 0.25}));
            let after = points(&mut s);
            assert_eq!(before.len(), after.len());
            for b in &before {
                let mut want = *b;
                want[k] = 0.5 - b[k];
                let found = after.iter().any(|a| (0..3).all(|i| (a[i] - want[i]).abs() < 1e-6));
                assert!(found, "{piece} on {plane} about {axis}: no {want:?}");
            }
        }
    }
}

/// A face is dragged: the ends of a piece and the straight sides of an
/// outline, which cannot pass one another.
#[test]
fn a_face_of_a_piece_is_stretched() {
    let mut s = Session::default();
    let ty = bench(&mut s)["id"].clone();
    run(&mut s, "component_ref_plane_add", json!({"type": ty, "axis": "z", "at": "0.9", "name": "Top"}));
    let p = |u: f64, v: f64| json!({"u": u, "v": v});
    let block = json!({"type": ty, "kind": "extrusion", "plane": "plan", "start": 0, "end": 0.3,
        "points": [p(1.0, 0.0), p(2.0, 0.0), p(2.0, 1.0), p(1.5, 1.0), p(1.5, 0.5), p(1.0, 0.5)]});
    run(&mut s, "component_piece_add", block);
    run(&mut s, "component_place", json!({"type": ty, "position": [0, 0]}));
    let stretch = |index: u64, axis: &str, from: f64, to: Value| json!({"type": ty, "index": index, "axis": axis, "from": from, "to": to});
    // The end locks to a plane, and follows it.
    run(&mut s, "component_piece_stretch", stretch(1, "z", 0.3, json!("Top")));
    near(corners(&mut s)[1], [1.0, 0.0, 0.0], [2.0, 1.0, 0.9]);
    run(&mut s, "component_ref_plane_set", json!({"type": ty, "name": "Top", "at": "1"}));
    near(corners(&mut s)[1], [1.0, 0.0, 0.0], [2.0, 1.0, 1.0]);
    // The sides of the outline.
    run(&mut s, "component_piece_stretch", stretch(1, "x", 2.0, json!(2.5)));
    run(&mut s, "component_piece_stretch", stretch(1, "y", 0.0, json!(-0.5)));
    near(corners(&mut s)[1], [1.0, -0.5, 0.0], [2.5, 1.0, 1.0]);
    // Not past the corner of the step, nor the other end.
    fails(&mut s, "component_piece_stretch", stretch(1, "x", 2.5, json!(1.5)));
    fails(&mut s, "component_piece_stretch", stretch(1, "x", 1.0, json!(1.7)));
    fails(&mut s, "component_piece_stretch", stretch(1, "z", 0.0, json!(1.2)));
    fails(&mut s, "component_piece_stretch", stretch(1, "z", 0.7, json!(1.2)));
    // A box, whose far side follows the width.
    run(&mut s, "component_piece_stretch", stretch(0, "x", -0.6, json!(-1.0)));
    near(corners(&mut s)[0], [-1.0, -0.2, 0.4], [0.6, 0.2, 0.45]);
    run(&mut s, "component_param_set", json!({"type": ty, "name": "Width", "value": 1.4}));
    near(corners(&mut s)[0], [-1.0, -0.2, 0.4], [0.7, 0.2, 0.45]);
}
