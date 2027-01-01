//! Pipes, conduits and cable trays: each pipe or conduit segment is a
//! cylinder of its type's diameter along its center line, each cable tray an
//! open channel (or a ladder) of its type's section around it, colored by
//! its system. Valves sit on their pipes as a body, a stem and a handwheel
//! or lever.

use crate::Solid;
use cc_core::{Element, ElementId, ElementKind, Project, TrayStyle, ValveKind};
use glam::DVec3;

/// Sides of the polygon approximating a segment's section.
const SIDES: usize = 12;
/// Most rungs drawn on one ladder tray (longer runs get them farther apart).
const MAX_RUNGS: usize = 400;
/// The groove around a corrugated conduit: its width and depth, and the
/// distance from one to the next, as shares of the diameter. Wide and deep
/// enough for its sides to shade apart (see [`Solid::ribbed`]).
const RIB_GROOVE: f64 = 0.6;
const RIB_DEPTH: f64 = 0.1;
const RIB_PITCH: f64 = 1.0;
/// Most grooves on one conduit and, about, in the model: past them they are
/// farther apart, so long and many conduits stay light.
const MAX_RIBS: usize = 120;
const MAX_MODEL_RIBS: usize = 8000;

/// The section of a cable tray run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraySection {
    pub width: f64,
    pub height: f64,
    pub style: TrayStyle,
}

/// A pipe, conduit or cable tray run in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentGeom {
    pub element: ElementId,
    /// Center line ends.
    pub a: DVec3,
    pub b: DVec3,
    /// Outside diameter (cable trays: their width).
    pub diameter: f64,
    /// Cable trays: their section.
    pub tray: Option<TraySection>,
}

impl SegmentGeom {
    pub fn length(&self) -> f64 {
        self.a.distance(self.b)
    }
}

/// A valve in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValveGeom {
    pub element: ElementId,
    /// The pipe it sits on.
    pub host: ElementId,
    pub kind: ValveKind,
    /// Its center, on the pipe's center line.
    pub point: DVec3,
    /// Unit direction of the pipe (start to end).
    pub dir: DVec3,
    /// Unit direction of the stem, square to the pipe: [`section_frame`]'s
    /// up turned about the pipe by the valve's rotation.
    pub up: DVec3,
    /// The pipe's diameter.
    pub diameter: f64,
}

/// The run of a pipe, conduit or cable tray element (`None` for other
/// elements or a degenerate run).
pub fn segment_geom(project: &Project, e: &Element) -> Option<SegmentGeom> {
    let s = e.as_segment()?;
    let ty = project.element_type(e.type_id)?;
    let (diameter, tray) = match &e.kind {
        ElementKind::CableTray(_) => {
            let (width, height, style) = ty.tray_section()?;
            (width, Some(TraySection { width, height, style }))
        }
        _ => (ty.diameter()?, None),
    };
    let (a, b) = s.points(project.level_elevation(e.level));
    (a.distance(b) > 1e-6 && a.is_finite() && b.is_finite() && diameter.is_finite() && diameter > 0.0)
        .then_some(SegmentGeom { element: e.id, a, b, diameter, tray })
}

/// The valve element `e` placed on its pipe (`None` for other elements, or
/// when its pipe has no run).
pub fn valve_geom(project: &Project, e: &Element) -> Option<ValveGeom> {
    let ElementKind::Valve(v) = &e.kind else { return None };
    let kind = project.element_type(e.type_id)?.valve_kind()?;
    let (host, run) = project.valve_host(v)?;
    let pipe = segment_geom(project, host)?;
    let dir = (pipe.b - pipe.a).try_normalize()?;
    let point = v.point(run, project.level_elevation(host.level));
    let up = stem(dir, v.rotation_deg);
    point.is_finite().then_some(ValveGeom {
        element: e.id,
        host: host.id,
        kind,
        point,
        dir,
        up,
        diameter: pipe.diameter,
    })
}

