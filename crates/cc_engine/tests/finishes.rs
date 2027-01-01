//! Room finishes catalogue, schemes and room surface assignments.

use cc_core::finish::{MAX_ATTRIBUTES, SurfaceKind};
use cc_core::{Category, Element, ElementId, ElementKind, FinishId, FinishSchemeId, Room, Uid};
use cc_engine::{EngineError, ErrorCode, Session};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> EngineError {
    s.execute(name, args).expect_err(name)
}

fn id(v: &Value) -> u64 {
    v.get("id").and_then(Value::as_u64).or_else(|| v.as_u64()).unwrap()
}

fn add_room(s: &mut Session, name: &str) -> u64 {
    s.doc.edit("add room", |e| {
        let id = ElementId(e.alloc_id());
        let level = e.project().levels.first().map(|l| l.id).unwrap();
        let type_id = e.project().default_type(Category::Room).unwrap();
        let room = Room {
            position: glam::DVec2::new(1.0, 1.0),
            number: format!("R{}", id.0),
            name: name.into(),
            height: 2.8,
            finishes: Default::default(),
            zone: None,
        };
        e.add_element(Element {
            id,
            level,
            type_id,
            mark: String::new(),
            comments: String::new(),
            kind: ElementKind::Room(room),
            uid: Uid::generate(),
            phase_created: Default::default(),
            phase_demolished: None,
            design_option: None,
            paints: Vec::new(),
            side_finishes: Default::default(),
            plugin_data: Default::default(),
            params: Default::default(),
        });
        id.0
    })
}

