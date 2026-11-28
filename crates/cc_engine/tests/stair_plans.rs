//! Stairs and ramps in the plans of the levels they rise to (issue #549):
//! the plan of the level a stair arrives at sees it below its cut plane,
//! through the opening in its floor, as the plan of the level it starts on
//! sees its foot.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ElementId, ElementKind, ViewId, ViewKind};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// The level ids, from the lowest up.
fn levels(s: &mut Session) -> Vec<u64> {
    let levels = run(s, "levels_list", json!({}));
    levels.as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap()).collect()
}

/// The (architectural) floor plan of `level`.
fn plan_of(s: &Session, level: u64) -> ViewId {
    let plan = s.project().views.values().find(|v| match v.kind {
        ViewKind::FloorPlan { level: l, structural, mep, .. } => l.0 == level && !structural && mep.is_none(),
        _ => false,
    });
    plan.unwrap_or_else(|| panic!("no floor plan of level {level}")).id
}

/// The styles of the lines of `element` in the floor plan of `level`.
fn lines(s: &mut Session, level: u64, element: u64) -> Vec<LineStyle> {
    let d = s.drawing(plan_of(s, level)).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { style, element: Some(e), .. } if e.0 == element => Some(*style),
            _ => None,
        })
        .collect()
}

fn count(lines: &[LineStyle], style: LineStyle) -> usize {
    lines.iter().filter(|s| **s == style).count()
}

/// How many edges the treads and landings of stair `element` have in plan.
fn step_edges(s: &Session, element: u64) -> usize {
    let p = s.project();
    let el = p.element(ElementId(element)).unwrap();
    let ElementKind::Stair(st) = &el.kind else { panic!("{element} is not a stair") };
    let g = cc_geom::stair_geom(p, el, st).unwrap();
    g.steps.iter().map(|st| st.outline.len()).sum()
}

#[test]
fn stairs_show_in_the_plan_of_the_level_they_rise_to() {
    let mut s = Session::default();
    let all = levels(&mut s);
    assert!(all.len() >= 2, "the template has an upper level");
    let (ground, upper) = (all[0], all[1]);
    // A third level, which the stairs from the ground floor do not reach.
    let roof = id(&run(&mut s, "level_create", json!({"name": "Roof", "above": upper})));

    // The U-shaped stair of the issue (three flights round two landings),
    // and a straight one, from the ground floor up to the level above.
    let three = json!({"start": [0, 0], "direction": 0, "shape": "three_flight", "level": ground});
    let three = id(&run(&mut s, "stair_create", three));
    let straight = id(&run(&mut s, "stair_create", json!({"start": [10, 0], "direction": 90, "level": ground})));
    for stair in [three, straight] {
        // The ground floor plan sees its foot, and dashed beyond the cut, the rest.
        let below = lines(&mut s, ground, stair);
        assert!(count(&below, LineStyle::Projection) > 0, "{stair}: {below:?}");
        assert!(count(&below, LineStyle::Hidden) > 0, "{stair}: {below:?}");
        // The plan of the level it arrives at sees every tread and landing below
        // its cut plane, nothing beyond it, and the arrow of the walking line.
        let above = lines(&mut s, upper, stair);
        assert!(count(&above, LineStyle::Projection) >= step_edges(&s, stair), "{stair}: {above:?}");
        assert_eq!(count(&above, LineStyle::Hidden), 0, "{stair}: {above:?}");
        assert!(count(&above, LineStyle::Annotation) > 0, "{stair}: {above:?}");
        // The plan of the level above that one does not: the stair is under its floor.
        assert!(lines(&mut s, roof, stair).is_empty(), "{stair}");
    }

    // The railings along a stair go with it.
    let railings = run(&mut s, "stair_railings_add", json!({"id": three}));
    for railing in railings["ids"].as_array().unwrap().iter().map(|r| r.as_u64().unwrap()) {
        assert!(count(&lines(&mut s, upper, railing), LineStyle::Projection) > 0, "{railing}");
        assert!(lines(&mut s, roof, railing).is_empty(), "{railing}");
    }

    // A ramp up to the level above as well.
    let ramp = id(&run(&mut s, "ramp_create", json!({"start": [20, 0], "direction": 90, "level": ground})));
    let above = lines(&mut s, upper, ramp);
    assert!(count(&above, LineStyle::Projection) > 0, "{above:?}");
    assert_eq!(count(&above, LineStyle::Hidden), 0, "{above:?}");

    // A stair through the level, up to the roof: below the cut plane in
    // projection, dashed beyond it, as on the floor it starts on.
    let through = json!({"start": [30, 0], "direction": 90, "level": ground, "top_level": roof});
    let through = id(&run(&mut s, "stair_create", through));
    let middle = lines(&mut s, upper, through);
    assert!(count(&middle, LineStyle::Projection) > 0, "{middle:?}");
    assert!(count(&middle, LineStyle::Hidden) > 0, "{middle:?}");

    // A stair from the upper level is not in the plan of the floor below it.
    let up = id(&run(&mut s, "stair_create", json!({"start": [40, 0], "direction": 90, "level": upper})));
    assert!(lines(&mut s, ground, up).is_empty());
    assert!(count(&lines(&mut s, upper, up), LineStyle::Projection) > 0);
}
