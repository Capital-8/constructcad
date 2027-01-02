//! Placing a door or window on a wall in a plan or a 3D view (see
//! `crate::place3d`): where its center goes along the wall, from the
//! cursor, a snap of its center or one of its edges to an imported drawing
//! or the underlay (issue #251), or a distance typed from either end of the
//! wall (issue #250), and the temporary dimensions from its edges to both
//! ends (issue #713), or to the lines their ends were dragged to (issue #583).

use crate::paint::PlanScreen;
use crate::tools::{TEMP_DIM, TypedInput, dim_text};
use cc_core::cad::CadSnap;
use cc_geom::WallGeom;
use cc_views::format;
use egui::{Painter, Stroke};
use glam::DVec2;

/// Clearance kept between an opening and the ends of its wall.
const MARGIN: f64 = 0.01;

/// Which part of the opening a snap lines up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Center,
    /// The edge toward the wall's start.
    StartEdge,
    /// The edge toward the wall's end.
    EndEdge,
}

/// A feature of a drawing the opening was lined up with: the point snapped
/// to and the part of the opening on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapped {
    pub point: DVec2,
    pub part: Part,
}

/// Where the opening goes: its center along the wall, or why it cannot.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    /// Center along the wall (wall-local `u`).
    pub offset: f64,
    pub snapped: Option<Snapped>,
    /// The typed distance places it past an end of the wall.
    pub outside: bool,
}

/// The range of centers an opening `width` wide may take on `g`, or `None`
/// when the wall is too short for it.
pub fn center_range(g: &WallGeom, width: f64) -> Option<(f64, f64)> {
    let (lo, hi) = (width * 0.5 + MARGIN, g.length - width * 0.5 - MARGIN);
    (lo <= hi).then_some((lo, hi))
}

/// Where the face of `g` on side `side` (1 left, -1 right) starts and ends
/// along the wall, after its joins: at a corner the inner face starts past
/// the centerline's end and the outer one before it (issue #733).
pub fn face_ends(g: &WallGeom, side: f64) -> (f64, f64) {
    if side < 0.0 { (g.start_ext.1, g.end_ext.1) } else { (g.start_ext.0, g.end_ext.0) }
}

/// What the placement dimensions of an opening measure to, where the user
/// dragged their ends off the wall's ends (issue #583): places along the
/// wall, kept while openings go on the same wall.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct References {
    /// The wall last aimed at and the side of it the cursor was on.
    pub wall: Option<(cc_core::ElementId, f64)>,
    pub start: Option<f64>,
    pub end: Option<f64>,
    /// The end being dragged (`true`: the one toward the wall's end) and
    /// where it is, once over something to measure to.
    pub drag: Option<(bool, Option<f64>)>,
}

impl References {
    /// Follow the cursor to `wall`; another wall starts over from its ends.
    pub fn aim(&mut self, wall: cc_core::ElementId, side: f64) {
        if self.wall.is_none_or(|(w, _)| w != wall) {
            *self = Self::default();
        }
        self.wall = Some((wall, side));
    }

    /// Where the dimensions beside the face on side `side` measure to.
    pub fn ends(&self, g: &WallGeom, side: f64) -> (f64, f64) {
        let (start, end) = face_ends(g, side);
        (self.start.unwrap_or(start), self.end.unwrap_or(end))
    }

    /// Drop the dragged end where it is; over nothing it goes back to the wall's end.
    pub fn release(&mut self) {
        match self.drag.take() {
            Some((false, at)) => self.start = at,
            Some((true, at)) => self.end = at,
            None => {}
        }
    }
}

/// Where the dimension line beside the face on side `side` runs (wall-local `v`).
fn dimension_v(g: &WallGeom, side: f64, ppm: f64) -> f64 {
    side * (g.half + 22.0 / ppm.max(1e-9))
}

/// The grips of the dimensions, at the two places they measure to.
pub fn grips(g: &WallGeom, side: f64, refs: &References, ppm: f64) -> [DVec2; 2] {
    let (start, end) = refs.ends(g, side);
    let v = dimension_v(g, side, ppm);
    [g.world(start, v), g.world(end, v)]
}

