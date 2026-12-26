//! Tags a view draws only when asked to (`View::tagged`, issue #775): the
//! doors, windows and walls of elevations and sections, and the walls of
//! floor plans.
//!
//! An elevation or a section tags only what it shows: the drawing is painted
//! back to front, so what is seen at a point is the last fill painted over
//! it. A door or a window is tagged in the middle of its opening (or, when
//! something stands in front of that, in its widest part still seen), a wall
//! in the clear part of its face nearest the middle, off its openings.

use crate::graphics::Resolver;
use crate::projected::Frame;
use crate::tag::{self, Align, TagCtx, TagSpot};
use crate::{Drawing2D, Prim};
use cc_core::tag::{TagOrientation, TagTarget};
use cc_core::{ElementId, View};
use cc_geom::{ModelGeometry, WallGeom};
use glam::{DVec2, DVec3};
use std::collections::BTreeSet;

/// Least share of its width an opening or a straight wall shows to be tagged
/// (nearly edge-on, there is no face to put a tag on).
const MIN_FACING: f64 = 0.2;
/// Least clear distance around the middle of a wall's tag, paper millimeters.
const MIN_CLEAR_MM: f64 = 1.5;
/// Fills fainter than this are areas to click, not something seen.
const MIN_ALPHA: u8 = 2;
/// Most columns and rows of points an element's visible part is looked for at.
const MAX_CELLS: usize = 40;

/// A box of the view's drawing.
#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub lo: DVec2,
    pub hi: DVec2,
}

/// The painted areas of a drawing, last painted last.
struct Painted<'a> {
    fills: Vec<(DVec2, DVec2, &'a [DVec2], Option<ElementId>)>,
    /// Elements with anything drawn.
    drawn: BTreeSet<ElementId>,
    /// The style paints no faces (wireframe): everything drawn is seen.
    see_through: bool,
}

impl<'a> Painted<'a> {
    /// What `d` paints, without the elements the view's graphics hide.
    fn of(d: &'a Drawing2D, resolver: &mut Resolver, see_through: bool) -> Self {
        let mut out = Painted { fills: Vec::new(), drawn: BTreeSet::new(), see_through };
        for prim in &d.prims {
            let id = prim.element();
            if id.is_some_and(|id| resolver.style(id).is_none()) {
                continue;
            }
            out.drawn.extend(id);
            let Prim::Fill { pts, color, element, .. } = prim else { continue };
            // A veil with no element (a shadow) hides nothing.
            if see_through || color[3] < MIN_ALPHA || (element.is_none() && color[3] < 255) {
                continue;
            }
            let lo = pts.iter().fold(DVec2::INFINITY, |a, p| a.min(*p));
            let hi = pts.iter().fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
            out.fills.push((lo, hi, pts, *element));
        }
        out
    }