/// The direction of the stem of a valve on a pipe along `dir` (a unit
/// vector), turned `rotation_deg` about it: counterclockwise seen against
/// the pipe's direction, from straight up (from +Y on a riser).
pub fn stem(dir: DVec3, rotation_deg: f64) -> DVec3 {
    let (side, up) = section_frame(dir);
    let (sin, cos) = if rotation_deg.is_finite() { rotation_deg.to_radians().sin_cos() } else { (0.0, 1.0) };
    (up * cos - side * sin).normalize_or(up)
}

/// The [`SIDES`] points around `c` at `r` from `axis` (a unit vector).
fn ring(c: DVec3, axis: DVec3, r: f64) -> Vec<DVec3> {
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    (0..SIDES)
        .map(|i| {
            let t = i as f64 / SIDES as f64 * std::f64::consts::TAU;
            c + (u * t.cos() + v * t.sin()) * r
        })
        .collect()
}

/// The faces of a closed frustum from `a` (radius `ra`) to `b` (radius `rb`).
pub fn frustum(a: DVec3, b: DVec3, ra: f64, rb: f64) -> Vec<Vec<DVec3>> {
    let Some(axis) = (b - a).try_normalize() else { return Vec::new() };
    let (bottom, top) = (ring(a, axis, ra), ring(b, axis, rb));
    let mut faces = Vec::with_capacity(SIDES + 2);
    // Caps wound to face outwards: the bottom against the axis, the top along it.
    faces.push(bottom.iter().rev().copied().collect());
    faces.push(top.clone());
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        faces.push(vec![bottom[i], bottom[j], top[j], top[i]]);
    }
    faces
}

/// The faces of a closed cylinder of `radius` from `a` to `b`.
pub fn cylinder(a: DVec3, b: DVec3, radius: f64) -> Vec<Vec<DVec3>> {
    frustum(a, b, radius, radius)
}

/// How many grooves a corrugated conduit `length` long gets by its own
/// size; none when it is too short for one.
fn rib_count(length: f64, diameter: f64) -> usize {
    if !(length.is_finite() && diameter > 0.0 && length > diameter * RIB_PITCH) {
        return 0;
    }
    ((length / (diameter * RIB_PITCH)).floor() as usize).min(MAX_RIBS)
}

/// The faces of a corrugated conduit from `a` to `b`: a closed cylinder with
/// `ribs` grooves around it, evenly spaced.
pub fn corrugated(a: DVec3, b: DVec3, diameter: f64, ribs: usize) -> Vec<Vec<DVec3>> {
    let Some(axis) = (b - a).try_normalize() else { return Vec::new() };
    let r = diameter * 0.5;
    if ribs == 0 {
        return cylinder(a, b, r);
    }
    let step = a.distance(b) / ribs as f64;
    let half = (diameter * RIB_GROOVE * 0.5).min(step * 0.5);
    let bottom = r - diameter * RIB_DEPTH;
    // Stations along the run with their radius: a groove in the middle of each step.
    let mut stations = vec![(0.0, r)];
    for i in 0..ribs {
        let c = (i as f64 + 0.5) * step;
        stations.extend([(c - half, r), (c, bottom), (c + half, r)]);
    }
    stations.push((step * ribs as f64, r));
    stations.dedup_by(|y, x| (y.0 - x.0).abs() < 1e-6);
    let rings: Vec<Vec<DVec3>> = stations.iter().map(|&(t, r)| ring(a + axis * t, axis, r)).collect();
    let mut faces = Vec::with_capacity(rings.len() * SIDES + 2);
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        faces.push(first.iter().rev().copied().collect());
        faces.push(last.clone());
    }
    for (x, y) in rings.iter().zip(rings.iter().skip(1)) {
        faces.extend((0..SIDES).map(|i| {
            let j = (i + 1) % SIDES;
            vec![x[i], x[j], y[j], y[i]]
        }));
    }
    faces
}

/// A frame across `axis`: `side` to the left of a horizontal run and `up`
/// above it (`side × up = axis`); vertical runs take the X axis as side.
pub fn section_frame(axis: DVec3) -> (DVec3, DVec3) {
    let side = DVec3::Z.cross(axis).try_normalize().unwrap_or_else(|| DVec3::Y.cross(axis).normalize_or(DVec3::X));
    (side, axis.cross(side))
}