/// The place along `g` a dimension dragged to `u` measures to: the nearest
/// within `r` of its face's ends on side `side`, the edges and centers of
/// its openings, and the `lines` and points of `features` across it (see
/// [`crossing`]).
pub fn reference_at(
    g: &WallGeom,
    side: f64,
    u: f64,
    lines: &[(DVec2, DVec2)],
    features: &CadSnap,
    r: f64,
) -> Option<f64> {
    let (start, end) = face_ends(g, side);
    let own = g.openings.iter().flat_map(|o| [o.u0, (o.u0 + o.u1) * 0.5, o.u1]);
    let across = lines.iter().chain(&features.lines).filter_map(|(a, b)| crossing(g, *a, *b, r));
    let points = features.ends.iter().chain(&features.centers).chain(&features.mids).map(|p| g.local(*p));
    let points = points.filter(|(_, v)| v.abs() <= g.half + r).map(|(u, _)| u);
    [start, end]
        .into_iter()
        .chain(own)
        .chain(across)
        .chain(points)
        .filter(|at| (at - u).abs() <= r)
        .min_by(|a, b| (a - u).abs().total_cmp(&(b - u).abs()))
}

/// The side of the wall the cursor at wall-local `v` is on: 1 left, -1 right.
pub fn side_of(v: f64) -> f64 {
    if v < 0.0 { -1.0 } else { 1.0 }
}

/// The center of an opening `width` wide on `g` for the cursor at wall-local
/// `(u, v)`: a typed distance first (the first field from the start of the
/// face the cursor is beside to the opening's near edge, the second, after
/// Tab, from its other edge to the end of that face, or from where `refs`
/// has their dimensions measure to; the active one wins when both are
/// typed), else a snap of its center or an edge to `features` within `r`,
/// else the cursor; always kept inside the wall. `None` when the wall is too short.
pub fn place(
    g: &WallGeom,
    width: f64,
    (u, v): (f64, f64),
    features: &CadSnap,
    r: f64,
    typed: &TypedInput,
    refs: &References,
) -> Option<Placement> {
    let (lo, hi) = center_range(g, width)?;
    if let Some(offset) = typed_offset(width, refs.ends(g, side_of(v)), typed) {
        let outside = !(lo - 1e-9..=hi + 1e-9).contains(&offset);
        return Some(Placement { offset: offset.clamp(lo, hi), snapped: None, outside });
    }
    let snapped = snap(g, width, (u, v), features, r);
    let center = snapped.map_or(u, |(c, _)| c);
    let offset = center.clamp(lo, hi);
    // A snap the wall's ends would move is no snap.
    let snapped = snapped.filter(|(c, _)| (c - offset).abs() < 1e-9).map(|(_, s)| s);
    Some(Placement { offset, snapped, outside: false })
}

/// The center, along the wall from its start, of an opening `width` wide
/// whose edge is at the typed distance from `start` or `end`.
fn typed_offset(width: f64, (start, end): (f64, f64), typed: &TypedInput) -> Option<f64> {
    let from_start = typed.length_value().map(|d| start + d + width * 0.5);
    let from_end = typed.second_length().map(|d| end - d - width * 0.5);
    if typed.angle_active { from_end.or(from_start) } else { from_start.or(from_end) }
}

/// The nearest feature lining up the opening's center (at `u`) or one of
/// its edges: points within `r` of where that part crosses the cursor's
/// line along the wall, and lines crossing the wall (or coming within `r`
/// of its faces) within `r` of that part. Returns the center that lines it up.
fn snap(g: &WallGeom, width: f64, (u, v): (f64, f64), f: &CadSnap, r: f64) -> Option<(f64, Snapped)> {
    let half = width * 0.5;
    let parts = [(Part::Center, 0.0), (Part::StartEdge, -half), (Part::EndEdge, half)];
    let mut best: Option<(f64, f64, Snapped)> = None;
    let mut consider = |d: f64, center: f64, s: Snapped| {
        if d <= r && best.is_none_or(|b| d < b.0) {
            best = Some((d, center, s));
        }
    };
    for (part, shift) in parts {
        let at = u + shift;
        let probe = g.world(at, v);
        for p in f.ends.iter().chain(&f.centers).chain(&f.mids) {
            let (pu, _) = g.local(*p);
            consider(p.distance(probe), pu - shift, Snapped { point: *p, part });
        }
        for (a, b) in &f.lines {
            let Some(cu) = crossing(g, *a, *b, r) else { continue };
            let point = g.world(cu, 0.0);
            consider((cu - at).abs(), cu - shift, Snapped { point, part });
        }
    }
    best.map(|(_, c, s)| (c, s))
}

