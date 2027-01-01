//! Walls of another composition in earlier phases (issue #780).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, ElementTypeId, PhaseId, ViewId};
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// The issue's renovation: 120 mm block, plastered outside in the second
/// phase and on both sides in the third.
struct Renovation {
    s: Session,
    phases: [u64; 3],
    /// Block alone, plaster and block, plaster on both sides.
    types: [u64; 3],
    /// A plan of each phase.
    plans: [u64; 3],
    wall: u64,
    door: u64,
}

fn renovation() -> Renovation {
    let mut s = Session::default();
    let source = s.project().types_of(cc_core::Category::Wall).next().unwrap().id.0;
    let material = s.project().materials[0].name.clone();
    let layer = |t: f64, f: &str| json!({"material": material, "thickness": t, "function": f});
    let (plaster, block) = (layer(0.015, "Finish"), layer(0.12, "Structure"));
    let layers = [vec![block.clone()], vec![plaster.clone(), block.clone()], vec![plaster.clone(), block, plaster]];
    let types = [0, 1, 2].map(|i| {
        let t = id(&run(&mut s, "type_duplicate", json!({"type": source, "name": format!("Assembly {i}")})));
        run(&mut s, "type_set", json!({"type": t, "params": {"layers": layers[i]}}));
        t
    });
    let list = run(&mut s, "phases_list", json!({}));
    let last = id(&run(&mut s, "phase_create", json!({"name": "Last"})));
    let phases = [id(&list[0]), id(&list[1]), last];
    let plan = id(&run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]);
    let plans = phases.map(|ph| {
        let v = id(&run(&mut s, "view_duplicate", json!({"view": plan})));
        run(&mut s, "view_set", json!({"view": v, "phase": ph}));
        v
    });
    run(&mut s, "phase_creation_set", json!({"phase": phases[0]}));
    let wall = id(&run(&mut s, "wall_create", json!({"start": [50.0, 50.0], "end": [54.0, 50.0], "type": types[0]})));
    let door = id(&run(&mut s, "door_create", json!({"wall": wall, "offset": 2.0})));
    for i in [1, 2] {
        run(&mut s, "wall_composition_set", json!({"walls": [wall], "phase": phases[i], "type": types[i]}));
    }
    Renovation { s, phases, types, plans, wall, door }
}

/// How far the wall runs across its line in a view: its interior and
/// exterior faces, and the number of its layers.
fn faces(s: &mut Session, view: u64, wall: u64) -> (f64, f64, usize) {
    let g = &s.view_geometry(ViewId(view)).walls[&ElementId(wall)];
    let y = |f: fn(f64, f64) -> f64, from: f64| g.footprint().iter().map(|p| p.y - 50.0).fold(from, f);
    (y(f64::min, f64::INFINITY), y(f64::max, f64::NEG_INFINITY), g.layers.len())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn each_phase_shows_its_composition_and_the_core_stays() {
    let Renovation { mut s, plans, wall, types, door, phases } = renovation();
    for (i, (low, high, layers)) in [(-0.06, 0.06, 1), (-0.06, 0.075, 2), (-0.075, 0.075, 3)].into_iter().enumerate() {
        let (a, b, n) = faces(&mut s, plans[i], wall);
        assert!(near(a, low) && near(b, high) && n == layers, "phase {i}: {a} {b} {n}");
        let g = s.view_geometry(ViewId(plans[i]));
        assert_eq!(g.walls[&ElementId(wall)].openings.len(), 1, "the door is in the wall in every phase");
        assert!(!s.drawing(ViewId(plans[i])).unwrap().prims.is_empty());
    }
    // The same wall, of its last type; `element_get` tells its history.
    let e = s.project().element(ElementId(wall)).unwrap();
    assert_eq!(e.type_id, ElementTypeId(types[2]));
    let got = run(&mut s, "element_get", json!({"id": wall}))["derived"]["compositions"].clone();
    let list: Vec<(Option<u64>, u64)> = got
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["phase"]["id"].as_u64(), c["type"]["id"].as_u64().unwrap()))
        .collect();
    assert_eq!(list, [(None, types[0]), (Some(phases[1]), types[1]), (Some(phases[2]), types[2])]);
    assert!(s.project().element(ElementId(door)).is_some());
    // Saved and read back.
    let text = cc_core::to_ron(s.project()).unwrap();
    assert_eq!(&cc_core::from_ron(&text).unwrap(), s.project());
    // A flipped wall turns whole: its core stays in every phase.
    run(&mut s, "wall_flip", json!({"walls": [wall]}));
    let (a, b, _) = faces(&mut s, plans[1], wall);
    assert!(near(a, -0.075) && near(b, 0.06), "{a} {b}");
}