/// The faces of a box from `a` to `b` whose section spans `s0..s1` along
/// `side` and `u0..u1` along `up` (a frame from [`section_frame`]).
fn bar(a: DVec3, b: DVec3, (side, up): (DVec3, DVec3), [s0, s1, u0, u1]: [f64; 4]) -> Vec<Vec<DVec3>> {
    let corners = |c: DVec3| -> Vec<DVec3> {
        [(s0, u0), (s1, u0), (s1, u1), (s0, u1)].iter().map(|(s, u)| c + side * *s + up * *u).collect()
    };
    let (bottom, top) = (corners(a), corners(b));
    let mut faces = Vec::with_capacity(6);
    faces.push(bottom.iter().rev().copied().collect());
    faces.push(top.clone());
    for i in 0..4 {
        let j = (i + 1) % 4;
        faces.push(vec![bottom[i], bottom[j], top[j], top[i]]);
    }
    faces
}

/// Thickness of a tray's sheet for a section `height` tall.
pub fn tray_sheet(height: f64) -> f64 {
    (height * 0.06).clamp(0.0015, 0.006)
}

/// The section of a tray as an open channel, counter-clockwise in
/// (`side`, `up`) coordinates of [`section_frame`] around its center line.
pub fn tray_profile(t: TraySection) -> Vec<glam::DVec2> {
    use glam::DVec2 as P;
    let (w, h, k) = (t.width * 0.5, t.height * 0.5, tray_sheet(t.height));
    vec![
        P::new(-w, h),
        P::new(-w, -h),
        P::new(w, -h),
        P::new(w, h),
        P::new(w - k, h),
        P::new(w - k, -h + k),
        P::new(-w + k, -h + k),
        P::new(-w + k, h),
    ]
}

/// The faces of a cable tray of section `t` from `a` to `b` (center line in
/// the middle of the section): two side rails and a bottom, or rungs for a
/// ladder.
pub fn tray(a: DVec3, b: DVec3, t: TraySection) -> Vec<Vec<DVec3>> {
    let Some(axis) = (b - a).try_normalize() else { return Vec::new() };
    let f = section_frame(axis);
    let (w, h, k) = (t.width * 0.5, t.height * 0.5, tray_sheet(t.height));
    let mut faces = bar(a, b, f, [w - k, w, -h, h]);
    faces.extend(bar(a, b, f, [-w, -w + k, -h, h]));
    match t.style {
        TrayStyle::SolidBottom | TrayStyle::Perforated => faces.extend(bar(a, b, f, [-w + k, w - k, -h, -h + k])),
        TrayStyle::Ladder => {
            let length = a.distance(b);
            let rung = 0.03_f64.min(length * 0.5);
            let count = ((length / cc_core::mep::TRAY_RUNG_SPACING).floor() as usize).clamp(1, MAX_RUNGS);
            let step = length / count as f64;
            for i in 0..count {
                let c = a + axis * (step * (i as f64 + 0.5));
                faces.extend(bar(c - axis * rung * 0.5, c + axis * rung * 0.5, f, [-w + k, w - k, -h, -h + 2.0 * k]));
            }
        }
    }
    faces
}

/// The faces of a valve: a body narrowing to its middle along the pipe and,
/// except for check valves, a stem with a handwheel (or a lever on ball valves).
pub fn valve(v: &ValveGeom) -> Vec<Vec<DVec3>> {
    let d = v.diameter;
    let half = d * 1.2;
    let (a, b) = (v.point - v.dir * half, v.point + v.dir * half);
    let mut faces = frustum(a, v.point, d * 0.8, d * 0.45);
    faces.extend(frustum(v.point, b, d * 0.45, d * 0.8));
    let (side, up) = (v.up.cross(v.dir), v.up);
    match v.kind {
        ValveKind::Globe => faces.extend(cylinder(v.point - up * d * 0.6, v.point + up * d * 0.6, d * 0.6)),
        ValveKind::Ball => faces.extend(bar(
            v.point - v.dir * d * 0.5,
            v.point + v.dir * d * 0.5,
            (side, up),
            [-d * 0.55, d * 0.55, -d * 0.55, d * 0.55],
        )),
        ValveKind::Gate | ValveKind::Check => {}
    }
    if v.kind.has_handle() {
        let top = v.point + up * d * 1.4;
        faces.extend(cylinder(v.point, top, d * 0.12));
        match v.kind {
            // A lever along the pipe.
            ValveKind::Ball => {
                faces.extend(bar(top, top + v.dir * d * 2.0, (side, up), [-d * 0.1, d * 0.1, 0.0, d * 0.1]))
            }
            _ => faces.extend(cylinder(top, top + up * d * 0.15, d * 0.75)),
        }
    }
    faces
}