#[test]
fn catalogue_create_get_set_list_and_validation() {
    let mut s = Session::default();
    run(&mut s, "material_create", json!({"name": "Ceramic Tile"}));
    run(&mut s, "material_create", json!({"name": "Emulsion Paint"}));
    let tile = id(&run(
        &mut s,
        "finish_create",
        json!({
            "name": "Ceramic floor tile",
            "surface": "floor",
            "unit": "square_metre",
            "material": "Ceramic Tile",
            "description": "Glazed ceramic",
            "attributes": [
                {"name": "slip", "value": {"type": "choice", "value": "R10"}, "allowed": ["R9", "R10"]},
                {"name": "size", "value": {"type": "number", "value": 300.0, "unit": "mm"}, "min": 100.0, "max": 600.0}
            ],
            "build_up": {"layers": [
                {"name": "Adhesive", "role": "adhesive", "thickness": 0.006},
                {"name": "Tile", "role": "finish", "thickness": 0.008, "material": "Ceramic Tile"}
            ]}
        }),
    ));
    let paint = id(&run(
        &mut s,
        "finish_create",
        json!({ "name": "Emulsion paint", "surface": "wall", "unit": "square_metre"}),
    ));

    let got = run(&mut s, "finish_get", json!({"finish": tile}));
    assert_eq!(got["name"], "Ceramic floor tile");
    assert_eq!(got["surface"], "floor");
    assert_eq!(got["unit"], "square_metre");
    assert_eq!(got["material"], "Ceramic Tile");
    assert_eq!(got["attributes"].as_array().unwrap().len(), 2);
    assert_eq!(got["build_up"]["layers"].as_array().unwrap().len(), 2);
    assert!(got["build_up"]["id"].as_u64().is_some());
    assert_eq!(got["used_by"], json!({"rooms": [], "schemes": [], "members": []}));

    let list = run(&mut s, "finish_list", json!({}));
    assert_eq!(list["finishes"].as_array().unwrap().len(), 2);
    assert_eq!(list["finishes"][0]["name"], "Ceramic floor tile");
    assert_eq!(list["finishes"][0]["attributes"], 2);
    assert_eq!(list["finishes"][0]["build_up"], true);
    assert_eq!(list["finishes"][1]["name"], "Emulsion paint");

    // Duplicate name (case/space insensitive), empty names and bad attribute values are refused.
    let err =
        fails(&mut s, "finish_create", json!({"name": " ceramic floor tile ", "surface": "wall", "unit": "metre"}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let err = fails(&mut s, "finish_create", json!({"name": "  ", "surface": "wall", "unit": "metre"}));
    assert!(err.message.contains("empty_name"), "{}", err.message);
    let err = fails(
        &mut s,
        "finish_create",
        json!({
            "name": "Bad attribute", "surface": "floor", "unit": "square_metre",
            "attributes": [{"name": "slip", "value": {"type": "choice", "value": "R11"}, "allowed": ["R9"]}]
        }),
    );
    assert!(err.message.contains("R11"), "{}", err.message);
    let err = fails(&mut s, "finish_create", json!({"name": "Bad surface", "surface": "Floor", "unit": "metre"}));
    assert!(err.message.contains("invalid_surface"), "{}", err.message);

    // Set: patch semantics, surface change refused while used, build-up id preserved.
    let old_build = got["build_up"]["id"].as_u64().unwrap();
    run(
        &mut s,
        "finish_set",
        json!({"finish": tile, "name": "Porcelain tile", "description": "",
               "build_up": {"layers": [{"name": "Tile", "role": "finish", "thickness": 0.01, "material": "Ceramic Tile"}]}}),
    );
    let got = run(&mut s, "finish_get", json!({"finish": tile}));
    assert_eq!(got["name"], "Porcelain tile");
    assert_eq!(got["description"], "");
    assert_eq!(got["build_up"]["id"].as_u64().unwrap(), old_build);
    assert_eq!(got["build_up"]["layers"].as_array().unwrap().len(), 1);
    run(&mut s, "finish_set", json!({"finish": paint, "unit": "each", "material": "Emulsion Paint"}));
    let got = run(&mut s, "finish_get", json!({"finish": paint}));
    assert_eq!(got["unit"], "each");
    assert_eq!(got["material"], "Emulsion Paint");
    run(&mut s, "finish_set", json!({"finish": paint, "material": null, "build_up": null}));
    let got = run(&mut s, "finish_get", json!({"finish": paint}));
    assert!(got["material"].is_null());
    assert!(got["build_up"].is_null());

    // Unknown material references (main or a layer) are refused.
    let err = fails(
        &mut s,
        "finish_create",
        json!({ "name": "Bad material", "surface": "floor", "unit": "square_metre", "material": "Nope"}),
    );
    assert_eq!(err.code, ErrorCode::NotFound);
    assert!(err.message.contains("unknown_material"), "{}", err.message);
    let err = fails(
        &mut s,
        "finish_create",
        json!({ "name": "Bad layer", "surface": "floor", "unit": "square_metre",
               "build_up": {"layers": [{"name": "Tile", "material": "Nope"}]}}),
    );
    assert_eq!(err.code, ErrorCode::NotFound);
    assert!(err.message.contains("unknown_material"), "{}", err.message);

    // Referenced materials cannot be deleted; renaming them updates finishes and layers.
    let err = fails(&mut s, "material_delete", json!({"material": "Ceramic Tile"}));
    assert_eq!(err.code, ErrorCode::Rejected);
    assert!(err.message.contains("finishes use this material"), "{}", err.message);
    run(&mut s, "material_rename", json!({"material": "Ceramic Tile", "name": "Porcelain Tile"}));
    let got = run(&mut s, "finish_get", json!({"finish": tile}));
    assert_eq!(got["material"], "Porcelain Tile");
    assert_eq!(got["build_up"]["layers"][0]["material"], "Porcelain Tile");
    let err = fails(&mut s, "material_delete", json!({"material": "Porcelain Tile"}));
    assert_eq!(err.code, ErrorCode::Rejected);
    // A patched layer material is canonicalised and validated too.
    let err = fails(
        &mut s,
        "finish_set",
        json!({"finish": tile, "build_up": {"layers": [{"name": "Tile", "material": "Nope"}]}}),
    );
    assert!(err.message.contains("unknown_material"), "{}", err.message);

    // A base finish is measured in length (internal SI metres, project length units).
    let err = fails(&mut s, "finish_create", json!({"name": "Bad base", "surface": "base", "unit": "square_metre"}));
    assert!(err.message.contains("wrong_unit"), "{}", err.message);
    let base = id(&run(&mut s, "finish_create", json!({"name": "Skirting", "surface": "base", "unit": "metre"})));
    let err = fails(&mut s, "finish_set", json!({"finish": base, "unit": "square_metre"}));
    assert!(err.message.contains("wrong_unit"), "{}", err.message);
    let err = fails(&mut s, "finish_create", json!({"name": "Bad wall", "surface": "wall", "unit": "metre"}));
    assert!(err.message.contains("wrong_unit"), "{}", err.message);
    // Changing the surface alone adjusts the unit to the new surface.
    let finish =
        id(&run(&mut s, "finish_create", json!({"name": "Floor finish", "surface": "floor", "unit": "square_metre"})));
    run(&mut s, "finish_set", json!({"finish": finish, "surface": "base"}));
    assert_eq!(run(&mut s, "finish_get", json!({"finish": finish}))["unit"], "metre");
    run(&mut s, "finish_set", json!({"finish": finish, "surface": "floor"}));
    assert_eq!(run(&mut s, "finish_get", json!({"finish": finish}))["unit"], "square_metre");

    // Custom surface kind is registered.
    run(&mut s, "finish_create", json!({ "name": "Oak worktop", "surface": "worktop", "unit": "square_metre"}));
    assert!(s.project().finish_surfaces.iter().any(|s| s.as_str() == "worktop"));
}

#[test]
fn schemes_and_room_assignments_are_atomic_and_undoable() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({ "name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let skirting = id(&run(&mut s, "finish_create", json!({ "name": "Skirting", "surface": "base", "unit": "metre"})));
    let ceiling =
        id(&run(&mut s, "finish_create", json!({ "name": "Ceiling", "surface": "ceiling", "unit": "square_metre"})));

    // A scheme must match finish surfaces.
    let err = fails(&mut s, "finish_scheme_create", json!({ "name": "Bad", "surfaces": {"floor": paint}}));
    assert!(err.message.contains("wrong_surface"), "{}", err.message);
    let scheme = id(&run(
        &mut s,
        "finish_scheme_create",
        json!({ "name": "Standard", "surfaces": {"floor": tile, "wall": paint, "ceiling": ceiling, "base": skirting}}),
    ));
    let list = run(&mut s, "finish_scheme_list", json!({}));
    assert_eq!(list["schemes"][0]["surfaces"]["floor"]["name"], "Tile");
    let err = fails(&mut s, "finish_scheme_create", json!({"name": " standard ", "surfaces": {"floor": tile}}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let other = id(&run(&mut s, "finish_scheme_create", json!({"name": "Other", "surfaces": {"floor": tile}})));
    let err = fails(&mut s, "finish_scheme_set", json!({"scheme": other, "name": "STANDARD"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    assert_eq!(list["schemes"][0]["rooms"], 0);

    let r1 = add_room(&mut s, "Living");
    let r2 = add_room(&mut s, "Kitchen");

    let depth = s.doc.undo_depth();
    run(&mut s, "room_finish_set", json!({"rooms": [r1, r2], "scheme": scheme}));
    assert_eq!(s.doc.undo_depth(), depth + 1);

    let get = run(&mut s, "element_get", json!({"id": r1}));
    assert_eq!(get["derived"]["finishes"]["scheme"]["id"], scheme);
    assert_eq!(get["derived"]["finishes"]["surfaces"]["floor"]["finish"]["id"], tile);
    assert_eq!(get["derived"]["finishes"]["surfaces"]["floor"]["source"], "scheme");

    // Multi-room undo restores both rooms in one step.
    let depth = s.doc.undo_depth();
    run(&mut s, "room_finish_clear", json!({"rooms": [r1, r2]}));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    run(&mut s, "undo", json!({}));
    assert_eq!(
        run(&mut s, "element_get", json!({"id": r2}))["derived"]["finishes"]["surfaces"]["floor"]["finish"]["id"],
        tile
    );
    let err = fails(&mut s, "room_finish_set", json!({"rooms": [r1], "surface": "floor", "finish": paint}));
    assert!(err.message.contains("wrong_surface"), "{}", err.message);
}

#[test]
fn finish_assignment_override_scheme_delete_and_clear() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let vinyl =
        id(&run(&mut s, "finish_create", json!({ "name": "Vinyl", "surface": "floor", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({ "name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let scheme = id(&run(
        &mut s,
        "finish_scheme_create",
        json!({ "name": "Standard", "surfaces": {"floor": tile, "wall": paint}}),
    ));
    let r1 = add_room(&mut s, "Living");
    let r2 = add_room(&mut s, "Kitchen");
    run(&mut s, "room_finish_set", json!({"rooms": [r1, r2], "scheme": scheme}));
    run(&mut s, "room_finish_set", json!({"rooms": [r1], "surface": "floor", "finish": vinyl}));

    let f1 = run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"].clone();
    assert_eq!(f1["surfaces"]["floor"]["finish"]["id"], vinyl);
    assert_eq!(f1["surfaces"]["floor"]["source"], "override");
    assert_eq!(f1["surfaces"]["wall"]["source"], "scheme");
    let f2 = run(&mut s, "element_get", json!({"id": r2}))["derived"]["finishes"].clone();
    assert_eq!(f2["surfaces"]["floor"]["finish"]["id"], tile);

    // Clearing the override returns to the scheme value.
    run(&mut s, "room_finish_clear", json!({"rooms": [r1], "surface": "floor"}));
    let f1 = run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"].clone();
    assert_eq!(f1["surfaces"]["floor"]["finish"]["id"], tile);
    assert_eq!(f1["surfaces"]["floor"]["source"], "scheme");

    // Deleting a scheme materialises finishes into rooms, keeping overrides.
    run(&mut s, "room_finish_set", json!({"rooms": [r1], "surface": "floor", "finish": vinyl}));
    let deleted = run(&mut s, "finish_scheme_delete", json!({"scheme": scheme}));
    assert_eq!(deleted["detached"].as_array().unwrap().len(), 2);
    let f1 = run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"].clone();
    assert!(f1["scheme"].is_null());
    assert_eq!(f1["surfaces"]["floor"]["finish"]["id"], vinyl);
    assert_eq!(f1["surfaces"]["wall"]["finish"]["id"], paint);
    assert_eq!(f1["surfaces"]["wall"]["source"], "assigned");

    // In-use finish deletion is refused and names users; replacement reassigns atomically.
    let err = fails(&mut s, "finish_delete", json!({"finish": paint}));
    assert_eq!(err.code, ErrorCode::Rejected);
    assert!(err.message.contains("in_use"), "{}", err.message);
    let olive =
        id(&run(&mut s, "finish_create", json!({ "name": "Olive paint", "surface": "wall", "unit": "square_metre"})));
    let replaced = run(&mut s, "finish_delete", json!({"finish": paint, "replace_with": olive}));
    assert_eq!(replaced["replaced_with"], olive);
    let f1 = run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"].clone();
    assert_eq!(f1["surfaces"]["wall"]["finish"]["id"], olive);
    // Wrong-surface replacement is refused.
    let err = fails(&mut s, "finish_delete", json!({"finish": olive, "replace_with": tile}));
    assert!(err.message.contains("wrong_surface"), "{}", err.message);

    // Multi-room clear and undo restore all rooms in one step.
    let depth = s.doc.undo_depth();
    run(&mut s, "room_finish_clear", json!({"rooms": [r1, r2]}));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    assert!(
        run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"]["surfaces"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    run(&mut s, "undo", json!({}));
    assert_eq!(
        run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"]["surfaces"]["floor"]["finish"]["id"],
        vinyl
    );

    // Non-room ids are refused atomically.
    let err = fails(&mut s, "room_finish_set", json!({"rooms": [r1, 999999], "surface": "floor", "finish": tile}));
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(
        run(&mut s, "element_get", json!({"id": r1}))["derived"]["finishes"]["surfaces"]["floor"]["finish"]["id"],
        vinyl
    );
}

#[test]
fn persistence_round_trip_and_repair() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let r = add_room(&mut s, "Room");
    run(&mut s, "room_finish_set", json!({"rooms": [r], "surface": "floor", "finish": tile}));
    run(&mut s, "finish_measurement_set", json!({"opening_threshold": 0.5, "area_basis": "gross"}));
    let text = cc_core::to_ron(s.project()).unwrap();
    assert!(text.contains("finish_types"));
    let back = cc_core::from_ron(&text).unwrap();
    assert_eq!(back.finish_types.len(), 1);
    assert_eq!(back.finish_measurement.opening_threshold, 0.5);
    assert_eq!(back.finish_measurement.area_basis.code(), "gross");
    let room = back.elements.get(&ElementId(r)).unwrap();
    let ElementKind::Room(room) = &room.kind else { panic!("room") };
    assert_eq!(room.finishes.resolved(&back, &cc_core::finish::SurfaceKind::floor()).map(|(f, _)| f.0), Some(tile));
}

/// A 4 x 3 m walled room on the first level, 2.8 m high; returns the room
/// and the ids of its south, east, north and west walls.
fn boxed_room(s: &mut Session) -> (u64, [u64; 4]) {
    let south = id(&run(s, "wall_create", json!({"start": [0, 0], "end": [4, 0], "height": 3.0})));
    let east = id(&run(s, "wall_create", json!({"start": [4, 0], "end": [4, 3], "height": 3.0})));
    let north = id(&run(s, "wall_create", json!({"start": [4, 3], "end": [0, 3], "height": 3.0})));
    let west = id(&run(s, "wall_create", json!({"start": [0, 3], "end": [0, 0], "height": 3.0})));
    let room = id(&run(s, "room_create", json!({"point": [2.0, 1.5], "height": 2.8, "name": "Room"})));
    (room, [south, east, north, west])
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} != {b}");
}

#[test]
fn derived_quantities_measurement_schedule_and_index() {
    cc_engine::i18n::set_language(cc_engine::i18n::Language::En);
    let mut s = Session::default();
    let (room, [south, ..]) = boxed_room(&mut s);
    let door = id(&run(&mut s, "door_create", json!({"wall": south, "offset": 1.0})));
    let (door_w, door_h) = {
        let p = s.project();
        let e = p.element(cc_core::ElementId(door)).unwrap();
        p.element_type(e.type_id).unwrap().opening_size().unwrap()
    };

    // Finishes with different units, and a scheme assigned to the room.
    let tile = id(&run(
        &mut s,
        "finish_create",
        json!({ "name": "Tile", "description": "Ceramic tile", "surface": "floor", "unit": "square_metre"}),
    ));
    let ceiling =
        id(&run(&mut s, "finish_create", json!({ "name": "Gypsum", "surface": "ceiling", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({ "name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let skirting = id(&run(&mut s, "finish_create", json!({ "name": "Skirting", "surface": "base", "unit": "metre"})));
    let scheme = id(&run(
        &mut s,
        "finish_scheme_create",
        json!({ "name": "Standard", "surfaces": {"floor": tile, "ceiling": ceiling, "wall": paint, "base": skirting}}),
    ));
    run(&mut s, "room_finish_set", json!({"rooms": [room], "scheme": scheme}));

    // Net room geometry as built.
    let boundary = {
        let geom = s.geometry();
        geom.rooms.get(&cc_core::ElementId(room)).cloned().unwrap()
    };
    let net_area = cc_geom::polygon::area(&boundary);
    let perimeter = cc_geom::polygon::perimeter(&boundary);
    let height = 2.8;
    let wall_net = perimeter * height - door_w * door_h.min(height);
    let base_net = perimeter - door_w;

    // Measurement convention defaults: net, all openings deducted, doors deducted from base.
    let m = run(&mut s, "finish_measurement_get", json!({}));
    assert_eq!(m["area_basis"], "net");
    assert_eq!(m["opening_threshold"], 0.0);
    assert!(m.get("base_height").is_none() && m.get("wet_area_height").is_none(), "{m}");

    let index = run(&mut s, "finish_index", json!({}));
    let total_of = |name: &str| {
        index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == name).unwrap()["total"].as_f64().unwrap()
    };
    close(total_of("Tile"), net_area, "floor");
    close(total_of("Gypsum"), net_area, "ceiling");
    close(total_of("Paint"), wall_net, "wall");
    close(total_of("Skirting"), base_net, "base");
    let t1 = index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == "Tile").unwrap();
    assert_eq!(t1["rooms"][0]["room"], room);
    assert_eq!(t1["rooms"][0]["surface"], "floor");

    // The room schedule shows finish names, quantified cells and the basis note.
    let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "room"})));
    run(
        &mut s,
        "schedule_set",
        json!({"view": view, "fields": [
            "Number", "FloorFinishName", "WallFinishName", "CeilingFinishName", "BaseFinishName",
            "FloorFinishArea", "WallFinishArea", "CeilingFinishArea", "BaseFinishLength"
        ]}),
    );
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert!(table["note"].as_str().unwrap().contains("area basis net"), "{table}");
    let cells: Vec<String> =
        table["rows"][0]["cells"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_string()).collect();
    assert_eq!(&cells[1..5], &["Tile", "Paint", "Gypsum", "Skirting"]);
    assert_eq!(cells[5], cc_views::format::area(net_area));
    assert_eq!(cells[6], cc_views::format::area(wall_net));
    assert_eq!(cells[7], cc_views::format::area(net_area));
    assert_eq!(cells[8], cc_views::format::meters(base_net));
    // Base length follows the project's length unit (feet and inches here).
    run(&mut s, "units_set", json!({"preset": "imperial"}));
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    let cells: Vec<String> =
        table["rows"][0]["cells"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_string()).collect();
    let base = cc_views::format::length_with(&s.project().units, cc_views::format::current().1, base_net);
    assert_eq!(cells[8], base);
    assert!(base.contains('\''), "{base}");
    run(&mut s, "units_set", json!({"preset": "metric"}));
    // Grouping by the wall finish gives a footer subtotal equal to the measured wall area.
    run(
        &mut s,
        "schedule_set",
        json!({"view": view, "sorting": [{"field": "WallFinishName", "header": true, "footer": true}], "totals": true}),
    );
    let grouped = run(&mut s, "schedule_table", json!({"view": view}));
    let footer = grouped["rows"].as_array().unwrap().iter().find(|r| r["footer"] == json!(true)).unwrap();
    assert_eq!(footer["cells"][6], cc_views::format::area(wall_net));

    // Raising the opening threshold above the door stops its deduction.
    run(&mut s, "finish_measurement_set", json!({"opening_threshold": 100.0}));
    let index = run(&mut s, "finish_index", json!({}));
    let wall_total =
        index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == "Paint").unwrap()["total"].as_f64().unwrap();
    close(wall_total, perimeter * height, "wall without deductions");
    // Gross area basis enlarges floor and ceiling.
    run(&mut s, "finish_measurement_set", json!({"area_basis": "gross", "opening_threshold": 0.0}));
    let index = run(&mut s, "finish_index", json!({}));
    let floor_total =
        index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == "Tile").unwrap()["total"].as_f64().unwrap();
    assert!(floor_total > net_area + 1e-6, "{floor_total} <= {net_area}");
    // Assignment changes do not change quantities of other surfaces; measurement edits undo atomically.
    let depth = s.doc.undo_depth();
    run(&mut s, "finish_measurement_set", json!({"deduct_doors_from_base": false}));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "finish_measurement_get", json!({}))["deduct_doors_from_base"], true);

    // The schedule note follows the project's area unit and decimals.
    run(&mut s, "units_set", json!({"values": {"area": {"unit": "SquareFoot", "decimals": 3}}}));
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    let note = table["note"].as_str().unwrap().to_string();
    let area = cc_views::format::area_with(&s.project().units, cc_views::format::current().1, 0.0);
    assert!(area.ends_with("ft²"), "{area}");
    assert!(note.contains(&format!("openings over {area} deducted from walls")), "{note}");
}

#[test]
fn measurement_validation_and_unmeasured_room() {
    let mut s = Session::default();
    assert!(
        fails(&mut s, "finish_measurement_set", json!({"opening_threshold": -1.0}))
            .message
            .contains("invalid_measurement")
    );
    assert!(fails(&mut s, "finish_measurement_set", json!({"base_height": 0.1})).message.contains("base_height"));
    assert!(
        fails(&mut s, "finish_measurement_set", json!({"wet_area_height": 2.4})).message.contains("wet_area_height")
    );

    // A room without a boundary is unmeasured (no quantity, never zero).
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let room = add_room(&mut s, "Open");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "surface": "floor", "finish": tile}));
    let index = run(&mut s, "finish_index", json!({}));
    let t1 = &index["finishes"][0];
    assert!(t1["total"].is_null(), "{t1}");
    assert_eq!(t1["rooms"][0]["unmeasured"], true);
    assert!(t1["rooms"][0]["quantity"].is_null());
    let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "room"})));
    run(&mut s, "schedule_set", json!({"view": view, "fields": ["Number", "FloorFinishName", "FloorFinishArea"]}));
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    let row = table["rows"].as_array().unwrap().iter().find(|r| r["cells"][1] == "Tile").unwrap();
    assert_eq!(row["cells"][2], "");
}

