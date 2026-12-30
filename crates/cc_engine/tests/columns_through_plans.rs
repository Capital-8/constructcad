//! Issue 573: a column whose base is below a plan's level and whose top is
//! above its cut plane passes through the plan and is drawn cut there, with
//! its tag, as in the plan of its own level. Columns of other levels that
//! stand wholly above the cut are not drawn, and those that end at the level
//! only in structural plans (issue 799).

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap()
}

/// The ids `elements_list` gives for `view`.
fn listed(s: &mut Session, view: u64) -> Vec<u64> {
    let list = run(s, "elements_list", json!({"view": view}));
    list.as_array().unwrap().iter().map(id).collect()
}

/// The cut fills and the lines of `style` of `element` in `view`, and its texts.
fn drawn(s: &mut Session, view: u64, element: u64, style: LineStyle) -> (usize, usize, usize) {
    let d = s.drawing(cc_core::ViewId(view)).unwrap();
    let of = |e: &Option<cc_core::ElementId>| e.is_some_and(|e| e.0 == element);
    let fills = d.prims.iter().filter(|p| matches!(p, Prim::Fill { cut: true, element, .. } if of(element))).count();
    let lines =
        d.prims.iter().filter(|p| matches!(p, Prim::Line { style: st, element, .. } if *st == style && of(element)));
    let texts = d.prims.iter().filter(|p| matches!(p, Prim::Text { element, .. } if of(element))).count();
    (fills, lines.count(), texts)
}

#[test]
fn a_column_through_a_plans_level_is_drawn_cut_with_its_tag() {
    let mut s = Session::default();
    run(&mut s, "level_create", json!({"elevation": 6.0, "name": "L2"}));
    // Térreo 0.00 to L2 6.00: through Pavimento 1 (3.00, cut at 4.20).
    let through = id(&run(&mut s, "column_create", json!({"position": [0, 0], "level": "Térreo", "top_level": "L2"})));
    run(&mut s, "element_set", json!({"id": through, "mark": "P1"}));
    // Térreo to Pavimento 1: ends at the plan's level.
    let below = id(&run(&mut s, "column_create", json!({"position": [5, 0], "level": "Térreo"})));
    // Térreo to 0.50 over Pavimento 1: above the level, below the cut.
    let stub = id(&run(
        &mut s,
        "column_create",
        json!({"position": [10, 0], "level": "Térreo", "top_level": "Pavimento 1", "top_offset": 0.5}),
    ));
    // L2 and up: wholly above the cut.
    let above = id(&run(&mut s, "column_create", json!({"position": [15, 0], "level": "L2", "height": 3.0})));

    for kind in ["floor_plan", "structural_plan"] {
        let plan = id(&run(&mut s, "view_create", json!({"kind": kind, "level": "Pavimento 1"})));
        let shown = listed(&mut s, plan);
        assert!(shown.contains(&through), "{kind}: the column through the level is listed: {shown:?}");
        // Only a structural plan shows what ends at its level (issue 799).
        let ends = kind == "structural_plan";
        assert_eq!(shown.contains(&below), ends, "{kind}: a column ending at the level: {shown:?}");
        assert!(!shown.contains(&above), "{kind}: a column above the cut is not: {shown:?}");
        assert!(shown.contains(&stub), "{kind}: a column reaching between the level and the cut is: {shown:?}");

        let (fills, cut, _) = drawn(&mut s, plan, through, LineStyle::Cut);
        assert!(fills > 0 && cut >= 4, "{kind}: drawn cut and hatched ({fills} fills, {cut} cut lines)");
        let (fills, cut, _) = drawn(&mut s, plan, stub, LineStyle::Cut);
        let (_, seen, _) = drawn(&mut s, plan, stub, LineStyle::Projection);
        assert_eq!((fills, cut), (0, 0), "{kind}: the stub is not cut");
        assert!(seen >= 4, "{kind}: the stub is seen below the cut");
    }

    // The structural plan tags it, once; the Térreo plan still does.
    let plan = id(&run(&mut s, "view_create", json!({"kind": "structural_plan", "level": "Pavimento 1"})));
    let (_, _, texts) = drawn(&mut s, plan, through, LineStyle::Cut);
    assert!(texts >= 1, "the column through the level is tagged");
    let ground = id(&run(&mut s, "view_create", json!({"kind": "structural_plan", "level": "Térreo"})));
    let (fills, _, ground_texts) = drawn(&mut s, ground, through, LineStyle::Cut);
    assert!(fills > 0);
    assert_eq!(texts, ground_texts, "the same tag in both plans");
    assert!(listed(&mut s, ground).contains(&through));
}