impl crate::ModelGeometry {
    pub(crate) fn build_mep(&mut self, project: &Project) {
        let runs: Vec<(&Element, SegmentGeom)> =
            project.elements.values().filter_map(|e| Some((e, segment_geom(project, e)?))).collect();
        // Corrugated conduits share the grooves the model can take.
        let ribs = |e: &Element, g: &SegmentGeom| match project.element_type(e.type_id).map(|t| &t.data) {
            Some(cc_core::TypeData::Conduit { flexible: true, .. }) => rib_count(g.length(), g.diameter),
            _ => 0,
        };
        let total: usize = runs.iter().map(|(e, g)| ribs(e, g)).sum();
        let share = total.div_ceil(MAX_MODEL_RIBS).max(1);
        for (e, g) in runs {
            let mut solid = Solid::new(e.id, e.category(), project.system_color(e));
            match g.tray {
                Some(t) => solid.add_polygons(tray(g.a, g.b, t)),
                None => match ribs(e, &g) / share {
                    0 => solid.add_polygons(cylinder(g.a, g.b, g.diameter * 0.5)),
                    n => {
                        solid.add_polygons(corrugated(g.a, g.b, g.diameter, n));
                        solid.ribbed = true;
                    }
                },
            }
            // The facets of round runs are one smooth surface: no lines between them in views.
            solid.smooth_curved(0);
            self.solids.push(solid);
            self.segments.insert(e.id, g);
        }
        for e in project.elements.values() {
            let Some(v) = valve_geom(project, e) else { continue };
            let mut solid = Solid::new(e.id, e.category(), project.system_color(e));
            solid.add_polygons(valve(&v));
            solid.smooth_curved(0);
            self.solids.push(solid);
            self.valves.insert(e.id, v);
        }
        self.mep = crate::mep_net::MepNetwork::build(project, &self.segments, &self.valves);
        for f in &self.mep.fittings {
            let Some(e) = f.runs.first().and_then(|id| project.element(*id)) else { continue };
            let mut solid = Solid::new(e.id, e.category(), project.system_color(e));
            if let Some(t) = self.segments.get(&e.id).and_then(|g| g.tray) {
                // Trays: a bottom plate as wide as the widest branch, along the first one.
                let Some(&(dir, w)) = f.branches.first() else { continue };
                let w = f.diameter().max(w) * 0.5;
                let k = tray_sheet(t.height);
                let h = t.height * 0.5;
                let (a, b) = (f.point - dir * w, f.point + dir * w);
                solid.add_polygons(bar(a, b, section_frame(dir), [-w, w, -h, -h + k]));
            } else if let Some(m) = f.catalog.as_ref().filter(|m| !m.pieces.is_empty()) {
                // Pipe fittings of the catalog: each piece's body.
                for b in m.pieces.iter().flat_map(|p| &p.bodies) {
                    solid.add_polygons(cylinder(b.a, b.b, b.radius));
                }
            } else {
                // Pipes and conduits: a socket a little wider than the pipe on each branch, part of the first
                // run; an elbow's two close its outer corner.
                let turn = match f.branches[..] {
                    [(x, _), (y, _)] => 180.0 - x.angle_between(y).to_degrees(),
                    _ => 0.0,
                };
                for &(dir, d) in &f.branches {
                    let back = crate::fitting_catalog::corner_back(turn, d * 0.6);
                    solid.add_polygons(cylinder(f.point - dir * back, f.point + dir * (d * 0.8), d * 0.6));
                }
            }
            solid.smooth_curved(0);
            self.solids.push(solid);
        }
        self.pipe_cuts = pipe_cut_lengths(&self.mep, &self.segments);
    }

