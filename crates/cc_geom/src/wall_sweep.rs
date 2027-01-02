//! Sweeps on walls ([`cc_core::wall_sweep`]). A molding runs along its
//! wall's face between the wall's own corners, stops at the doors, windows
//! and walls in its way, and is mitered with the moldings of the same type
//! and height it meets on other walls. A reveal is cut out of the wall's
//! body: the wall's solid is carved, and what it takes leaves the wall's
//! volume.

use crate::profile_sweep::{SweepMesh, sweep_profile};
use crate::{Face, ModelGeometry, Solid, WallGeom, csg};
use cc_core::arc::Arc;
use cc_core::profile_sweep::Sweep;
use cc_core::wall_sweep::SweepHost;
use cc_core::{Category, Element, ElementId, ElementKind, ElementTypeId, PhaseId, Project};
use glam::{DVec2, DVec3};

/// Ends of moldings closer than this meet.
const MEET: f64 = 1e-3;
/// How far a reveal's cutter stands out of the face it opens, meters.
const CLEARANCE: f64 = 0.005;

/// A sweep on a wall, as built.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WallSweepGeom {
    /// The pieces, between what interrupts them. Those of a reveal are the
    /// bodies that cut the wall: they stand out of its face a little.
    pub meshes: Vec<SweepMesh>,
    /// The length along the wall's face, interruptions left out.
    pub length: f64,
    /// What a reveal takes out of its wall, cubic meters.
    pub cut: f64,
}

/// A stretch of a molding, walked with the wall on the right.
struct Run {
    element: ElementId,
    key: (ElementTypeId, PhaseId, bool),
    z: f64,
    start: DVec2,
    end: DVec2,
    bulge: f64,
    /// The directions it leaves its start and arrives at its end in.
    tangents: (DVec2, DVec2),
}

impl Run {
    /// The stretch from `u0` to `u1` of the face at `v` of `wall`, walked
    /// with the wall on the right.
    fn on(wall: &WallGeom, v: f64, (u0, u1): (f64, f64)) -> (DVec2, DVec2, f64) {
        let bulge = wall.arc.map_or(0.0, |a| (a.sweep * (u1 - u0) / a.length().max(1e-9) * 0.25).tan());
        let (a, b) = (wall.world(u0, v), wall.world(u1, v));
        if v < 0.0 { (b, a, -bulge) } else { (a, b, bulge) }
    }

    fn sweep(&self) -> Sweep {
        let bulges = if self.bulge == 0.0 { Vec::new() } else { vec![self.bulge] };
        Sweep { path: vec![self.start, self.end], closed: false, base_offset: 0.0, flip: false, bulges, host: None }
    }
}

/// `profile` with its edges on the wall's face (x = 0) moved out of it by
/// [`CLEARANCE`], so that the cut opens the face cleanly.
fn standing_out(profile: &[DVec2]) -> Vec<DVec2> {
    let mut out = Vec::with_capacity(profile.len() + 4);
    for (i, a) in profile.iter().enumerate() {
        out.push(*a);
        let b = profile[(i + 1) % profile.len()];
        if a.x.abs() < 1e-6 && b.x.abs() < 1e-6 && a.distance(b) > 1e-9 {
            out.extend([DVec2::new(CLEARANCE, a.y), DVec2::new(CLEARANCE, b.y)]);
        }
    }
    out
}

/// The parts of `parts` outside `cut`.
fn without(parts: Vec<(f64, f64)>, cut: (f64, f64)) -> Vec<(f64, f64)> {
    parts.into_iter().flat_map(|(a, b)| [(a, b.min(cut.0)), (a.max(cut.1), b)]).filter(|(a, b)| b - a > 1e-6).collect()
}

fn extent(profile: &[DVec2]) -> (f64, f64) {
    profile.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)))
}

