//! Dimensions placed for what is selected (issue #706): the length of walls
//! and detail lines, whole or in segments; and dimensions changed after they
//! are placed: their line moved, or only their text shown.

use super::annotate::MAX_CHAIN_POINTS;
use super::{add_element, edit, ids_json};
use crate::error::{EngineError, Result};
use crate::refs::{self, Point, Ref, finite, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::sketch::{JOIN_TOL, SketchCurve};
use cc_core::{Category, Dimension, ElementId, ElementKind, Project, ViewId};
use cc_views::{Drawing2D, Prim};
use glam::DVec2;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Distance of the dimension lines on paper, when none is given (meters).
const PAPER_OFFSET: f64 = 0.01;
/// Points nearer than this along the line are one (meters).
const SAME: f64 = 1e-4;

/// Dimension walls and detail lines without picking points: each element
/// gets its whole length as one dimension, or a chain of dimensions with
/// `segments`. The segments of a wall (in a plan) are its stretches between
/// the doors, windows, niches and wall openings the view shows and the width
/// of each of them; those of a detail line run between its crossings with the other detail lines
/// of its view. Walls are measured on the face the dimension line is beside,
/// corner to corner, and the dimensions follow the walls and openings as
/// hand-placed ones do. Only straight walls and lines have them. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DimensionAuto {
    /// Wall and detail line ids.
    pub ids: Vec<u64>,
    /// Plan (id or name) the dimensions of walls go in; detail lines are dimensioned in their own view.
    #[serde(default)]
    pub view: Option<Ref>,
    /// A chain along the segments instead of the whole length (default false).
    #[serde(default)]
    pub segments: bool,
    /// Distance of the dimension line from the wall's face or the line, positive to the left of its direction
    /// (a wall's exterior side) and negative to the right (default: 10 mm on paper at the view's scale).
    #[serde(default)]
    pub offset: Option<f64>,
    /// Dimension type id or name (default: the default dimension type).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
}

/// A point along the line, and the opening it is the edge of.
type Stop = (f64, Option<ElementId>);

/// The stops between `0` and `length`, with both ends, in order and once each.
fn chain_stops(length: f64, mut inner: Vec<Stop>) -> Vec<Stop> {
    inner.retain(|(u, _)| *u > SAME && *u < length - SAME);
    inner.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![(0.0, None)];
    for stop in inner {
        if out.last().is_none_or(|l| stop.0 - l.0 > SAME) {
            out.push(stop);
        }
    }
    out.push((length, None));
    out
}

/// The edges of `openings` `(from, to, id)` along a wall; one behind another
/// (a window over a door) adds only what sticks out.
fn opening_stops(mut openings: Vec<(f64, f64, ElementId)>) -> Vec<Stop> {
    openings.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let mut out: Vec<Stop> = Vec::new();
    let mut reached = f64::NEG_INFINITY;
    for (from, to, id) in openings {
        if from > reached + SAME {
            out.push((from, Some(id)));
        }
        if to > reached {
            // Overlapping widths run on as one; side by side they share an edge.
            if from < reached - SAME {
                out.pop();
            }
            out.push((to, Some(id)));
            reached = to;
        }
    }
    out
}

/// The line measured: its start, its direction and its stops.
struct Measured {
    view: ViewId,
    start: DVec2,
    dir: DVec2,
    stops: Vec<Stop>,
}

fn not_straight(id: ElementId) -> EngineError {
    EngineError::rejected(t!("msg-dim-auto-straight", "id" => id.0))
}