#[test]
fn finish_set_with_the_same_surface_edits_a_finish_in_use() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let room = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "surface": "floor", "finish": tile}));
    // A full definition sent by the editor keeps the surface: editing other fields succeeds.
    run(
        &mut s,
        "finish_set",
        json!({
            "finish": tile,
            "name": "Floor tile",
            "description": "Polished porcelain",
            "surface": "floor",
            "unit": "square_metre",
            "material": null,
            "attributes": [],
            "build_up": null,
        }),
    );
    let got = run(&mut s, "finish_get", json!({"finish": tile}));
    assert_eq!(got["name"], "Floor tile");
    assert_eq!(got["description"], "Polished porcelain");
    assert_eq!(got["surface"], "floor");
    // Changing the surface kind while used is still refused.
    let depth = s.doc.undo_depth();
    let err = fails(&mut s, "finish_set", json!({"finish": tile, "surface": "wall"}));
    assert_eq!(err.code, ErrorCode::Rejected);
    assert!(err.message.contains("cannot change its surface kind"), "{}", err.message);
    assert_eq!(s.doc.undo_depth(), depth);
}

#[test]
fn finish_names_default_and_duplicates_copy() {
    let mut s = Session::default();

    // New finishes and schemes default to localized unique names.
    let first = id(&run(&mut s, "finish_create", json!({"surface": "floor", "unit": "square_metre"})));
    let second = id(&run(&mut s, "finish_create", json!({"surface": "floor", "unit": "square_metre"})));
    let default_finish = cc_engine::i18n::tr("finish-new-name");
    assert_eq!(run(&mut s, "finish_get", json!({"finish": first}))["name"], default_finish);
    assert_eq!(run(&mut s, "finish_get", json!({"finish": second}))["name"], format!("{default_finish} 2"));
    let err = fails(&mut s, "finish_create", json!({"name": "  ", "surface": "floor", "unit": "square_metre"}));
    assert!(err.message.contains("empty_name"), "{}", err.message);
    let scheme1 = id(&run(&mut s, "finish_scheme_create", json!({"surfaces": {"floor": first}})));
    let scheme2 = id(&run(&mut s, "finish_scheme_create", json!({"surfaces": {"floor": second}})));
    let default_scheme = cc_engine::i18n::tr("finish-scheme-new-name");
    let schemes = run(&mut s, "finish_scheme_list", json!({}));
    let scheme_name = |id: u64| {
        schemes["schemes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == json!(id))
            .and_then(|s| s["name"].as_str())
            .unwrap_or_default()
            .to_string()
    };
    assert_eq!(scheme_name(scheme1), default_scheme);
    assert_eq!(scheme_name(scheme2), format!("{default_scheme} 2"));

    // Duplicating a finish copies its fields and gets new ids.
    run(&mut s, "material_create", json!({"name": "Porcelain"}));
    let src = id(&run(
        &mut s,
        "finish_create",
        json!({
            "name": "Tile",
            "description": "Glazed",
            "surface": "floor",
            "unit": "square_metre",
            "material": "Porcelain",
            "attributes": [{"name": "slip", "value": {"type": "choice", "value": "R10"}, "allowed": ["R9", "R10"]}],
            "build_up": {"layers": [{"name": "Tile", "role": "finish", "thickness": 0.008, "material": "Porcelain"}]}
        }),
    ));
    let src_get = run(&mut s, "finish_get", json!({"finish": src}));
    let depth = s.doc.undo_depth();
    let dup = id(&run(&mut s, "finish_duplicate", json!({"finish": src})));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let dup_get = run(&mut s, "finish_get", json!({"finish": dup}));
    assert_ne!(dup, src);
    assert_eq!(dup_get["name"], "Tile 2");
    assert_eq!(dup_get["description"], src_get["description"]);
    assert_eq!(dup_get["surface"], src_get["surface"]);
    assert_eq!(dup_get["unit"], src_get["unit"]);
    assert_eq!(dup_get["material"], src_get["material"]);
    assert_eq!(dup_get["attributes"], src_get["attributes"]);
    assert_eq!(dup_get["build_up"]["layers"], src_get["build_up"]["layers"]);
    assert_ne!(dup_get["build_up"]["id"], src_get["build_up"]["id"]);
    assert_ne!(dup_get["uid"], src_get["uid"]);
    let dup2 = id(&run(&mut s, "finish_duplicate", json!({"finish": src})));
    assert_eq!(run(&mut s, "finish_get", json!({"finish": dup2}))["name"], "Tile 3");
    let named = id(&run(&mut s, "finish_duplicate", json!({"finish": src, "name": "Stone"})));
    assert_eq!(run(&mut s, "finish_get", json!({"finish": named}))["name"], "Stone");
    let err = fails(&mut s, "finish_duplicate", json!({"finish": src, "name": "tile"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    // A duplicate is one undo step.
    run(&mut s, "undo", json!({}));
    assert!(
        !run(&mut s, "finish_list", json!({}))["finishes"].as_array().unwrap().iter().any(|f| f["id"] == json!(named))
    );

    // Duplicating a scheme copies its surfaces under a unique name.
    let scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": "Standard", "surfaces": {"floor": src}})));
    let depth = s.doc.undo_depth();
    let scheme_dup = id(&run(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme})));
    assert_eq!(s.doc.undo_depth(), depth + 1);
    let list = run(&mut s, "finish_scheme_list", json!({}));
    let copied = list["schemes"].as_array().unwrap().iter().find(|x| x["id"] == json!(scheme_dup)).unwrap();
    assert_eq!(copied["name"], "Standard 2");
    assert_eq!(copied["surfaces"]["floor"]["id"], src);
    assert_ne!(
        copied["uid"],
        list["schemes"].as_array().unwrap().iter().find(|x| x["id"] == json!(scheme)).unwrap()["uid"]
    );
    let scheme_dup2 = id(&run(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme})));
    let list = run(&mut s, "finish_scheme_list", json!({}));
    assert_eq!(
        list["schemes"].as_array().unwrap().iter().find(|x| x["id"] == json!(scheme_dup2)).unwrap()["name"],
        "Standard 3"
    );
    let scheme_named = id(&run(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme, "name": "Warm"})));
    let list = run(&mut s, "finish_scheme_list", json!({}));
    assert_eq!(
        list["schemes"].as_array().unwrap().iter().find(|x| x["id"] == json!(scheme_named)).unwrap()["name"],
        "Warm"
    );
    let err = fails(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme, "name": "STANDARD"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let err = fails(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme, "name": ""}));
    assert!(err.message.contains("empty_name"), "{}", err.message);
}