    /// The cut length of pipe `id`: its length less the laying lengths of
    /// the catalog fittings on it (None when it is not a pipe run).
    pub fn pipe_cut_length(&self, id: ElementId) -> Option<f64> {
        self.pipe_cuts.get(&id).copied()
    }
}

/// Each pipe run's length less the laying lengths of the matched (or
/// composite) catalog fittings at its ends and on its middle, never below
/// zero. Pipe bodies still run to the nodes; only the takeoff changes.
pub fn pipe_cut_lengths(
    net: &crate::mep_net::MepNetwork,
    segments: &std::collections::BTreeMap<ElementId, SegmentGeom>,
) -> std::collections::BTreeMap<ElementId, f64> {
    let mut cuts: std::collections::BTreeMap<ElementId, f64> =
        segments.iter().filter(|(_, g)| g.tray.is_none()).map(|(id, g)| (*id, g.length())).collect();
    for f in net.fittings.iter().filter(|f| f.category == cc_core::Category::Pipe) {
        let Some(m) = f.catalog.as_ref().filter(|m| !m.is_missing()) else { continue };
        for (run, laying) in f.branch_runs.iter().zip(&m.laying) {
            if let Some(c) = cuts.get_mut(run) {
                *c = (*c - laying).max(0.0);
            }
        }
    }
    cuts
}