fn wall(s: &mut Session, id: ElementId, view: ViewId, left: bool, segments: bool) -> Result<Measured> {
    let shown: BTreeSet<ElementId> = if segments {
        let drawing = s.drawing(view).unwrap_or_default();
        drawing.prims.iter().filter_map(Prim::element).chain(drawing.pick_areas.iter().map(|a| a.1)).collect()
    } else {
        Default::default()
    };
    let g = s.geometry().walls.get(&id).ok_or_else(|| EngineError::not_found("wall"))?;
    if g.is_curved() {
        return Err(not_straight(id));
    }
    let (v, u0, u1) = if left { (g.half, g.start_ext.0, g.end_ext.0) } else { (-g.half, g.start_ext.1, g.end_ext.1) };
    let openings = g.openings.iter().map(|o| (o.u0, o.u1, o.element));
    let recesses = g.recesses.iter().map(|r| (r.u0, r.u1, r.element));
    let edges = openings.chain(recesses).filter(|o| shown.contains(&o.2)).map(|(a, b, id)| (a - u0, b - u0, id));
    let stops = chain_stops(u1 - u0, if segments { opening_stops(edges.collect()) } else { Vec::new() });
    Ok(Measured { view, start: g.world(u0, v), dir: g.dir, stops })
}

/// Whether `p` lies on `curve` between its ends.
fn on_curve(curve: &SketchCurve, p: DVec2) -> bool {
    let points = curve.points();
    let closing = curve.is_closed().then(|| points.last().copied().zip(points.first().copied())).flatten();
    let near = |a: DVec2, b: DVec2| cc_geom::polygon::closest_on_segment(a, b, p).0.distance(p);
    let chords = points.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).chain(closing);
    // The point is on the curve's carrier already: the chords of an arc only
    // tell which part of it, so they may pass a little off.
    let (lo, hi) = points.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(l, h), q| (l.min(*q), h.max(*q)));
    let tol = if curve.is_curved() { (hi - lo).length() * 2e-3 } else { 0.0 };
    chords.map(|(a, b)| near(a, b)).fold(f64::INFINITY, f64::min) <= tol.max(JOIN_TOL)
}

fn detail_line(p: &Project, id: ElementId, line: &cc_core::detail::DetailLine, segments: bool) -> Result<Measured> {
    let SketchCurve::Line { a, b } = line.curve else { return Err(not_straight(id)) };
    let dir = (b - a).try_normalize().ok_or_else(|| EngineError::invalid(t!("msg-dimension-zero")))?;
    let mut stops: Vec<Stop> = Vec::new();
    if segments {
        for e in p.elements.values().filter(|e| e.id != id) {
            let ElementKind::DetailLine(other) = &e.kind else { continue };
            if other.view != line.view {
                continue;
            }
            let crossed = cc_core::sketch_edit::crossings(&line.curve, &other.curve);
            stops.extend(crossed.into_iter().filter(|x| on_curve(&other.curve, *x)).map(|x| ((x - a).dot(dir), None)));
        }
    }
    Ok(Measured { view: line.view, start: a, dir, stops: chain_stops(a.distance(b), stops) })
}

impl Measured {
    /// The dimensions between the stops, on the line `offset` from the start.
    fn dimensions(&self, p: &Project, drawing: &Drawing2D, offset: f64) -> Result<Vec<Dimension>> {
        if self.stops.len() > MAX_CHAIN_POINTS {
            return Err(EngineError::invalid(format!("a dimension chain has at most {MAX_CHAIN_POINTS} points")));
        }
        let points: Vec<DVec2> = self.stops.iter().map(|(u, _)| self.start + self.dir * *u).collect();
        let dims = cc_core::dim_line::chain(self.view, &points, self.dir, offset, true)
            .ok_or_else(|| EngineError::invalid(t!("msg-dimension-zero")))?;
        let view = p.view(self.view);
        Ok(dims
            .iter()
            .zip(self.stops.windows(2))
            .map(|(d, ends)| {
                let mut d = crate::dimensions::associate(p, drawing, d);
                // The edge of an opening follows the opening, not the wall around it.
                for ((r, at), (_, opening)) in d.refs.iter_mut().zip([d.a, d.b]).zip(ends) {
                    if let Some(id) = opening
                        && let Some(tie) = view.and_then(|v| p.dim_ref_in_view(v, *id, at))
                    {
                        *r = Some(tie);
                    }
                }
                d
            })
            .collect())
    }
}