#[test]
fn generic_element_patches_cannot_change_room_finishes() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({"name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": "Standard", "surfaces": {"floor": tile}})));
    let room = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "scheme": scheme}));

    let expected = run(&mut s, "element_get", json!({"id": room}))["derived"]["finishes"].clone();
    assert_eq!(expected["surfaces"]["floor"]["finish"]["id"], tile);
    assert_eq!(expected["scheme"]["id"], scheme);

    let depth = s.doc.undo_depth();
    // A wrong-surface finish would have been accepted if `finishes` were merged unchecked.
    let err = fails(&mut s, "element_set", json!({"id": room, "params": {"finishes": {"surfaces": {"floor": paint}}}}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert!(err.message.contains("invalid_patch"), "{}", err.message);
    assert!(err.message.contains("room_finish_set"), "{}", err.message);
    assert_eq!(s.doc.undo_depth(), depth);
    assert_eq!(run(&mut s, "element_get", json!({"id": room}))["derived"]["finishes"], expected);

    // Missing schemes and explicit null are refused the same way.
    let err = fails(&mut s, "element_set", json!({"id": room, "params": {"finishes": {"scheme": 999999}}}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert_eq!(s.doc.undo_depth(), depth);
    let err = fails(&mut s, "element_set", json!({"id": room, "params": {"finishes": null}}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert_eq!(s.doc.undo_depth(), depth);
    assert_eq!(run(&mut s, "element_get", json!({"id": room}))["derived"]["finishes"], expected);

    // `elements_set` shares the same check.
    let err =
        fails(&mut s, "elements_set", json!({"ids": [room], "params": {"finishes": {"surfaces": {"floor": paint}}}}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert!(err.message.contains("room_finish_set"), "{}", err.message);
    assert_eq!(s.doc.undo_depth(), depth);
    assert_eq!(run(&mut s, "element_get", json!({"id": room}))["derived"]["finishes"], expected);

    // Other room parameters still patch normally and preserve the assignments.
    run(&mut s, "element_set", json!({"id": room, "params": {"name": "Lounge"}}));
    let got = run(&mut s, "element_get", json!({"id": room}));
    assert_eq!(got["params"]["name"], "Lounge");
    assert_eq!(got["derived"]["finishes"], expected);
}

#[test]
fn pasting_rooms_drops_missing_and_mismatched_finishes() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({"name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let scheme = id(&run(
        &mut s,
        "finish_scheme_create",
        json!({"name": "Standard", "surfaces": {"floor": tile, "wall": paint}}),
    ));
    let room = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "scheme": scheme}));
    let exported = run(&mut s, "elements_export", json!({"ids": [room]}));

    // A set from another project or an edited set can hold a missing scheme and a wrong-surface finish.
    let mut set: Vec<Element> = serde_json::from_value(exported["elements"].clone()).unwrap();
    let ElementKind::Room(r) = &mut set[0].kind else { panic!("room") };
    r.finishes.scheme = Some(FinishSchemeId(999_999));
    r.finishes.surfaces.insert(SurfaceKind::floor(), FinishId(paint));
    r.finishes.surfaces.insert(SurfaceKind::wall(), FinishId(paint));
    let pasted =
        run(&mut s, "elements_paste", json!({"elements": serde_json::to_value(set).unwrap(), "delta": [5.0, 0.0]}));
    let pasted = pasted["created"][0].as_u64().unwrap();
    let got = run(&mut s, "element_get", json!({"id": pasted}))["derived"]["finishes"].clone();
    assert!(got["scheme"].is_null(), "{got}");
    assert!(got["surfaces"]["floor"].is_null(), "{got}");
    assert_eq!(got["surfaces"]["wall"]["finish"]["id"], paint);
    assert_eq!(got["surfaces"]["wall"]["source"], "assigned");
    assert_eq!(s.project().repairs_needed(), 0);

    // A copied set taken before finish_delete keeps the old finish id; it is dropped on paste.
    let old =
        id(&run(&mut s, "finish_create", json!({"name": "Old floor", "surface": "floor", "unit": "square_metre"})));
    let old_room = add_room(&mut s, "Old room");
    run(&mut s, "room_finish_set", json!({"rooms": [old_room], "surface": "floor", "finish": old}));
    let old_set = run(&mut s, "elements_export", json!({"ids": [old_room]}));
    let replacement =
        id(&run(&mut s, "finish_create", json!({"name": "New floor", "surface": "floor", "unit": "square_metre"})));
    run(&mut s, "finish_delete", json!({"finish": old, "replace_with": replacement}));
    let pasted = run(&mut s, "elements_paste", json!({"elements": old_set["elements"], "delta": [0.0, 5.0]}));
    let pasted = pasted["created"][0].as_u64().unwrap();
    let got = run(&mut s, "element_get", json!({"id": pasted}))["derived"]["finishes"].clone();
    assert!(got["surfaces"]["floor"].is_null(), "{got}");
    assert_eq!(s.project().repairs_needed(), 0);

    // Pasting into another project drops references that do not exist there.
    let mut source = Session::default();
    let src_tile =
        id(&run(&mut source, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let src_room = add_room(&mut source, "Living");
    run(&mut source, "room_finish_set", json!({"rooms": [src_room], "surface": "floor", "finish": src_tile}));
    let exported = run(&mut source, "elements_export", json!({"ids": [src_room]}));
    let mut target = Session::default();
    let pasted = run(&mut target, "elements_paste", json!({"elements": exported["elements"], "delta": [0.0, 0.0]}));
    let pasted = pasted["created"][0].as_u64().unwrap();
    let got = run(&mut target, "element_get", json!({"id": pasted}))["derived"]["finishes"].clone();
    assert!(got["scheme"].is_null(), "{got}");
    assert!(got["surfaces"]["floor"].is_null(), "{got}");
    assert_eq!(target.project().repairs_needed(), 0);
}

#[test]
fn pasting_rooms_keeps_valid_finishes_and_registers_custom_surfaces() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let vinyl = id(&run(&mut s, "finish_create", json!({"name": "Vinyl", "surface": "floor", "unit": "square_metre"})));
    let paint = id(&run(&mut s, "finish_create", json!({"name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let scheme = id(&run(
        &mut s,
        "finish_scheme_create",
        json!({"name": "Standard", "surfaces": {"floor": tile, "wall": paint}}),
    ));
    let room = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "scheme": scheme}));
    run(&mut s, "room_finish_set", json!({"rooms": [room], "surface": "floor", "finish": vinyl}));
    let before = run(&mut s, "element_get", json!({"id": room}))["derived"]["finishes"].clone();
    let exported = run(&mut s, "elements_export", json!({"ids": [room]}));
    let pasted = run(&mut s, "elements_paste", json!({"elements": exported["elements"], "delta": [5.0, 0.0]}));
    let pasted = pasted["created"][0].as_u64().unwrap();
    let after = run(&mut s, "element_get", json!({"id": pasted}))["derived"]["finishes"].clone();
    assert_eq!(after, before);
    assert_eq!(s.project().repairs_needed(), 0);

    // A valid custom surface assignment re-registers its surface kind in the target project.
    let oak = id(&run(&mut s, "finish_create", json!({"name": "Oak", "surface": "worktop", "unit": "square_metre"})));
    let kitchen = add_room(&mut s, "Kitchen");
    run(&mut s, "room_finish_set", json!({"rooms": [kitchen], "surface": "worktop", "finish": oak}));
    let exported = run(&mut s, "elements_export", json!({"ids": [kitchen]}));
    let worktop = SurfaceKind::parse("worktop").unwrap();
    s.doc.edit("clear custom surface", |e| {
        e.finish_surfaces_mut().remove(&worktop);
    });
    assert!(!s.project().finish_surfaces.contains(&worktop));
    let pasted = run(&mut s, "elements_paste", json!({"elements": exported["elements"], "delta": [0.0, 5.0]}));
    let pasted = pasted["created"][0].as_u64().unwrap();
    let got = run(&mut s, "element_get", json!({"id": pasted}))["derived"]["finishes"].clone();
    assert_eq!(got["surfaces"]["worktop"]["finish"]["id"], oak);
    assert!(s.project().finish_surfaces.contains(&worktop));
}

#[test]
fn unicode_case_duplicate_names_match_repair() {
    let mut s = Session::default();
    let tile =
        id(&run(&mut s, "finish_create", json!({"name": "Área seca", "surface": "floor", "unit": "square_metre"})));
    let err = fails(&mut s, "finish_create", json!({"name": "ÁREA SECA", "surface": "floor", "unit": "square_metre"}));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let err = fails(&mut s, "finish_create", json!({"name": " ÁREA SECA ", "surface": "wall", "unit": "square_metre"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let other = id(&run(&mut s, "finish_create", json!({"name": "Parede", "surface": "wall", "unit": "square_metre"})));
    let err = fails(&mut s, "finish_set", json!({"finish": other, "name": "área seca"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let err = fails(&mut s, "finish_duplicate", json!({"finish": tile, "name": "ÁREA SECA"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let auto = id(&run(&mut s, "finish_duplicate", json!({"finish": tile})));
    assert_eq!(run(&mut s, "finish_get", json!({"finish": auto}))["name"], "Área seca 2");

    let scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": "Área seca", "surfaces": {"floor": tile}})));
    let err = fails(&mut s, "finish_scheme_create", json!({"name": "ÁREA SECA", "surfaces": {"floor": tile}}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let other_scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": "Outro", "surfaces": {"floor": tile}})));
    let err = fails(&mut s, "finish_scheme_set", json!({"scheme": other_scheme, "name": "área seca"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let err = fails(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme, "name": "ÁREA SECA"}));
    assert!(err.message.contains("duplicate_name"), "{}", err.message);
    let auto_scheme = id(&run(&mut s, "finish_scheme_duplicate", json!({"scheme": scheme})));
    let list = run(&mut s, "finish_scheme_list", json!({}));
    let copied = list["schemes"].as_array().unwrap().iter().find(|x| x["id"] == json!(auto_scheme)).unwrap();
    assert_eq!(copied["name"], "Área seca 2");
    assert_eq!(s.project().repairs_needed(), 0);
}

#[test]
fn choice_allowed_values_are_capped() {
    let allowed = |n: usize| (0..n).map(|i| json!(format!("v{i}"))).collect::<Vec<_>>();
    let args = |n: usize| {
        json!({
            "name": format!("Choice {n}"),
            "surface": "floor",
            "unit": "square_metre",
            "attributes": [{"name": "slip", "value": {"type": "choice", "value": "v0"}, "allowed": allowed(n)}],
        })
    };
    let mut s = Session::default();
    let ok = id(&run(&mut s, "finish_create", args(MAX_ATTRIBUTES)));
    let got = run(&mut s, "finish_get", json!({"finish": ok}));
    assert_eq!(got["attributes"][0]["allowed"].as_array().unwrap().len(), MAX_ATTRIBUTES);
    let err = fails(&mut s, "finish_create", args(MAX_ATTRIBUTES + 1));
    assert_eq!(err.code, ErrorCode::InvalidArguments);
    assert!(err.message.contains("at most"), "{}", err.message);
    assert_eq!(run(&mut s, "finish_list", json!({}))["finishes"].as_array().unwrap().len(), 1);
    assert_eq!(s.project().repairs_needed(), 0);
}

#[test]
fn typed_finish_set_keeps_omitted_fields() {
    use cc_engine::commands::finishes::FinishSet;
    let mut s = Session::default();
    run(&mut s, "material_create", json!({"name": "Ceramic Tile"}));
    let tile = id(&run(
        &mut s,
        "finish_create",
        json!({
            "name": "Tile", "surface": "floor", "unit": "square_metre", "material": "Ceramic Tile",
            "build_up": {"layers": [{"name": "Adhesive", "thickness": 0.005}]},
        }),
    ));
    let set = |name: Option<&str>| FinishSet {
        finish: tile,
        name: name.map(Into::into),
        description: None,
        surface: None,
        unit: None,
        material: None,
        attributes: None,
        build_up: None,
    };
    // A typed command is run through JSON: omitted fields must not become `null`, which clears them.
    s.run(set(Some("Porcelain"))).unwrap();
    let def = s.project().finish_by_id(FinishId(tile)).unwrap();
    assert_eq!(def.name, "Porcelain");
    assert_eq!(def.material.as_deref(), Some("Ceramic Tile"));
    assert!(def.build_up.is_some());
    s.run(FinishSet { material: Some(None), build_up: Some(None), ..set(None) }).unwrap();
    let def = s.project().finish_by_id(FinishId(tile)).unwrap();
    assert!(def.material.is_none() && def.build_up.is_none());
}

#[test]
fn deleting_a_finish_in_use_names_its_rooms_and_schemes() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    run(&mut s, "finish_scheme_create", json!({"name": "Standard", "surfaces": {"floor": tile}}));
    let room = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [room], "surface": "floor", "finish": tile}));
    let err = fails(&mut s, "finish_delete", json!({"finish": tile}));
    assert!(err.message.contains("in_use"), "{}", err.message);
    assert!(err.message.contains("Living"), "{}", err.message);
    assert!(err.message.contains("Standard"), "{}", err.message);
    // A long list is cut.
    let rooms: Vec<u64> = (0..30).map(|i| add_room(&mut s, &format!("Office {i}"))).collect();
    run(&mut s, "room_finish_set", json!({"rooms": rooms, "surface": "floor", "finish": tile}));
    let err = fails(&mut s, "finish_delete", json!({"finish": tile}));
    assert!(err.message.contains("21 more"), "{}", err.message);
}

#[test]
fn pasting_rooms_into_another_project_follows_finish_uids() {
    // Two unrelated projects give the same ids to different finishes and schemes.
    let project = |finish: &str| {
        let mut s = Session::default();
        let floor =
            id(&run(&mut s, "finish_create", json!({"name": finish, "surface": "floor", "unit": "square_metre"})));
        let scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": finish, "surfaces": {"floor": floor}})));
        (s, floor, scheme)
    };
    let (mut source, tile, tiled) = project("Tile");
    let (mut target, carpet, carpeted) = project("Carpet");
    assert_eq!((tile, tiled), (carpet, carpeted));
    let direct = add_room(&mut source, "Direct");
    let follows = add_room(&mut source, "Follows");
    run(&mut source, "room_finish_set", json!({"rooms": [direct], "surface": "floor", "finish": tile}));
    run(&mut source, "room_finish_set", json!({"rooms": [follows], "scheme": tiled}));
    let set = run(&mut source, "elements_export", json!({"ids": [direct, follows]}))["elements"].clone();
    let paste = |s: &mut Session| -> Vec<Value> {
        let created = run(s, "elements_paste", json!({"elements": set}))["created"].clone();
        let created = created.as_array().unwrap().clone();
        created.iter().map(|id| run(s, "element_get", json!({"id": id}))["derived"]["finishes"].clone()).collect()
    };
    let got = paste(&mut target);
    assert_eq!(got.len(), 2);
    for finishes in got {
        assert!(finishes["scheme"].is_null(), "{finishes}");
        assert!(finishes["surfaces"]["floor"].is_null(), "{finishes}");
    }

    // The same finish and scheme (by uid) under other ids are found.
    let mut def = source.project().finish_by_id(FinishId(tile)).unwrap().clone();
    let mut scheme = source.project().finish_scheme_by_id(FinishSchemeId(tiled)).unwrap().clone();
    let (new_tile, new_tiled) = target.doc.edit("import", |e| {
        def.id = FinishId(e.alloc_id());
        scheme.id = FinishSchemeId(e.alloc_id());
        scheme.surfaces.insert(SurfaceKind::floor(), def.id);
        let ids = (def.id.0, scheme.id.0);
        e.finish_types_mut().insert(def.id, def.clone());
        e.finish_schemes_mut().insert(scheme.id, scheme.clone());
        ids
    });
    let got = paste(&mut target);
    assert_eq!(got[0]["surfaces"]["floor"]["finish"]["id"], new_tile);
    assert_eq!(got[1]["scheme"]["id"], new_tiled);
    assert_eq!(target.project().repairs_needed(), 0);
}

#[test]
fn scheme_errors_name_the_problem() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({"name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let scheme = id(&run(&mut s, "finish_scheme_create", json!({"name": "Standard", "surfaces": {"floor": tile}})));
    let err = fails(&mut s, "finish_scheme_set", json!({"scheme": scheme, "surfaces": {}}));
    assert!(err.message.contains("invalid_scheme"), "{}", err.message);
    let err = fails(&mut s, "finish_scheme_set", json!({"scheme": scheme, "surfaces": {"wall": tile}}));
    assert!(err.message.contains("wrong_surface"), "{}", err.message);
}

#[test]
fn finish_measurement_note_is_localized_in_tables_csv_and_drawings() {
    use cc_engine::i18n::{Language, finish_measurement_note, set_language};
    let mut s = Session::default();
    let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "room"})));
    run(&mut s, "schedule_set", json!({"view": view, "fields": ["Number", "FloorFinishName"]}));
    run(
        &mut s,
        "finish_measurement_set",
        json!({
            "area_basis": "gross",
            "opening_threshold": 0.5,
            "deduct_openings_from_walls": true,
            "deduct_doors_from_base": false,
        }),
    );
    run(&mut s, "units_set", json!({"values": {"area": {"unit": "SquareFoot", "decimals": 3}}}));

    set_language(Language::En);
    let comma = cc_views::format::current().1;
    let expected = finish_measurement_note(&s.project().finish_measurement, &s.project().units, comma);
    assert_eq!(
        expected,
        "Finish quantities: area basis gross; openings over 5.382 ft² deducted from walls; no door deductions from base"
    );
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert_eq!(table["note"], expected);

    set_language(Language::PtBr);
    let comma = cc_views::format::current().1;
    let expected_pt = finish_measurement_note(&s.project().finish_measurement, &s.project().units, comma);
    assert!(expected_pt.contains("base de área bruta"), "{expected_pt}");
    assert!(expected_pt.contains("vãos acima de 5,382 ft² descontados das paredes"), "{expected_pt}");
    assert!(expected_pt.contains("sem desconto de portas do rodapé"), "{expected_pt}");
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert_eq!(table["note"], expected_pt);

    // CSV export writes the localized note line.
    let path = std::env::temp_dir().join(format!("ccad-finishes-note-{}.csv", std::process::id()));
    run(&mut s, "schedule_export_csv", json!({"view": view, "path": path}));
    let csv = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert!(csv.contains(&expected_pt), "{csv}");

    // Drawn schedules (views, sheets and exports) draw the localized note too.
    let drawing = s.drawing(cc_core::ViewId(view)).expect("schedule drawing");
    let texts: Vec<&str> = drawing
        .prims
        .iter()
        .filter_map(|p| match p {
            cc_views::Prim::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&expected_pt.as_str()), "{texts:?}");
    set_language(Language::En);

    // With base door deductions on, the note states them and keeps the threshold on walls only.
    run(&mut s, "finish_measurement_set", json!({"deduct_doors_from_base": true}));
    let comma = cc_views::format::current().1;
    let expected = finish_measurement_note(&s.project().finish_measurement, &s.project().units, comma);
    assert_eq!(
        expected,
        "Finish quantities: area basis gross; openings over 5.382 ft² deducted from walls; floor-level doors deducted from base"
    );
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert_eq!(table["note"], expected);

    set_language(Language::PtBr);
    let comma = cc_views::format::current().1;
    let expected_pt = finish_measurement_note(&s.project().finish_measurement, &s.project().units, comma);
    assert!(expected_pt.contains("vãos acima de 5,382 ft² descontados das paredes"), "{expected_pt}");
    assert!(expected_pt.contains("portas no nível do piso descontadas do rodapé"), "{expected_pt}");
    let table = run(&mut s, "schedule_table", json!({"view": view}));
    assert_eq!(table["note"], expected_pt);
    set_language(Language::En);
}

/// The total of the finish named `name` in `finish_index`.
fn index_total(s: &mut Session, name: &str) -> Option<f64> {
    let index = run(s, "finish_index", json!({}));
    let finish = index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == name).cloned().unwrap();
    finish["total"].as_f64()
}

/// Paint on the walls and skirting on the base of `room`.
fn paint_and_skirting(s: &mut Session, room: u64) {
    let paint = id(&run(s, "finish_create", json!({ "name": "Paint", "surface": "wall", "unit": "square_metre"})));
    let skirting = id(&run(s, "finish_create", json!({ "name": "Skirting", "surface": "base", "unit": "metre"})));
    run(s, "room_finish_set", json!({"rooms": [room], "surface": "wall", "finish": paint}));
    run(s, "room_finish_set", json!({"rooms": [room], "surface": "base", "finish": skirting}));
}

#[test]
fn separation_lines_carry_no_wall_or_base_finish() {
    let mut s = Session::default();
    // Three walls, and a separation line closing the west side.
    for (a, b) in [([0, 0], [4, 0]), ([4, 0], [4, 3]), ([4, 3], [0, 3])] {
        run(&mut s, "wall_create", json!({"start": a, "end": b, "height": 3.0}));
    }
    run(&mut s, "room_separator_create", json!({"start": [0.0, 3.0], "end": [0.0, 0.0]}));
    let room = id(&run(&mut s, "room_create", json!({"point": [2.0, 1.5], "height": 2.8, "name": "Room"})));
    paint_and_skirting(&mut s, room);
    let boundary = s.geometry().rooms.get(&ElementId(room)).cloned().unwrap();
    let perimeter = cc_geom::polygon::perimeter(&boundary);
    // The open side is the boundary's run along x = 0.
    let open: f64 = (0..boundary.len())
        .map(|i| (boundary[i], boundary[(i + 1) % boundary.len()]))
        .filter(|(a, b)| a.x.abs() < 1e-6 && b.x.abs() < 1e-6)
        .map(|(a, b)| a.distance(b))
        .sum();
    assert!(open > 2.0, "{open}");
    close(index_total(&mut s, "Paint").unwrap(), (perimeter - open) * 2.8, "wall");
    close(index_total(&mut s, "Skirting").unwrap(), perimeter - open, "base");
}

#[test]
fn openings_demolished_by_the_room_phase_are_not_deducted() {
    let mut s = Session::default();
    let (room, [south, ..]) = boxed_room(&mut s);
    paint_and_skirting(&mut s, room);
    let door = id(&run(&mut s, "door_create", json!({"wall": south, "offset": 1.0})));
    let perimeter = cc_geom::polygon::perimeter(s.geometry().rooms.get(&ElementId(room)).unwrap());
    assert!(index_total(&mut s, "Skirting").unwrap() < perimeter - 0.5);
    // The door is gone by the end of the room's phase.
    let phase = id(&run(&mut s, "phases_list", json!({}))[1]);
    run(&mut s, "elements_demolish", json!({"ids": [door], "phase": phase}));
    close(index_total(&mut s, "Paint").unwrap(), perimeter * 2.8, "wall");
    close(index_total(&mut s, "Skirting").unwrap(), perimeter, "base");
}

#[test]
fn openings_before_or_after_the_room_phase_are_not_deducted() {
    let mut s = Session::default();
    let existing = id(&run(&mut s, "phases_list", json!({}))[0]);
    let (room, [south, ..]) = boxed_room(&mut s);
    paint_and_skirting(&mut s, room);
    let perimeter = cc_geom::polygon::perimeter(s.geometry().rooms.get(&ElementId(room)).unwrap());
    let door = id(&run(&mut s, "door_create", json!({"wall": south, "offset": 1.0})));
    assert!(index_total(&mut s, "Skirting").unwrap() < perimeter - 0.5, "standing door deducts");

    // A door built and demolished in the existing phase is gone before the room's (new) phase.
    run(&mut s, "elements_phase_set", json!({"ids": [south, door], "created": existing}));
    run(&mut s, "elements_demolish", json!({"ids": [door], "phase": existing}));
    close(index_total(&mut s, "Paint").unwrap(), perimeter * 2.8, "wall ignores earlier door");
    close(index_total(&mut s, "Skirting").unwrap(), perimeter, "base ignores earlier door");

    // A door built in a later phase does not exist yet in the room's phase.
    let later = id(&run(&mut s, "phase_create", json!({"name": "Later"})));
    let future_door = id(&run(&mut s, "door_create", json!({"wall": south, "offset": 2.0})));
    run(&mut s, "elements_phase_set", json!({"ids": [future_door], "created": later}));
    close(index_total(&mut s, "Paint").unwrap(), perimeter * 2.8, "wall ignores future door");
    close(index_total(&mut s, "Skirting").unwrap(), perimeter, "base ignores future door");
}

#[test]
fn the_opening_threshold_does_not_spare_doors_in_the_base() {
    let mut s = Session::default();
    let (room, [south, ..]) = boxed_room(&mut s);
    paint_and_skirting(&mut s, room);
    let door = id(&run(&mut s, "door_create", json!({"wall": south, "offset": 1.0})));
    let door_w = {
        let p = s.project();
        let e = p.element(ElementId(door)).unwrap();
        p.element_type(e.type_id).unwrap().opening_size().unwrap().0
    };
    let perimeter = cc_geom::polygon::perimeter(s.geometry().rooms.get(&ElementId(room)).unwrap());
    run(&mut s, "finish_measurement_set", json!({"opening_threshold": 100.0}));
    close(index_total(&mut s, "Paint").unwrap(), perimeter * 2.8, "wall keeps the small door");
    close(index_total(&mut s, "Skirting").unwrap(), perimeter - door_w, "base still stops at the door");
}

#[test]
fn finish_index_counts_custom_surfaces_without_calling_them_unmeasured() {
    let mut s = Session::default();
    let (room, _) = boxed_room(&mut s);
    let sink = id(&run(&mut s, "finish_create", json!({"name": "Sink", "surface": "worktop", "unit": "each"})));
    run(&mut s, "room_finish_set", json!({"rooms": [room], "surface": "worktop", "finish": sink}));
    let index = run(&mut s, "finish_index", json!({}));
    let finish = &index["finishes"][0];
    assert_eq!(finish["total"], 1.0, "{finish}");
    assert_eq!(finish["rooms"][0]["unmeasured"], false, "{finish}");
    assert_eq!(finish["unmeasured"], 0, "{finish}");
}

#[test]
fn finish_index_treats_non_finite_quantities_as_unmeasured() {
    let mut s = Session::default();
    let (room, _) = boxed_room(&mut s);
    paint_and_skirting(&mut s, room);
    // A huge finite height overflows the wall area to infinity (hostile-file case).
    s.doc.edit("overflowing room height", |e| {
        if let Some(ElementKind::Room(room)) = e.element_mut(ElementId(room)).map(|el| &mut el.kind) {
            room.height = f64::MAX;
        }
    });
    let index = run(&mut s, "finish_index", json!({}));
    let paint = index["finishes"].as_array().unwrap().iter().find(|f| f["name"] == "Paint").unwrap();
    let usage = &paint["rooms"][0];
    assert!(usage["quantity"].is_null(), "{paint}");
    assert_eq!(usage["unmeasured"], true, "{paint}");
    assert!(paint["total"].is_null(), "{paint}");
    assert_eq!(paint["unmeasured"], 1, "{paint}");
}

#[test]
fn a_scheme_needs_a_surface() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let err = fails(&mut s, "finish_scheme_create", json!({ "name": "Empty", "surfaces": {}}));
    assert!(err.message.contains("invalid_scheme"), "{}", err.message);
    let scheme = id(&run(&mut s, "finish_scheme_create", json!({ "name": "Standard", "surfaces": {"floor": tile}})));
    let err = fails(&mut s, "finish_scheme_set", json!({"scheme": scheme, "surfaces": {}}));
    assert!(err.message.contains("invalid_scheme"), "{}", err.message);
    let listed = run(&mut s, "finish_scheme_list", json!({}));
    assert_eq!(listed["schemes"].as_array().unwrap().len(), 1);
    assert_eq!(listed["schemes"][0]["surfaces"]["floor"]["name"], "Tile");
}

#[test]
fn finish_replacement_updates_schemes_and_following_rooms() {
    let mut s = Session::default();
    let tile = id(&run(&mut s, "finish_create", json!({ "name": "Tile", "surface": "floor", "unit": "square_metre"})));
    let vinyl =
        id(&run(&mut s, "finish_create", json!({ "name": "Vinyl", "surface": "floor", "unit": "square_metre"})));
    let scheme = id(&run(&mut s, "finish_scheme_create", json!({ "name": "Standard", "surfaces": {"floor": tile}})));
    let r = add_room(&mut s, "Living");
    run(&mut s, "room_finish_set", json!({"rooms": [r], "scheme": scheme}));
    let replaced = run(&mut s, "finish_delete", json!({"finish": tile, "replace_with": vinyl}));
    assert_eq!(replaced["replaced_with"], vinyl);
    let list = run(&mut s, "finish_scheme_list", json!({}));
    assert_eq!(list["schemes"][0]["surfaces"]["floor"]["id"], vinyl);
    let get = run(&mut s, "element_get", json!({"id": r}));
    assert_eq!(get["derived"]["finishes"]["surfaces"]["floor"]["finish"]["id"], vinyl);
    assert_eq!(get["derived"]["finishes"]["surfaces"]["floor"]["source"], "scheme");
}

#[test]
fn room_finishing_schedule_template_lists_finish_fields() {
    let mut s = Session::default();
    let out = run(&mut s, "room_finishing_schedule_create", json!({}));
    let view = id(&out);
    let view = cc_core::ViewId(view);
    let v = s.project().view(view).unwrap();
    assert_eq!(v.name, cc_engine::i18n::tr("default-room-finishing-schedule-name"));
    let cc_core::ViewKind::Schedule { category, def } = &v.kind else { panic!("a schedule") };
    assert_eq!(*category, Category::Room);
    assert_eq!(
        def.fields,
        vec![
            cc_core::ScheduleField::Number,
            cc_core::ScheduleField::Name,
            cc_core::ScheduleField::Level,
            cc_core::ScheduleField::FloorFinishName,
            cc_core::ScheduleField::FloorFinishArea,
            cc_core::ScheduleField::WallFinishName,
            cc_core::ScheduleField::WallFinishArea,
            cc_core::ScheduleField::CeilingFinishName,
            cc_core::ScheduleField::CeilingFinishArea,
            cc_core::ScheduleField::BaseFinishName,
            cc_core::ScheduleField::BaseFinishLength,
        ]
    );
    let get = run(&mut s, "schedule_get", json!({"view": view.0}));
    assert_eq!(get["fields"][3], "FloorFinishName");
    assert_eq!(get["fields"][10], "BaseFinishLength");
    let named = run(&mut s, "room_finishing_schedule_create", json!({"name": "Finishes"}));
    let Some(cc_core::ViewKind::Schedule { category, def }) =
        s.project().view(cc_core::ViewId(id(&named))).map(|v| &v.kind)
    else {
        panic!("a schedule");
    };
    assert_eq!(*category, Category::Room);
    assert_eq!(def.fields.len(), 11);
}
