//! Beams below a plan's cut plane under what lies over them (issue #735): a
//! slab below the cut over beams (a water tank's base on its beams) hides
//! them, so the plan draws their lines dashed where the slab covers them,
//! and solid beyond it.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{ViewId, ViewKind};
use cc_engine::Session;
use cc_views::{LineStyle, Prim};
use glam::DVec2;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// The lowest level and its floor plan (architectural or structural), with the plan's cut height.
fn ground_plan(s: &mut Session, structural: bool) -> (u64, ViewId, f64) {
    let level = s.project().levels.iter().min_by(|a, b| a.elevation.total_cmp(&b.elevation)).unwrap().id;
    if structural {
        run(s, "view_create", json!({"kind": "structural_plan", "level": level.0}));
    }
    let plan = s.project().views.values().find_map(|v| match v.kind {
        ViewKind::FloorPlan { level: l, structural: st, mep, cut_height, .. }
            if l == level && st == structural && mep.is_none() =>
        {
            Some((v.id, cut_height))
        }
        _ => None,
    });
    let (plan, cut) = plan.unwrap_or_else(|| panic!("no floor plan of the lowest level"));
    (level.0, plan, cut)
}

/// The lines of `element` in `plan`: their ends and style.
fn lines(s: &mut Session, plan: ViewId, element: u64) -> Vec<(DVec2, DVec2, LineStyle)> {
    let d = s.drawing(plan).unwrap();
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Line { a, b, style, element: Some(e), .. } if e.0 == element => Some((*a, *b, *style)),
            _ => None,
        })
        .collect()
}

/// The slab's outline: a square from 2 to 4 m.
const SLAB: [[f64; 2]; 4] = [[2.0, 2.0], [4.0, 2.0], [4.0, 4.0], [2.0, 4.0]];

/// Whether `p` lies inside the slab (`inside`) or outside it, a millimeter clear of its outline.
fn under_slab(p: DVec2, inside: bool) -> bool {
    let (lo, hi) = (DVec2::splat(2.0), DVec2::splat(4.0));
    match inside {
        true => p.cmpgt(lo + 1e-3).all() && p.cmplt(hi - 1e-3).all(),
        false => p.cmplt(lo - 1e-3).any() || p.cmpgt(hi + 1e-3).any(),
    }
}

fn length(lines: &[(DVec2, DVec2, LineStyle)], style: LineStyle) -> f64 {
    lines.iter().filter(|l| l.2 == style).map(|(a, b, _)| a.distance(*b)).sum()
}

/// A horizontal, a vertical and a diagonal beam under a slab below the cut
/// plane: dashed where the slab lies over them, solid outside it, in the
/// floor plan and in the structural plan. A beam level with the slab's top
/// is not under it, and shows whole.
#[test]
fn beams_under_a_slab_below_the_cut_are_dashed_where_it_covers_them() {
    for structural in [false, true] {
        let mut s = Session::default();
        let (level, plan, cut) = ground_plan(&mut s, structural);
        // The slab's top 10 cm under the cut plane, the beams' tops 10 cm under it.
        let slab = json!({"boundary": SLAB, "level": level, "offset": cut - 0.1});
        run(&mut s, "floor_create", slab);
        let beam = |s: &mut Session, start: [f64; 2], end: [f64; 2], top: f64| {
            id(&run(s, "beam_create", json!({"start": start, "end": end, "level": level, "top_offset": top})))
        };
        let beams = [
            beam(&mut s, [0.0, 3.0], [6.0, 3.0], cut - 0.2),
            beam(&mut s, [3.0, 0.0], [3.0, 6.0], cut - 0.2),
            beam(&mut s, [0.5, 0.0], [5.5, 5.0], cut - 0.2),
        ];
        // Over the others only under the slab.
        let flush = beam(&mut s, [1.0, 2.2], [5.0, 2.2], cut - 0.1);

        for b in beams {
            let seen = lines(&mut s, plan, b);
            let mid = |(a, b, _): &(DVec2, DVec2, LineStyle)| (*a + *b) * 0.5;
            let inside: Vec<_> = seen.iter().filter(|l| under_slab(mid(l), true)).collect();
            let outside: Vec<_> = seen.iter().filter(|l| under_slab(mid(l), false)).collect();
            assert!(!inside.is_empty() && !outside.is_empty(), "beam {b} (structural {structural}): {seen:?}");
            assert!(inside.iter().all(|l| l.2 == LineStyle::Hidden), "beam {b} under the slab: {inside:?}");
            assert!(outside.iter().all(|l| l.2 == LineStyle::Projection), "beam {b} beyond the slab: {outside:?}");
        }
        // The horizontal beam's two sides run 2 m under the slab each.
        let horizontal = lines(&mut s, plan, beams[0]);
        let hidden = length(&horizontal, LineStyle::Hidden);
        assert!((hidden - 4.0).abs() < 1e-6, "hidden length {hidden}: {horizontal:?}");

        let level_with_it = lines(&mut s, plan, flush);
        assert!(!level_with_it.is_empty() && level_with_it.iter().all(|l| l.2 == LineStyle::Projection));
    }
}

/// Not only slabs: a beam below the cut plane passing over a lower one hides
/// it there; the plan seen in wireframe sees through both.
#[test]
fn a_beam_over_a_lower_one_hides_it() {
    let mut s = Session::default();
    let (level, plan, cut) = ground_plan(&mut s, false);
    let beam = |s: &mut Session, start: [f64; 2], end: [f64; 2], top: f64| {
        id(&run(s, "beam_create", json!({"start": start, "end": end, "level": level, "top_offset": top})))
    };
    let lower = beam(&mut s, [0.0, 0.0], [6.0, 0.0], cut - 0.5);
    let upper = beam(&mut s, [3.0, -2.0], [3.0, 2.0], cut - 0.1);
    let width = {
        let up = lines(&mut s, plan, upper);
        let xs = up.iter().flat_map(|(a, b, _)| [a.x, b.x]);
        let (lo, hi) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)));
        hi - lo
    };
    assert!(width > 0.05, "the upper beam's width: {width}");

    let seen = lines(&mut s, plan, lower);
    // Both sides of the lower beam are hidden the upper beam's width.
    let hidden = length(&seen, LineStyle::Hidden);
    assert!((hidden - 2.0 * width).abs() < 1e-6, "hidden {hidden} of 2 × {width}: {seen:?}");
    let upper_lines = lines(&mut s, plan, upper);
    assert!(upper_lines.iter().all(|l| l.2 == LineStyle::Projection), "{upper_lines:?}");

    run(&mut s, "view_set", json!({"view": plan.0, "visual_style": "wireframe"}));
    let seen = lines(&mut s, plan, lower);
    assert!(!seen.is_empty() && seen.iter().all(|l| l.2 == LineStyle::Projection), "wireframe: {seen:?}");
}