impl Command for DimensionAuto {
    const NAME: &'static str = "dimension_auto";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let ids = refs::elements(s.project(), &self.ids)?;
        if ids.is_empty() {
            return Err(EngineError::invalid("no walls or detail lines given"));
        }
        let view = self.view.as_ref().map(|v| refs::view(s.project(), v)).transpose()?;
        let offset = self.offset.map(|o| finite(o, "offset")).transpose()?;
        let type_id = refs::type_of(s.project(), Category::Dimension, self.type_ref.as_ref())?;
        let left = offset.is_none_or(|o| o >= 0.0);
        let mut placed = Vec::new();
        for id in ids {
            let kind = s.project().element(id).map(|e| e.kind.clone());
            let measured = match kind {
                Some(ElementKind::Wall(_)) => {
                    let plan = view.filter(|v| s.project().view(*v).is_some_and(|v| v.is_plan()));
                    let plan = plan.ok_or_else(|| EngineError::rejected(t!("msg-dim-auto-plan")))?;
                    wall(s, id, plan, left, self.segments)?
                }
                Some(ElementKind::DetailLine(line)) => detail_line(s.project(), id, &line, self.segments)?,
                _ => return Err(EngineError::invalid(format!("element {} is not a wall or a detail line", id.0))),
            };
            let p = s.project();
            let view = p.view(measured.view).ok_or_else(|| EngineError::not_found("view"))?;
            let level = view
                .level()
                .or_else(|| p.levels.first().map(|l| l.id))
                .ok_or_else(|| EngineError::rejected("no levels"))?;
            let offset = offset.unwrap_or(PAPER_OFFSET * f64::from(view.scale.max(1)));
            let drawing = s.drawing(measured.view).unwrap_or_default();
            let dims = measured.dimensions(s.project(), &drawing, offset)?;
            placed.extend(dims.into_iter().map(|d| (level, d)));
        }
        let ids = edit(s, t!("tx-create-dimension"), |e| {
            Ok(placed
                .into_iter()
                .map(|(level, d)| add_element(e, level, type_id, ElementKind::Dimension(Box::new(d))))
                .collect::<Vec<_>>())
        })?;
        Ok(serde_json::json!({ "ids": ids_json(&ids), "count": ids.len() }))
    }
}

/// The dimensions among `ids`; anything else is an error.
fn dimension_ids(p: &Project, ids: &[u64]) -> Result<Vec<ElementId>> {
    let ids = refs::elements(p, ids)?;
    if ids.is_empty() {
        return Err(EngineError::invalid("no dimensions given"));
    }
    for id in &ids {
        if !matches!(p.element(*id).map(|e| &e.kind), Some(ElementKind::Dimension(_))) {
            return Err(EngineError::invalid(format!("element {} is not a dimension", id.0)));
        }
    }
    Ok(ids)
}

/// Move the lines of placed dimensions and keep what they measure: each
/// dimension line goes by the part of `delta` that leads away from its
/// measured points (an angle's arc by the part along its middle), and the
/// ends stay where they are, with or without elements to follow. Radius and
/// diameter dimensions have no such line and are left (`skipped`), as pinned
/// ones are (`pinned_skipped`). One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DimensionLineMove {
    /// Dimension element ids.
    pub ids: Vec<u64>,
    /// Displacement `[dx, dy]` in the view's drawing coordinates, meters.
    pub delta: Point,
}