    /// Where within `area` the element `id` is seen, best for a box of half
    /// size `half`: `middle` when it is seen there and `prefer_middle`, else
    /// the point with enough clear space around it nearest the middle (or
    /// the clearest). With its clear distance.
    fn spot(&self, id: ElementId, area: Rect, half: DVec2, prefer_middle: bool) -> Option<(DVec2, f64)> {
        let size = area.hi - area.lo;
        if !self.drawn.contains(&id) || !size.is_finite() || size.min_element() <= 1e-6 {
            return None;
        }
        let middle = (area.lo + area.hi) / 2.0;
        let near: Vec<_> = self.fills.iter().filter(|f| f.0.cmple(area.hi).all() && f.1.cmpge(area.lo).all()).collect();
        let seen = |p: DVec2| {
            self.see_through
                || near
                    .iter()
                    .rev()
                    .find(|f| p.cmpge(f.0).all() && p.cmple(f.1).all() && cc_geom::polygon::contains(f.2, p))
                    .is_some_and(|f| f.3 == Some(id))
        };
        if prefer_middle && seen(middle) {
            return Some((middle, size.min_element() / 2.0));
        }
        // An odd count keeps the middle among the points.
        let count = |s: f64| ((s / 0.2) as usize).clamp(4, MAX_CELLS) / 2 * 2 + 1;
        let (nx, ny) = (count(size.x), count(size.y));
        let cell = size / DVec2::new(nx as f64, ny as f64);
        let at = |i: usize, j: usize| area.lo + cell * DVec2::new(i as f64 + 0.5, j as f64 + 0.5);
        let grid: Vec<bool> = (0..ny).flat_map(|j| (0..nx).map(move |i| (i, j))).map(|(i, j)| seen(at(i, j))).collect();
        let is_seen = |i: usize, j: usize| grid.get(j * nx + i).copied().unwrap_or(false);
        // How far the box could go both ways along x and y before something covers it.
        let clear = |i: usize, j: usize| {
            let run = |cells: &mut dyn Iterator<Item = (usize, usize)>| {
                cells.take_while(|&(i, j)| is_seen(i, j)).count() as f64 + 0.5
            };
            let x = run(&mut (0..i).rev().map(|k| (k, j))).min(run(&mut (i + 1..nx).map(|k| (k, j))));
            let y = run(&mut (0..j).rev().map(|k| (i, k))).min(run(&mut (j + 1..ny).map(|k| (i, k))));
            DVec2::new(x, y) * cell
        };
        let mut best: Option<(f64, f64, DVec2, f64)> = None;
        for (i, j) in (0..ny).flat_map(|j| (0..nx).map(move |i| (i, j))) {
            if !is_seen(i, j) {
                continue;
            }
            let c = clear(i, j);
            // How well the box fits there, no better than with half its size to spare.
            let fit = (c / half.max(DVec2::splat(1e-6))).min_element().min(1.5);
            let (p, off) = (at(i, j), at(i, j).distance(middle));
            if best.is_none_or(|b| fit > b.0 + 1e-6 || (fit > b.0 - 1e-6 && off < b.1 - 1e-6)) {
                best = Some((fit, off, p, c.min_element()));
            }
        }
        best.map(|(_, _, p, clear)| (p, clear))
    }
}

/// The box around `points`.
fn around(points: impl IntoIterator<Item = DVec2>) -> Rect {
    points
        .into_iter()
        .fold(Rect { lo: DVec2::INFINITY, hi: DVec2::NEG_INFINITY }, |r, p| Rect { lo: r.lo.min(p), hi: r.hi.max(p) })
}

/// Tag the doors, windows and walls `view` asks for in its elevation or
/// section `d`, seen through `frame` and cropped to `crop`.
pub fn projected(
    d: &mut Drawing2D,
    ctx: &TagCtx,
    view: &View,
    frame: &Frame,
    crop: Option<Rect>,
    resolver: &mut Resolver,
) {
    if view.tagged.is_empty() {
        return;
    }
    let (project, geom, mm) = (ctx.project, ctx.geom, ctx.mm());
    let mut tags = Vec::new();
    {
        let painted = Painted::of(d, resolver, !view.style().fills());
        let shown = |area: Rect| match crop {
            Some(c) => Rect { lo: area.lo.max(c.lo), hi: area.hi.min(c.hi) },
            None => area,
        };
        let faces = |dir: DVec2| dir.extend(0.0).dot(frame.right).abs() >= MIN_FACING;
        for wall in geom.walls.values() {
            for o in &wall.openings {
                let Some(e) = project.element(o.element) else { continue };
                let Some(target @ (TagTarget::Door | TagTarget::Window)) = TagTarget::of(e, project) else { continue };
                if !view.tagged.contains(&target) || !faces(wall.tangent((o.u0 + o.u1) / 2.0)) {
                    continue;
                }
                let Some(tag) = tag::prepare(ctx, e, target) else { continue };
                let corners = [wall.half, -wall.half].into_iter().flat_map(|v| wall.hole_face(o, v));
                let area = shown(around(corners.map(|p| frame.project(p))));
                if let Some((p, _)) = painted.spot(o.element, area, tag.half(Align::Center, mm), true) {
                    tags.push((tag, p));
                }
            }
            if !view.tagged.contains(&TagTarget::Wall) || !(wall.is_curved() || faces(wall.dir)) {
                continue;
            }
            let Some(e) = project.element(wall.element) else { continue };
            let Some(tag) = tag::prepare(ctx, e, TagTarget::Wall) else { continue };
            let area = shown(around(wall_box(wall).into_iter().map(|p| frame.project(p))));
            if let Some((p, clear)) = painted.spot(wall.element, area, tag.half(Align::Center, mm), false)
                && clear >= MIN_CLEAR_MM * mm
            {
                tags.push((tag, p));
            }
        }
    }
    for (tag, point) in tags {
        let spot = TagSpot { point, anchor: point, host_dir: None, align: Align::Center };
        tag::draw(d, ctx, &tag, spot, false);
    }
}