impl ModelGeometry {
    /// The sweeps on walls, and the reveals cut out of their walls.
    pub(crate) fn build_wall_sweeps(&mut self, project: &Project) {
        let hosted: Vec<(&Element, &Sweep, SweepHost)> = project
            .elements
            .values()
            .filter_map(|e| match &e.kind {
                ElementKind::Sweep(s) => Some((e, s, s.host?)),
                _ => None,
            })
            .collect();
        if hosted.is_empty() {
            return;
        }
        self.solid_index = crate::build::SolidIndex::new(&self.solids);
        let mut runs: Vec<Run> = Vec::new();
        for (e, sweep, host) in hosted {
            let Some(wall) = self.walls.get(&host.wall).filter(|w| w.curtain.is_none() && w.spline.is_none()) else {
                continue;
            };
            let Some(profile) = sweep_profile(project, e, sweep) else { continue };
            let z = project.level_elevation(e.level) + sweep.base_offset;
            let side = if host.right { -1.0 } else { 1.0 };
            let v = side * wall.half;
            let (u0, u1) =
                if host.right { (wall.start_ext.1, wall.end_ext.1) } else { (wall.start_ext.0, wall.end_ext.0) };
            if u1 - u0 < 1e-6 {
                continue;
            }
            let parts = wall.face_segments(side, u0, u1);
            if host.reveal {
                self.carve_reveal(e.id, host, (v, z), (u0, u1), &parts, &profile);
                continue;
            }
            let (lo, hi) = extent(&profile);
            let holes = (wall.openings.iter().map(|o| (o.u0, o.u1, o.z0, o.z1)))
                .chain(wall.recesses.iter().filter(|r| r.side == side).map(|r| (r.u0, r.u1, r.z0, r.z1)))
                .filter(|(_, _, z0, z1)| *z0 < z + hi - 1e-6 && z + lo < *z1 - 1e-6);
            let parts = holes.fold(parts, |parts, (a, b, ..)| without(parts, (a, b)));
            for part in parts {
                let (start, end, bulge) = Run::on(wall, v, part);
                let tangents = match Arc::from_bulge(start, end, bulge) {
                    Some(arc) => (arc.tangent(0.0), arc.tangent(arc.length())),
                    None => {
                        let d = (end - start).normalize_or_zero();
                        (d, d)
                    }
                };
                let key = (e.type_id, e.phase_created, sweep.flip);
                runs.push(Run { element: e.id, key, z, start, end, bulge, tangents });
            }
        }
        for (i, run) in runs.iter().enumerate() {
            let meets = |other: &&Run| other.key == run.key && (other.z - run.z).abs() < MEET;
            let others = || runs.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, r)| r).filter(meets);
            let before = others().find(|o| o.end.distance(run.start) < MEET).map(|o| o.tangents.1);
            let after = others().find(|o| o.start.distance(run.end) < MEET).map(|o| o.tangents.0);
            let Some(e) = project.element(run.element) else { continue };
            let sweep = run.sweep();
            let Some(mesh) = crate::profile_sweep::mitered_mesh(project, e, &sweep, run.z, (before, after)) else {
                continue;
            };
            let g = self.wall_sweeps.entry(run.element).or_default();
            g.length += sweep.length();
            g.meshes.push(mesh);
        }
    }

    /// Cut reveal `id` out of its wall: `profile` carried along the parts
    /// `parts` of the face at `v`, at height `z`; where the face ends (at
    /// `ends`) it runs on, through the corner.
    fn carve_reveal(
        &mut self,
        id: ElementId,
        host: SweepHost,
        (v, z): (f64, f64),
        ends: (f64, f64),
        parts: &[(f64, f64)],
        profile: &[DVec2],
    ) {
        let Some(wall) = self.walls.get(&host.wall).cloned() else { return };
        // Past a mitered corner the wall is longer inside than at its face.
        let on = (wall.start_ext.0 - wall.start_ext.1).abs().max((wall.end_ext.0 - wall.end_ext.1).abs());
        let on = on + CLEARANCE;
        let profile = standing_out(profile);
        let (lo, hi) = extent(&profile);
        let mut g = WallSweepGeom::default();
        for &(a, b) in parts {
            g.length += wall.arc.map_or(b - a, |arc| (b - a) * arc.radius_at(v) / arc.radius.max(1e-9));
            let a = if (a - ends.0).abs() < 1e-6 { a - on } else { a };
            let b = if (b - ends.1).abs() < 1e-6 { b + on } else { b };
            let (start, end, bulge) = Run::on(&wall, v, (a, b));
            let bulges = if bulge == 0.0 { Vec::new() } else { vec![bulge] };
            let sweep =
                Sweep { path: vec![start, end], closed: false, base_offset: 0.0, flip: true, bulges, host: None };
            g.meshes.extend(crate::profile_sweep::mesh_along(&sweep, z, &profile, (None, None)));
        }
        let cutters: Vec<Vec<Vec<DVec3>>> = g.meshes.iter().map(|m| m.faces.clone()).collect();
        if let Some(body) = self.closed_meshes(host.wall).into_iter().next() {
            g.cut = self.deduct_from_wall(host.wall, &body, &cutters);
            let positions = self.solid_index.get(&self.solids, host.wall).map(<[usize]>::to_vec).unwrap_or_default();
            for i in positions {
                let Some(solid) = self.solids.get_mut(i).filter(|s| s.element == host.wall && !s.secondary) else {
                    continue;
                };
                for cutter in &cutters {
                    carve(solid, &body, cutter);
                }
            }
        }
        // Picked in elevations by its outline, as a niche is.
        if wall.arc.is_none() && hi > lo {
            let normal = wall.normal * v.signum();
            for &(a, b) in parts {
                let at = |u: f64, z: f64| (wall.world(u, v) + normal * crate::build::SYMBOL_OFFSET).extend(z);
                self.opening_symbols.push(crate::OpeningSymbol {
                    element: id,
                    outline: [at(a, z + lo), at(b, z + lo), at(b, z + hi), at(a, z + hi)],
                    normal: normal.extend(0.0),
                    lines: Vec::new(),
                });
            }
        }
        self.wall_sweeps.insert(id, g);
    }

    /// Take what `cutters` share with `body`, the closed body of wall
    /// `wall`, off the wall's volume and its layers'. Returns how much.
    pub(crate) fn deduct_from_wall(
        &mut self,
        wall: ElementId,
        body: &[Vec<DVec3>],
        cutters: &[Vec<Vec<DVec3>>],
    ) -> f64 {
        let mut shared = 0.0;
        let mut by_layer: Vec<f64> = Vec::new();
        for cutter in cutters.iter().filter(|c| csg::bounds_overlap(body, c)) {
            let Some(common) = csg::intersect(body, cutter) else { continue };
            let mut s = Solid::new(wall, Category::Wall, [0, 0, 0]);
            s.add_polygons(common);
            let volume = s.volume().max(0.0);
            shared += volume;
            if let Some(wall) = self.walls.get(&wall) {
                let parts = wall.split_by_layer(&s, volume);
                by_layer.resize(by_layer.len().max(parts.len()), 0.0);
                by_layer.iter_mut().zip(parts).for_each(|(sum, part)| *sum += part);
            }
        }
        let taken = self.join_deductions.entry(wall).or_default();
        taken.volume += shared;
        taken.layers.resize(taken.layers.len().max(by_layer.len()), 0.0);
        taken.layers.iter_mut().zip(by_layer).for_each(|(sum, part)| *sum += part);
        shared
    }
}

/// Cut `cutter` out of a wall's solid, which is open at its joints: its
/// faces lose what lies in the cutter, and the cutter's faces inside
/// `body`, the wall's closed body, line the cut. Past the budget the solid
/// stays whole.
fn carve(solid: &mut Solid, body: &[Vec<DVec3>], cutter: &[Vec<DVec3>]) {
    if !csg::bounds_overlap(body, cutter) {
        return;
    }
    let Some(lining) = csg::inside(cutter, body) else { return };
    let mut faces = Vec::with_capacity(solid.faces.len() + lining.len());
    for face in &solid.faces {
        let outward = face.outward();
        if !csg::bounds_overlap(std::slice::from_ref(&outward), cutter) {
            faces.push(face.clone());
            continue;
        }
        let Some(rest) = csg::outside(std::slice::from_ref(&outward), cutter) else { return };
        faces.extend(rest.into_iter().filter_map(Face::of_polygon).map(|f| Face { smooth: face.smooth, ..f }));
    }
    for mut f in lining {
        f.reverse();
        faces.extend(Face::of_polygon(f));
    }
    solid.faces = faces;
}