impl Command for DimensionLineMove {
    const NAME: &'static str = "dimension_line_move";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let delta = point(self.delta)?;
        let (free, pinned) = super::modify::unpinned(p, dimension_ids(p, &self.ids)?);
        let (mut moved, mut skipped) = (Vec::new(), Vec::new());
        for id in free {
            let Some(ElementKind::Dimension(d)) = p.element(id).map(|e| &e.kind) else { continue };
            match d.line_moved(delta) {
                Some(d) => moved.push((id, d)),
                None => skipped.push(id),
            }
        }
        let changed: Vec<ElementId> = moved.iter().map(|(id, _)| *id).collect();
        if !moved.is_empty() {
            edit(s, t!("tx-dim-line-move"), |e| {
                for (id, d) in moved {
                    if let Some(x) = e.element_mut(id) {
                        x.kind = ElementKind::Dimension(Box::new(d));
                    }
                }
                Ok(())
            })?;
        }
        Ok(serde_json::json!({
            "changed": ids_json(&changed),
            "pinned_skipped": ids_json(&pinned),
            "skipped": ids_json(&skipped),
        }))
    }
}

/// Show only the text of dimensions, without their dimension and witness
/// lines and marks, or the whole dimension again. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DimensionTextOnly {
    /// Dimension element ids.
    pub ids: Vec<u64>,
    /// Only the text (`true`, the default) or the whole dimension (`false`).
    #[serde(default = "yes")]
    pub text_only: bool,
}

fn yes() -> bool {
    true
}

impl Command for DimensionTextOnly {
    const NAME: &'static str = "dimension_text_only";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let ids = dimension_ids(s.project(), &self.ids)?;
        let on = self.text_only;
        edit(s, t!("tx-dim-text-only"), |e| {
            for id in &ids {
                if let Some(ElementKind::Dimension(d)) = e.element_mut(*id).map(|x| &mut x.kind) {
                    d.text_only = on;
                }
            }
            Ok(())
        })?;
        Ok(serde_json::json!({ "ids": ids_json(&ids), "text_only": on }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_openings_run_on_as_one() {
        let id = ElementId;
        let stops = |o: &[(f64, f64, u64)]| -> Vec<f64> {
            let o = o.iter().map(|(a, b, i)| (*a, *b, id(*i))).collect();
            chain_stops(10.0, opening_stops(o)).into_iter().map(|s| s.0).collect()
        };
        assert_eq!(stops(&[(1.0, 2.0, 1), (4.0, 5.0, 2)]), [0.0, 1.0, 2.0, 4.0, 5.0, 10.0]);
        // A window over a door, and one that sticks out past it.
        assert_eq!(stops(&[(1.0, 3.0, 1), (1.5, 2.0, 2)]), [0.0, 1.0, 3.0, 10.0]);
        assert_eq!(stops(&[(1.0, 3.0, 1), (2.0, 4.0, 2)]), [0.0, 1.0, 4.0, 10.0]);
        // Side by side, and at the wall's end.
        assert_eq!(stops(&[(0.0, 1.0, 1), (1.0, 2.0, 2)]), [0.0, 1.0, 2.0, 10.0]);
    }

    #[test]
    fn a_crossing_counts_only_within_the_other_curve() {
        let line = SketchCurve::Line { a: DVec2::new(1.0, 1.0), b: DVec2::new(1.0, 3.0) };
        assert!(on_curve(&line, DVec2::new(1.0, 1.0)) && on_curve(&line, DVec2::new(1.0, 2.0)));
        assert!(!on_curve(&line, DVec2::new(1.0, 0.0)));
        let circle = SketchCurve::Circle { center: DVec2::ZERO, radius: 2.0 };
        for turn in 0..40 {
            assert!(on_curve(&circle, DVec2::from_angle(turn as f64 * 0.157) * 2.0));
        }
        let half = SketchCurve::Arc { a: DVec2::new(2.0, 0.0), b: DVec2::new(-2.0, 0.0), bulge: 1.0 };
        let (up, down) = (on_curve(&half, DVec2::new(0.0, 2.0)), on_curve(&half, DVec2::new(0.0, -2.0)));
        assert!(up != down, "only one half is drawn");
    }
}