/// Where the line from `a` to `b` crosses the wall's centerline, as `u`, for
/// lines across the wall that reach within `r` of it (a line along the wall
/// crosses nothing).
fn crossing(g: &WallGeom, a: DVec2, b: DVec2, r: f64) -> Option<f64> {
    let ((ua, va), (ub, vb)) = (g.local(a), g.local(b));
    let (du, dv) = (ub - ua, vb - va);
    // Lines more along the wall than across it are its faces, not marks on it.
    if dv.abs() < 1e-9 || du.abs() > dv.abs() {
        return None;
    }
    let t = (-va / dv).clamp(0.0, 1.0);
    let (u, v) = (ua + du * t, va + dv * t);
    (v.abs() <= g.half + r && (0.0..=g.length).contains(&u)).then_some(u)
}

/// Draw the temporary dimensions from the edges of the opening, from `u0` to
/// `u1` along the wall, to the ends of its face on side `side` (1 left, -1
/// right) or to what `refs` has them measure to, beside that face, with the
/// typed values in place of the measures being typed.
pub fn paint_dimensions(
    painter: &Painter,
    xf: &impl PlanScreen,
    g: &WallGeom,
    (u0, u1): (f64, f64),
    side: f64,
    typed: &TypedInput,
    refs: &References,
) {
    let scale = xf.ppm().max(1e-9);
    let v = dimension_v(g, side, scale);
    let thin = Stroke::new(1.0, TEMP_DIM);
    let segment = |a: DVec2, b: DVec2, stroke: Stroke| {
        if let Some((sa, sb)) = xf.line(a, b) {
            painter.line_segment([sa, sb], stroke);
        }
    };
    // Witness lines from the face out past the dimension line.
    let (start, end) = refs.ends(g, side);
    for u in [start, u0, u1, end] {
        let from = g.world(u, side * (g.half + 3.0 / scale));
        let to = g.world(u, v + side * 5.0 / scale);
        segment(from, to, thin);
    }
    let fields = [(start, u0, &typed.length, !typed.angle_active), (u1, end, &typed.angle, typed.angle_active)];
    for (u0, u1, text, active) in fields {
        if u1 - u0 < 1e-6 {
            continue;
        }
        for w in g.path(u0, u1, v).windows(2) {
            segment(w[0], w[1], thin);
        }
        for u in [u0, u1] {
            let tick = (g.tangent(u) + g.normal_at(u)).normalize_or_zero() * (5.0 / scale);
            let q = g.world(u, v);
            segment(q - tick, q + tick, Stroke::new(1.5, TEMP_DIM));
        }
        let mid = (u0 + u1) * 0.5;
        let at = g.world(mid, v);
        let (Some(s0), Some(s1), Some(pos)) =
            (xf.screen(at), xf.screen(at + g.tangent(mid)), xf.screen(g.world(mid, v + side * 10.0 / scale)))
        else {
            continue;
        };
        let screen_dir = s1 - s0;
        dim_text(painter, pos, value_text(u1 - u0, text), screen_dir.y.atan2(screen_dir.x), active);
    }
}