/// The pieces each pipe run is cut into: the stretches between the fittings
/// on its middle (tees, crosses), each less the laying lengths of the catalog
/// fittings at its ends. They add up to [`pipe_cut_lengths`].
pub fn pipe_pieces(
    net: &crate::mep_net::MepNetwork,
    segments: &std::collections::BTreeMap<ElementId, SegmentGeom>,
) -> std::collections::BTreeMap<ElementId, Vec<f64>> {
    /// Fittings nearer than this to an end, or to each other, are at one place (meters).
    const SAME: f64 = 1e-3;
    // Along each run: where its fittings are, and what they take of it on
    // which side (+1: of the stretch after it, -1: of the one before).
    let mut on: std::collections::BTreeMap<ElementId, Vec<(f64, f64, f64)>> = Default::default();
    for f in net.fittings.iter().filter(|f| f.category == cc_core::Category::Pipe) {
        let laying = f.catalog.as_ref().filter(|m| !m.is_missing()).map(|m| m.laying.as_slice()).unwrap_or_default();
        for (i, (run, (dir, _))) in f.branch_runs.iter().zip(&f.branches).enumerate() {
            let Some(g) = segments.get(run) else { continue };
            let Some(u) = (g.b - g.a).try_normalize() else { continue };
            let at = (f.point - g.a).dot(u);
            let side = if dir.dot(u) >= 0.0 { 1.0 } else { -1.0 };
            on.entry(*run).or_default().push((at, side, laying.get(i).copied().unwrap_or(0.0)));
        }
    }
    segments
        .iter()
        .filter(|(_, g)| g.tray.is_none())
        .map(|(id, g)| {
            let length = g.length();
            let fittings = on.remove(id).unwrap_or_default();
            let mut stops: Vec<f64> =
                fittings.iter().map(|f| f.0).filter(|at| *at > SAME && *at < length - SAME).collect();
            stops.sort_by(f64::total_cmp);
            stops.dedup_by(|a, b| (*a - *b).abs() <= SAME);
            stops.insert(0, 0.0);
            stops.push(length);
            let pieces = stops.windows(2).filter_map(|w| {
                let (from, to) = (*w.first()?, *w.get(1)?);
                let taken: f64 = fittings
                    .iter()
                    .filter(|(at, side, _)| {
                        let end = if *side > 0.0 { from } else { to };
                        (at - end).abs() <= SAME
                    })
                    .map(|f| f.2)
                    .sum();
                Some((to - from - taken).max(0.0))
            });
            (*id, pieces.collect())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cylinder_is_closed_with_outward_faces() {
        let (a, b) = (DVec3::ZERO, DVec3::new(2.0, 0.0, 1.0));
        let mut s = Solid::new(ElementId(1), cc_core::Category::Pipe, [0, 0, 0]);
        s.add_polygons(cylinder(a, b, 0.05));
        assert_eq!(s.faces.len(), SIDES + 2);
        // The polygon's area times the length.
        let n = SIDES as f64;
        let area = 0.5 * n * 0.05 * 0.05 * (std::f64::consts::TAU / n).sin();
        assert!((s.volume() - area * a.distance(b)).abs() < 1e-9, "{}", s.volume());
    }

    #[test]
    fn solid_bottom_tray_is_a_channel_of_its_section() {
        let t = TraySection { width: 0.3, height: 0.1, style: TrayStyle::SolidBottom };
        for b in [DVec3::new(4.0, 0.0, 0.0), DVec3::new(0.0, 0.0, 3.0), DVec3::new(3.0, 4.0, 1.0)] {
            let mut s = Solid::new(ElementId(1), cc_core::Category::CableTray, [0, 0, 0]);
            s.add_polygons(tray(DVec3::ZERO, b, t));
            let k = tray_sheet(t.height);
            // Two sides and the bottom between them, along the whole run.
            let area = 2.0 * k * t.height + (t.width - 2.0 * k) * k;
            assert!((s.volume() - area * b.length()).abs() < 1e-9, "{} vs {}", s.volume(), area * b.length());
        }
        // The open top: the highest point of a horizontal run is the top of its sides.
        let faces = tray(DVec3::ZERO, DVec3::X, t);
        let top = faces.iter().flatten().map(|p| p.z).fold(f64::MIN, f64::max);
        assert!((top - 0.05).abs() < 1e-12);
    }

    #[test]
    fn ladder_rungs_are_bounded() {
        let t = TraySection { width: 0.3, height: 0.1, style: TrayStyle::Ladder };
        // Two rails, a rung every 0.3 m: 10 on 3 m, at most MAX_RUNGS on a long run.
        assert_eq!(tray(DVec3::ZERO, DVec3::new(3.0, 0.0, 0.0), t).len(), 6 * (2 + 10));
        assert_eq!(tray(DVec3::ZERO, DVec3::new(1e6, 0.0, 0.0), t).len(), 6 * (2 + MAX_RUNGS));
    }

    /// Issue #680: flexible conduits are corrugated, without lines between
    /// their ribs; rigid ones stay smooth cylinders.
    #[test]
    fn flexible_conduits_are_corrugated() {
        let (a, b) = (DVec3::ZERO, DVec3::new(3.0, 0.0, 0.0));
        let solid = |faces: Vec<Vec<DVec3>>, ribbed: bool| {
            let mut s = Solid::new(ElementId(1), cc_core::Category::Conduit, [0; 3]);
            s.add_polygons(faces);
            s.ribbed = ribbed;
            s.smooth_curved(0);
            s
        };
        assert_eq!(rib_count(3.0, 0.025), 120);
        assert_eq!((rib_count(0.02, 0.025), rib_count(f64::NAN, 0.025), rib_count(1.0, 0.0)), (0, 0, 0));
        assert_eq!(rib_count(1e6, 0.025), MAX_RIBS);
        let (plain, ribs) = (solid(cylinder(a, b, 0.0125), false), solid(corrugated(a, b, 0.025, 120), true));
        assert!(ribs.faces.len() > 120 * SIDES, "{}", ribs.faces.len());
        assert!(ribs.volume() > 0.0 && ribs.volume() < plain.volume(), "closed and turned outwards");
        let length = |s: &Solid| s.feature_edges().iter().flatten().map(|(a, b)| a.distance(*b)).sum::<f64>();
        assert!((length(&ribs) - length(&plain)).abs() < 1e-6, "only the ends are outlined");
        // The two sides of a groove shade apart.
        let normals: Vec<f64> = ribs.vertex_normals().iter().skip(2).flatten().map(|n| n.x).collect();
        assert!(normals.iter().any(|x| *x > 0.2) && normals.iter().any(|x| *x < -0.2));
    }
}