#[test]
fn schedules_and_rooms_take_the_composition_of_their_phase() {
    let Renovation { mut s, phases, wall, .. } = renovation();
    let mut volumes = Vec::new();
    for (i, ph) in phases.iter().enumerate() {
        let view = id(&run(&mut s, "view_create", json!({"kind": "schedule", "category": "wall"})));
        run(&mut s, "view_set", json!({"view": view, "phase": ph}));
        run(&mut s, "schedule_set", json!({"view": view, "fields": ["Type", "Volume"]}));
        let table = run(&mut s, "schedule_table", json!({"view": view}));
        let cells = table["rows"].as_array().unwrap().iter().map(|r| r["cells"].clone());
        let row =
            cells.into_iter().find(|c| c[0] == json!(format!("Assembly {i}"))).unwrap_or_else(|| panic!("{table}"));
        volumes.push(row[1].as_str().unwrap().to_string());
    }
    volumes.dedup();
    assert_eq!(volumes.len(), 3, "{volumes:?}");

    // A box of walls plastered inside later: a room of the first phase
    // keeps the area it had.
    let Renovation { mut s, phases, types, .. } = renovation();
    let pts = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let walls: Vec<u64> = (0..4)
        .map(|i| id(&run(&mut s, "wall_create", json!({"start": pts[i], "end": pts[(i + 1) % 4], "type": types[0]}))))
        .collect();
    let old = id(&run(&mut s, "room_create", json!({"point": [1.0, 1.0]})));
    run(&mut s, "wall_composition_set", json!({"walls": walls, "phase": phases[1], "type": types[2]}));
    run(&mut s, "elements_demolish", json!({"ids": [old], "phase": phases[1]}));
    run(&mut s, "phase_creation_set", json!({"phase": phases[1]}));
    let new = id(&run(&mut s, "room_create", json!({"point": [1.0, 1.0]})));
    let area = |s: &mut Session, r: u64| run(s, "element_get", json!({"id": r}))["derived"]["area"].as_f64().unwrap();
    assert!((area(&mut s, old) - 3.88 * 2.88).abs() < 1e-6);
    assert!((area(&mut s, new) - 3.85 * 2.85).abs() < 1e-6);
    assert!(s.project().element(ElementId(wall)).is_some());
}

#[test]
fn changes_are_edited_taken_back_and_refused() {
    let Renovation { mut s, phases, types, plans, wall, .. } = renovation();
    // The type of an earlier phase is in use.
    assert!(s.execute("type_delete", json!({"type": types[0]})).is_err());
    // Before the wall is built, in no phase, of no wall type, by a raw patch.
    for bad in [
        json!({"walls": [wall], "phase": phases[0], "type": types[1]}),
        json!({"walls": [wall], "phase": 999_999, "type": types[1]}),
        json!({"walls": [wall], "phase": phases[1], "type": 999_999}),
        json!({"walls": [wall]}),
        json!({"walls": [], "phase": phases[1], "type": types[1]}),
    ] {
        assert!(s.execute("wall_composition_set", bad.clone()).is_err(), "{bad}");
    }
    assert!(s.execute("element_set", json!({"id": wall, "params": {"past_types": []}})).is_err());

    // The one it was built with changes; the change of a phase is taken back.
    run(&mut s, "wall_composition_set", json!({"walls": [wall], "type": types[2]}));
    assert_eq!(faces(&mut s, plans[0], wall).2, 3);
    run(&mut s, "undo", json!({}));
    run(&mut s, "wall_composition_set", json!({"walls": [wall], "phase": phases[1]}));
    assert_eq!(faces(&mut s, plans[1], wall).2, 1);
    assert_eq!(faces(&mut s, plans[2], wall).2, 3);
    assert!(s.execute("wall_composition_set", json!({"walls": [wall], "phase": phases[1]})).is_err());
    run(&mut s, "undo", json!({}));

    // A phase that changes walls is in use; merged into the next, its change
    // gives way to none: the wall goes from the first type to the last.
    assert!(s.execute("phase_delete", json!({"phase": phases[1]})).is_err());
    run(&mut s, "phase_delete", json!({"phase": phases[1], "merge_into": phases[2]}));
    let w = s.project().element(ElementId(wall)).unwrap().as_wall().unwrap();
    let past: Vec<(PhaseId, ElementTypeId)> = w.past_types.iter().map(|p| (p.until, p.type_id)).collect();
    assert_eq!(past, [(PhaseId(phases[2]), ElementTypeId(types[0]))]);
    // Built in the last phase, it never was of another type.
    run(&mut s, "elements_phase_set", json!({"ids": [wall], "created": phases[2]}));
    assert!(s.project().element(ElementId(wall)).unwrap().as_wall().unwrap().past_types.is_empty());
}

#[test]
fn a_file_with_a_bad_history_is_repaired() {
    let Renovation { s, wall, phases, types, .. } = renovation();
    let mut p = s.project().clone();
    let Some(cc_core::ElementKind::Wall(w)) = p.elements.get_mut(&ElementId(wall)).map(|e| &mut e.kind) else {
        panic!("a wall")
    };
    w.past_types.reverse();
    let past = |until: u64, type_id: u64| cc_core::wall_history::PastType {
        until: PhaseId(until),
        type_id: ElementTypeId(type_id),
    };
    w.past_types.push(past(999_999, types[0]));
    w.past_types.push(past(phases[1], 999_999));
    let (read, repairs) = cc_core::from_ron_with_repairs(&cc_core::to_ron(&p).unwrap()).unwrap();
    assert!(repairs > 0);
    assert_eq!(&read, s.project());
}