/// Points whose box holds the wall's body.
fn wall_box(wall: &WallGeom) -> Vec<DVec3> {
    let mut out = Vec::new();
    // (Its base may dip under `base_z` where a profile or a layer goes lower.)
    let low = wall.bottom_profile.iter().fold(wall.base_z, |z, s| z.min(s.2).min(s.3));
    for v in [wall.half, -wall.half] {
        for p in wall.path(0.0, wall.length, v) {
            out.extend([low, wall.top_z].map(|z| (p + wall.lean_at(z)).extend(z)));
        }
    }
    out
}

/// Tag the walls of `level` drawn in the floor plan `d`, when `view` asks
/// for it: beside the middle of the wall's longest stretch with no opening,
/// on its left side.
pub fn plan_walls(d: &mut Drawing2D, ctx: &TagCtx, view: &View, level: cc_core::LevelId, geom: &ModelGeometry) {
    if !view.tagged.contains(&TagTarget::Wall) {
        return;
    }
    let mm = ctx.mm();
    let drawn: BTreeSet<ElementId> = d.prims.iter().filter_map(Prim::element).collect();
    for wall in geom.walls.values().filter(|w| drawn.contains(&w.element)) {
        let Some(e) = ctx.project.element(wall.element).filter(|e| e.level == level) else { continue };
        let Some(tag) = tag::prepare(ctx, e, TagTarget::Wall) else { continue };
        let (from, to) = longest_stretch(wall);
        let u = (from + to) / 2.0;
        let (n, half) = (wall.normal_at(u), tag.half(Align::Center, mm));
        let along = tag.style.orientation == TagOrientation::AlongHost && tag.placement.rotation_deg.is_none();
        let reach = if along { half.y } else { n.x.abs() * half.x + n.y.abs() * half.y };
        let spot = TagSpot {
            point: wall.world(u, wall.half + reach + 1.5 * mm),
            anchor: wall.world(u, wall.half),
            host_dir: Some(tag::readable(wall.tangent(u))),
            align: Align::Center,
        };
        if spot.point.is_finite() && spot.anchor.is_finite() {
            tag::draw(d, ctx, &tag, spot, false);
        }
    }
}

/// The longest stretch of the wall's centerline no opening takes (the whole
/// wall when they take it all).
fn longest_stretch(wall: &WallGeom) -> (f64, f64) {
    let mut taken: Vec<(f64, f64)> = wall.openings.iter().map(|o| (o.u0, o.u1)).collect();
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    taken.push((wall.length, wall.length));
    let (mut best, mut at) = ((0.0, 0.0), 0.0_f64);
    for (u0, u1) in taken {
        if u0 - at > best.1 - best.0 + 1e-6 {
            best = (at, u0);
        }
        at = at.max(u1);
    }
    if best.1 > best.0 { best } else { (0.0, wall.length) }
}