/// A measure, or the value typed in its place.
fn value_text(measure: f64, typed: &str) -> String {
    let unit = format::current().0.length.unit;
    match (typed.is_empty(), unit.is_fractional()) {
        (true, _) => format::length(measure),
        // Feet and inches carry their own marks.
        (false, true) => format!("{typed} \u{23ce}"),
        (false, false) => format!("{typed} {} \u{23ce}", format::unit_symbol(unit.symbol())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight wall 6 m long along X from the origin.
    fn wall() -> WallGeom {
        let mut s = cc_engine::Session::default();
        let wall = cc_engine::commands::create::WallCreate { start: [0.0, 0.0], end: [6.0, 0.0], ..Default::default() };
        s.run(wall).unwrap();
        s.geometry().walls.values().next().cloned().unwrap()
    }

    fn typed(length: &str, angle: &str, angle_active: bool) -> TypedInput {
        TypedInput { length: length.into(), angle: angle.into(), angle_active }
    }

    #[test]
    fn follows_the_cursor_inside_the_wall() {
        let g = wall();
        let none = CadSnap::default();
        let p = place(&g, 1.0, (2.3, 0.0), &none, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 2.3).abs() < 1e-9 && p.snapped.is_none());
        // Kept off the ends.
        let p = place(&g, 1.0, (0.1, 0.0), &none, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 0.51).abs() < 1e-9);
        assert!(place(&g, 7.0, (3.0, 0.0), &none, 0.05, &TypedInput::default(), &References::default()).is_none());
    }

    #[test]
    fn typed_distances_measure_from_either_end() {
        let g = wall();
        let none = CadSnap::default();
        let p = place(&g, 1.0, (4.0, 0.0), &none, 0.05, &typed("1,5", "", false), &References::default()).unwrap();
        // The edge toward the start is 1.5 m from it, so the center is at 2 m.
        assert!((p.offset - 2.0).abs() < 1e-9 && !p.outside);
        // From the end to the other edge after Tab.
        let p = place(&g, 1.0, (1.0, 0.0), &none, 0.05, &typed("1,5", "2", true), &References::default()).unwrap();
        assert!((p.offset - 3.5).abs() < 1e-9);
        // The other field when the active one is empty.
        let p = place(&g, 1.0, (1.0, 0.0), &none, 0.05, &typed("", "2", false), &References::default()).unwrap();
        assert!((p.offset - 3.5).abs() < 1e-9);
        // Past the end of the wall.
        let p = place(&g, 1.0, (1.0, 0.0), &none, 0.05, &typed("5,2", "", false), &References::default()).unwrap();
        assert!(p.outside);
    }

    /// Issue #733: at a corner the typed distance runs from the face the
    /// cursor is beside, not from the end of the centerline, which lies half
    /// the other wall's thickness off both faces.
    #[test]
    fn typed_distances_at_a_corner_measure_from_the_face() {
        let mut s = cc_engine::Session::default();
        let along =
            cc_engine::commands::create::WallCreate { start: [0.0, 0.0], end: [6.0, 0.0], ..Default::default() };
        let up = cc_engine::commands::create::WallCreate { start: [0.0, 0.0], end: [0.0, 4.0], ..Default::default() };
        s.run(along).unwrap();
        s.run(up).unwrap();
        let geom = s.geometry();
        let g = geom.walls.values().find(|w| w.dir.x.abs() > 0.5).unwrap();
        let other = geom.walls.values().find(|w| w.dir.y.abs() > 0.5).unwrap();
        assert!(g.start_joined && other.half > 0.01, "{g:?}");
        let none = CadSnap::default();
        // Inside the corner (+y, the left face) the face starts at the other wall's inner face.
        let p = place(g, 1.0, (4.0, 0.1), &none, 0.05, &typed("3", "", false), &References::default()).unwrap();
        assert!((p.offset - 0.5 - (other.half + 3.0)).abs() < 1e-9, "{p:?}");
        // Outside it, at the other wall's outer face.
        let p = place(g, 1.0, (4.0, -0.1), &none, 0.05, &typed("3", "", false), &References::default()).unwrap();
        assert!((p.offset - 0.5 - (3.0 - other.half)).abs() < 1e-9, "{p:?}");
        // The free end has no join: the far field still measures to it.
        let p = place(g, 1.0, (1.0, 0.1), &none, 0.05, &typed("", "2", true), &References::default()).unwrap();
        assert!((p.offset - 3.5).abs() < 1e-9, "{p:?}");
    }

    #[test]
    fn centers_and_edges_snap_to_lines_across_the_wall() {
        let g = wall();
        // A window's axis drawn across the wall, past both faces, at x = 2.
        let f = CadSnap { lines: vec![(DVec2::new(2.0, -0.6), DVec2::new(2.0, 0.6))], ..Default::default() };
        let p = place(&g, 1.0, (2.03, 0.05), &f, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 2.0).abs() < 1e-9);
        assert_eq!(p.snapped.map(|s| s.part), Some(Part::Center));
        // The cursor half a width further: the edge toward the start lines up.
        let p = place(&g, 1.0, (2.52, 0.05), &f, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 2.5).abs() < 1e-9);
        assert_eq!(p.snapped.map(|s| s.part), Some(Part::StartEdge));
        // Lines along the wall (its faces in the drawing) are no snaps.
        let faces = CadSnap { lines: vec![(DVec2::new(0.0, 0.1), DVec2::new(6.0, 0.1))], ..Default::default() };
        let p = place(&g, 1.0, (2.03, 0.05), &faces, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!(p.snapped.is_none());
        // A typed distance wins over snaps.
        let p = place(&g, 1.0, (2.03, 0.05), &f, 0.05, &typed("3", "", false), &References::default()).unwrap();
        assert!((p.offset - 3.5).abs() < 1e-9 && p.snapped.is_none());
    }

    #[test]
    fn points_outside_the_wall_snap_the_center() {
        let g = wall();
        // The end of an axis 0.5 m in front of the wall.
        let f = CadSnap { ends: vec![DVec2::new(3.2, 0.6)], ..Default::default() };
        let p = place(&g, 0.8, (3.17, 0.58), &f, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 3.2).abs() < 1e-9);
        assert_eq!(p.snapped.map(|s| s.point), Some(DVec2::new(3.2, 0.6)));
    }

    /// The lines of a plan's underlay (other levels drawn under it) are
    /// snapped to, its own lines are left to the model snaps.
    #[test]
    fn underlay_lines_are_snap_features() {
        use cc_views::{LineStyle, Prim};
        let line = |a: DVec2, b: DVec2| Prim::Line { a, b, style: LineStyle::Faint, element: None, pen: None };
        let mut d = cc_views::Drawing2D::default();
        d.prims.push(line(DVec2::new(2.0, -1.0), DVec2::new(2.0, 1.0)));
        d.prims.push(line(DVec2::new(9.0, -1.0), DVec2::new(9.0, 1.0)));
        d.underlay = 2;
        d.prims.push(line(DVec2::new(2.5, -1.0), DVec2::new(2.5, 1.0)));
        let mut f = CadSnap::default();
        crate::tools::underlay_snap(&d, DVec2::new(2.1, 0.0), 0.6, &mut f);
        assert_eq!(f.lines, vec![(DVec2::new(2.0, -1.0), DVec2::new(2.0, 1.0))]);
        assert_eq!(f.ends.len(), 2);
        assert_eq!(f.mids, vec![DVec2::new(2.0, 0.0)]);
        // A door aimed at it lines up with it.
        let p = place(&wall(), 0.9, (2.04, 0.0), &f, 0.05, &TypedInput::default(), &References::default()).unwrap();
        assert!((p.offset - 2.0).abs() < 1e-9);
    }

    /// Issue #583: a dimension's end dragged to another opening or to a line
    /// across the wall measures from there, and so does a typed distance.
    #[test]
    fn dimensions_measure_to_what_their_ends_were_dragged_to() {
        let mut s = cc_engine::Session::default();
        let wall = cc_engine::commands::create::WallCreate { start: [0.0, 0.0], end: [6.0, 0.0], ..Default::default() };
        s.run(wall).unwrap();
        let id = *s.geometry().walls.keys().next().unwrap();
        s.execute("door_create", serde_json::json!({ "wall": id.0, "offset": 1.0 })).unwrap();
        let g = s.geometry().walls.get(&id).cloned().unwrap();
        let (u0, u1) = (g.openings[0].u0, g.openings[0].u1);
        let none = CadSnap::default();
        let grid = [(DVec2::new(3.0, -2.0), DVec2::new(3.0, 2.0))];
        // The door's far edge, its center, the grid and the wall's end; nothing in between.
        let at = |u: f64| reference_at(&g, 1.0, u, &grid, &none, 0.1);
        assert_eq!(at(u1 + 0.05), Some(u1));
        assert!((at(1.02).unwrap() - (u0 + u1) * 0.5).abs() < 1e-9);
        assert!((at(2.95).unwrap() - 3.0).abs() < 1e-9);
        assert!((at(5.95).unwrap() - 6.0).abs() < 1e-9);
        assert_eq!(at(4.0), None);

        let mut refs = References::default();
        refs.aim(id, 1.0);
        refs.drag = Some((false, at(3.05)));
        refs.release();
        // 0.5 m from the grid to the near edge of a 1 m opening.
        let p = place(&g, 1.0, (5.0, 0.0), &none, 0.05, &typed("0,5", "", false), &refs).unwrap();
        assert!((p.offset - 4.0).abs() < 1e-9, "{p:?}");
        // The other end still measures to the wall's.
        let p = place(&g, 1.0, (5.0, 0.0), &none, 0.05, &typed("", "0,5", true), &refs).unwrap();
        assert!((p.offset - 5.0).abs() < 1e-9, "{p:?}");
        // Dropped over nothing it goes back; another wall starts over.
        let dragged = refs;
        refs.drag = Some((false, None));
        refs.release();
        assert_eq!(refs.ends(&g, 1.0), face_ends(&g, 1.0));
        refs = dragged;
        refs.aim(id, -1.0);
        assert_eq!(refs.start, Some(3.0));
        refs.aim(cc_core::ElementId(id.0 + 1000), 1.0);
        assert_eq!(refs.start, None);
    }
}