/// Issue #753: a ceiling plan draws the columns its cut plane goes through,
/// cut as in the floor plan, and none that stop below it or start above.
#[test]
fn a_ceiling_plan_draws_the_columns_it_cuts() {
    let mut s = Session::default();
    let cut = id(&run(&mut s, "column_create", json!({"position": [0, 0], "level": "Térreo", "height": 3.0})));
    let stub = id(&run(
        &mut s,
        "column_create",
        json!({"position": [5, 0], "level": "Térreo", "top_level": "Pavimento 1", "top_offset": -2.0}),
    ));
    let ceiling = id(&run(&mut s, "view_create", json!({"kind": "ceiling_plan", "level": "Térreo"})));
    run(&mut s, "view_set", json!({"view": ceiling, "params": {"cut_height": 2.25}}));
    let floor = id(&run(&mut s, "view_create", json!({"kind": "floor_plan", "level": "Térreo"})));
    let (fills, lines, _) = drawn(&mut s, ceiling, cut, LineStyle::Cut);
    assert!(fills > 0 && lines >= 4, "{fills} fills, {lines} lines");
    let (floor_fills, floor_lines, _) = drawn(&mut s, floor, cut, LineStyle::Cut);
    assert_eq!((fills, lines), (floor_fills, floor_lines));
    let d = s.drawing(cc_core::ViewId(ceiling)).unwrap();
    let shown: Vec<_> = d.prims.iter().filter(|p| p.element().is_some_and(|e| e.0 == stub)).collect();
    assert!(shown.is_empty(), "a stub under the cut plane: {shown:?}");
    run(&mut s, "view_graphics_set", json!({"view": ceiling, "category": "column", "visible": false}));
    assert_eq!(drawn(&mut s, ceiling, cut, LineStyle::Cut).0, 0);
}

/// Issue 799: a structural plan shows the columns that end at its level, in
/// projection and tagged, but not those another goes on from; and any plan
/// shows the piles of other levels that pass through it.
#[test]
fn a_structural_plan_shows_the_columns_that_end_at_its_level_and_piles_passing_it() {
    let mut s = Session::default();
    run(&mut s, "level_create", json!({"elevation": 6.0, "name": "L2"}));
    run(&mut s, "level_create", json!({"elevation": -3.0, "name": "Under"}));
    let column = |s: &mut Session, x: f64, level: &str, top: &str| {
        id(&run(s, "column_create", json!({"position": [x, 0], "level": level, "top_level": top})))
    };
    let ending = column(&mut s, 0.0, "Térreo", "Pavimento 1");
    let lower = column(&mut s, 5.0, "Térreo", "Pavimento 1");
    let upper = column(&mut s, 5.0, "Pavimento 1", "L2");
    let pile =
        id(&run(&mut s, "pile_create", json!({"position": [8, 0], "level": "Térreo", "cut_off": -0.4, "length": 5.0})));

    let plan =
        |s: &mut Session, kind: &str, level: &str| id(&run(s, "view_create", json!({"kind": kind, "level": level})));
    let first = plan(&mut s, "structural_plan", "Pavimento 1");
    let shown = listed(&mut s, first);
    assert!(shown.contains(&ending) && shown.contains(&upper) && !shown.contains(&lower), "{shown:?}");
    let (fills, seen, texts) = drawn(&mut s, first, ending, LineStyle::Projection);
    assert_eq!(fills, 0, "not cut");
    assert!(seen >= 4 && texts >= 1, "{seen} lines, {texts} texts");
    let roof = plan(&mut s, "structural_plan", "L2");
    let shown = listed(&mut s, roof);
    assert!(shown.contains(&upper) && !shown.contains(&lower) && !shown.contains(&ending), "{shown:?}");
    // A floor plan keeps them out, unless its cut plane is lowered into them.
    let floor = plan(&mut s, "floor_plan", "Pavimento 1");
    assert!(!listed(&mut s, floor).contains(&ending));
    run(&mut s, "view_set", json!({"view": floor, "params": {"cut_height": -0.05}}));
    assert!(drawn(&mut s, floor, ending, LineStyle::Cut).0 > 0);

    let under = plan(&mut s, "structural_plan", "Under");
    assert!(drawn(&mut s, under, pile, LineStyle::Cut).1 >= 4, "the pile through the level is cut");
    assert!(!listed(&mut s, first).contains(&pile), "and is not in the plans above it");
}
