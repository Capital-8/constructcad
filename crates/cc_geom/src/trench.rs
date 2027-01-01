//! Trenches (`cc_core::trench`, issue #690): where they run, how wide and
//! deep they are, and their volumes, from the pipes in them and the ground
//! over them.
//!
//! A trench is a set of straight legs. The pipes that run side by side,
//! near enough for their trenches to overlap, share a leg; a leg ends where
//! one of them does. Its bottom falls evenly from end to end, below every
//! pipe in it, and its sides go up to the ground.
//!
//! Volumes are exact for the terrain's triangles: over a triangle the ground,
//! the sides and the tops of the layers are planes, so the triangle is cut
//! where they meet and each piece is a prism. Where two legs of one width
//! meet at a corner, what they share on the inside of it is what they leave
//! out on the outside, so the sum of the legs is the trench's; a leg that
//! branches off another starts at its side.

use crate::buried::{ground_profile, simplified};
use crate::{ModelGeometry, polygon};
use cc_core::trench::{Trench, TrenchSpec};
use cc_core::{Element, ElementId, ElementKind, Project, TypeData};
use glam::{DVec2, DVec3};

/// Pipes turned less than this from one another run side by side (sine).
const PARALLEL: f64 = 0.02;
/// How far the bottom of a trench along a path may stray from its depth, meters.
const TOLERANCE: f64 = 0.02;
/// Legs shorter than this are none, meters.
const SHORT: f64 = 1e-3;
/// Most legs of one trench.
const MAX_LEGS: usize = 10_000;
/// Spacing of the points along a sloped side's top edge, meters, and the most of them in a leg.
const EDGE_STEP: f64 = 1.0;
const MAX_EDGE_STEPS: f64 = 200.0;
/// Most points of the outline's union.
const MAX_OUTLINE: usize = 50_000;

/// Something about a trench the user should know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrenchWarning {
    /// Part of it is off the terrain: it is measured to its level there.
    OffTerrain,
    /// The bottom is narrower than its pipes and their spacing.
    Narrow,
    /// Part of its pipes stands out of the ground.
    Exposed,
}

impl TrenchWarning {
    /// A stable code (engine output and translation keys `trench-warning-<code>`).
    pub fn code(self) -> &'static str {
        match self {
            TrenchWarning::OffTerrain => "off-terrain",
            TrenchWarning::Narrow => "narrow",
            TrenchWarning::Exposed => "exposed",
        }
    }
}

/// The ground over a leg.
#[derive(Debug, Clone, PartialEq)]
enum Ground {
    /// Flat, at an elevation: the trench's level, with no terrain over it.
    Flat(f64),
    /// The terrain's triangles near the leg.
    Surface(Vec<[DVec3; 3]>),
}

/// Volumes of a trench or of one leg, cubic meters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Volumes {
    pub excavation: f64,
    pub bedding: f64,
    /// The selected fill beside and over the pipes, without the pipes.
    pub surround: f64,
    pub backfill: f64,
    /// What the pipes take up.
    pub pipes: f64,
}

/// The layers of a trench, from the bottom up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Bedding,
    Surround,
    Backfill,
}

impl Layer {
    /// Its material in trenches of type `spec`.
    pub fn material(self, spec: &TrenchSpec) -> &str {
        match self {
            Layer::Bedding => &spec.bedding_material,
            Layer::Surround => &spec.surround_material,
            Layer::Backfill => &spec.backfill_material,
        }
    }
}

/// A straight piece of a trench. Elevations are given at its two ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Leg {
    /// Center line of the bottom, in plan.
    pub start: DVec2,
    pub end: DVec2,
    /// Width of the bottom.
    pub width: f64,
    pub bottom: [f64; 2],
    /// Top of the bedding and of the selected fill over it.
    pub bedding: [f64; 2],
    pub surround: [f64; 2],
    /// Horizontal run of the sides per unit of height.
    pub side_run: f64,
    pub pipes: Vec<ElementId>,
    pub volumes: Volumes,
    ground: Ground,
}

/// A built trench.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrenchGeom {
    pub legs: Vec<Leg>,
    /// Length in plan of its legs.
    pub length: f64,
    /// Greatest width of the bottom.
    pub width: f64,
    /// Greatest depth on the center line.
    pub depth: f64,
    pub volumes: Volumes,
    /// The edge of the trench at the ground, and of its bottom where its
    /// sides slope: closed rings in plan.
    pub outline: Vec<Vec<DVec2>>,
    pub bottom_outline: Vec<Vec<DVec2>>,
    /// Elevation of its highest point at the ground.
    pub top_z: f64,
    pub warnings: Vec<TrenchWarning>,
}

/// A point of a leg: along it, to its left, and an elevation. Each function
/// below is linear in them.
type Local = DVec3;

fn along([a, b]: [f64; 2], t: f64) -> f64 {
    a + (b - a) * t
}

/// The part of the convex polygon `poly` where the linear function `f` is not negative.
fn clip(poly: &[Local], f: impl Fn(Local) -> f64) -> Vec<Local> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (i, a) in poly.iter().enumerate() {
        let b = &poly[(i + 1) % poly.len()];
        let (fa, fb) = (f(*a), f(*b));
        if fa >= 0.0 {
            out.push(*a);
        }
        if (fa > 0.0 && fb < 0.0) || (fa < 0.0 && fb > 0.0) {
            out.push(a.lerp(*b, fa / (fa - fb)));
        }
    }
    out
}

/// The integral in plan of the linear function `f` over the convex polygon `poly`.
fn integral(poly: &[Local], f: impl Fn(Local) -> f64) -> f64 {
    let Some(first) = poly.first() else { return 0.0 };
    poly.windows(2)
        .skip(1)
        .map(|w| {
            let area = (w[0] - *first).truncate().perp_dot((w[1] - *first).truncate()).abs() / 2.0;
            area * (f(*first) + f(w[0]) + f(w[1])) / 3.0
        })
        .sum()
}

impl Leg {
    pub fn length(&self) -> f64 {
        self.start.distance(self.end)
    }

    fn direction(&self) -> DVec2 {
        (self.end - self.start).normalize_or(DVec2::X)
    }

    fn local(&self, p: DVec3) -> Local {
        let (dir, d) = (self.direction(), p.truncate() - self.start);
        DVec3::new(d.dot(dir), dir.perp_dot(d), p.z)
    }

    /// The bottom at `s` along the leg.
    fn bottom_at(&self, s: f64) -> f64 {
        along(self.bottom, s / self.length().max(1e-9))
    }

    /// The bottom, or the sides over it, `t` to the left of the center line at `s`.
    fn floor_at(&self, s: f64, t: f64) -> f64 {
        let out = t.abs() - self.width / 2.0;
        match (out <= 1e-9, self.side_run > 0.0) {
            (true, _) => self.bottom_at(s),
            (false, true) => self.bottom_at(s) + out / self.side_run,
            (false, false) => f64::INFINITY,
        }
    }

    /// Half the width at most, at the ground.
    fn reach(&self) -> f64 {
        let top = match &self.ground {
            Ground::Flat(z) => *z,
            Ground::Surface(t) => t.iter().flatten().fold(f64::NEG_INFINITY, |z, p| z.max(p.z)),
        };
        self.width / 2.0 + self.side_run * (top - self.bottom[0].min(self.bottom[1])).max(0.0)
    }

    /// The ground over the leg, in its own coordinates.
    fn ground_pieces(&self) -> Vec<Vec<Local>> {
        let (l, r) = (self.length(), self.reach());
        match &self.ground {
            Ground::Flat(z) => vec![[(0.0, -r), (l, -r), (l, r), (0.0, r)].map(|(s, t)| DVec3::new(s, t, *z)).to_vec()],
            Ground::Surface(triangles) => triangles
                .iter()
                .map(|t| clip(&clip(&t.map(|p| self.local(p)), |p| p.x), |p| l - p.x))
                .filter(|p| p.len() >= 3)
                .collect(),
        }
    }

    /// The volume dug below the plane with elevations `top` at the leg's
    /// ends, or below the ground where that is lower (`None`: the ground alone).
    fn dug(&self, pieces: &[Vec<Local>], top: Option<[f64; 2]>) -> f64 {
        let (half, l) = (self.width / 2.0, self.length().max(1e-9));
        let bottom = |p: Local| self.bottom_at(p.x);
        let mut volume = 0.0;
        for side in [-1.0, 0.0, 1.0] {
            if side != 0.0 && self.side_run <= 0.0 {
                continue;
            }
            // How far out of the bottom's edge, and the floor there.
            let out = |p: Local| side * p.y - half;
            let floor = |p: Local| if side == 0.0 { bottom(p) } else { bottom(p) + out(p) / self.side_run };
            for piece in pieces {
                let piece = match side == 0.0 {
                    true => clip(&clip(piece, |p| half - p.y), |p| half + p.y),
                    false => clip(piece, out),
                };
                let under = |piece: &[Local], z: &dyn Fn(Local) -> f64| {
                    integral(&clip(piece, |p| z(p) - floor(p)), |p| z(p) - floor(p))
                };
                let Some(top) = top else {
                    volume += under(&piece, &|p| p.z);
                    continue;
                };
                let top = |p: Local| along(top, p.x / l);
                volume += under(&clip(&piece, |p| top(p) - p.z), &|p| p.z);
                volume += under(&clip(&piece, |p| p.z - top(p)), &top);
            }
        }
        volume
    }

    /// The ground along the plan line from `a` to `b`: distances from `a` and elevations.
    fn ground_line(&self, a: DVec2, b: DVec2) -> Option<Vec<(f64, f64)>> {
        match &self.ground {
            Ground::Flat(z) => Some(vec![(0.0, *z), (a.distance(b), *z)]),
            Ground::Surface(t) => ground_profile(t, a, b),
        }
    }

    /// How far from the center line the side `side` (1 left, −1 right)
    /// meets the ground at `s` along the leg.
    fn edge(&self, s: f64, side: f64) -> f64 {
        let half = self.width / 2.0;
        if self.side_run <= 0.0 {
            return half;
        }
        let dir = self.direction();
        let at = self.start + dir * s;
        let out = |d: f64| at + dir.perp() * side * d;
        let reach = self.reach().max(half) + 0.01;
        let Some(line) = self.ground_line(out(half), out(reach)) else {
            // Off the terrain: as if the ground went on level from the center.
            let z = self.ground_line(at, at).and_then(|l| l.first().map(|p| p.1)).unwrap_or(self.bottom_at(s));
            return half + self.side_run * (z - self.bottom_at(s)).max(0.0);
        };
        let over = |(d, z): (f64, f64)| z - (self.bottom_at(s) + d / self.side_run);
        if line.first().is_none_or(|p| over(*p) <= 0.0) {
            return half;
        }
        for w in line.windows(2) {
            let (fa, fb) = (over(w[0]), over(w[1]));
            if fb <= 0.0 {
                return half + w[0].0 + (w[1].0 - w[0].0) * fa / (fa - fb).max(1e-12);
            }
        }
        reach
    }

    /// The leg in plan at the ground.
    fn top_ring(&self) -> Vec<DVec2> {
        let l = self.length();
        let steps = if self.side_run > 0.0 { (l / EDGE_STEP).ceil().clamp(1.0, MAX_EDGE_STEPS) as usize } else { 1 };
        let dir = self.direction();
        let side = |side: f64| {
            (0..=steps).map(move |i| {
                let s = l * i as f64 / steps as f64;
                self.start + dir * s + dir.perp() * side * self.edge(s, side)
            })
        };
        let mut ring: Vec<DVec2> = side(-1.0).collect();
        ring.extend(side(1.0).rev());
        ring
    }

    fn bottom_ring(&self) -> Vec<DVec2> {
        let n = self.direction().perp() * self.width / 2.0;
        vec![self.start - n, self.end - n, self.end + n, self.start + n]
    }

    /// Where the vertical plane through the plan line from `a` to `b` cuts
    /// the leg: each layer's polygons, as distances from `a` and elevations.
    pub fn cut(&self, a: DVec2, b: DVec2) -> Vec<(Layer, Vec<DVec2>)> {
        let Some(dir) = (b - a).try_normalize() else { return Vec::new() };
        let (p, q) = (self.local(a.extend(0.0)), self.local((a + dir).extend(0.0)) - self.local(a.extend(0.0)));
        // The line within the leg's length and reach.
        let (mut lo, mut hi) = (0.0_f64, a.distance(b));
        let reach = if self.side_run > 0.0 { self.reach() } else { self.width / 2.0 };
        for (at, step, from, to) in [(p.x, q.x, 0.0, self.length()), (p.y, q.y, -reach, reach)] {
            if step.abs() < 1e-9 {
                if at < from - 1e-9 || at > to + 1e-9 {
                    return Vec::new();
                }
                continue;
            }
            let (u, v) = ((from - at) / step, (to - at) / step);
            (lo, hi) = (lo.max(u.min(v)), hi.min(u.max(v)));
        }
        if hi - lo < SHORT {
            return Vec::new();
        }
        let Some(ground) = self.ground_line(a + dir * lo, a + dir * hi) else { return Vec::new() };
        let l = self.length().max(1e-9);
        let ground_at = |u: f64| {
            let d = u - lo;
            let i = ground.partition_point(|g| g.0 < d).clamp(1, ground.len().max(2) - 1);
            match (ground.get(i - 1), ground.get(i)) {
                (Some(x), Some(y)) => x.1 + (y.1 - x.1) * ((d - x.0) / (y.0 - x.0).max(1e-12)).clamp(0.0, 1.0),
                (Some(x), None) => x.1,
                _ => f64::NEG_INFINITY,
            }
        };
        // The elevations the layers lie between, from the bottom up.
        let heights = |u: f64| -> [f64; 4] {
            let at = p + q * u;
            let (floor, top) = (self.floor_at(at.x, at.y), ground_at(u));
            let layer = |z: [f64; 2]| along(z, at.x / l).clamp(floor.min(top), top);
            [floor.min(top), layer(self.bedding).max(floor.min(top)), layer(self.surround), top]
        };
        // Where any of them breaks: the edges of the bottom, the ground's own breaks, and where two cross.
        let mut stops = vec![lo, hi];
        stops.extend(ground.iter().map(|g| lo + g.0));
        if q.y.abs() > 1e-9 {
            stops.extend([-1.0, 1.0].map(|side| (side * self.width / 2.0 - p.y) / q.y));
        }
        stops.retain(|u| (lo..=hi).contains(u));
        stops.sort_by(f64::total_cmp);
        let raw = |u: f64| -> [f64; 4] {
            let at = p + q * u;
            let s = at.x / l;
            [self.floor_at(at.x, at.y), along(self.bedding, s), along(self.surround, s), ground_at(u)]
        };
        let mut crossings = Vec::new();
        for w in stops.windows(2) {
            // Just inside the ends: vertical sides jump there.
            let inside = (w[1] - w[0]) * 1e-6;
            let (x, y) = (w[0] + inside, w[1] - inside);
            let (fx, fy) = (raw(x), raw(y));
            for i in 0..4 {
                for j in i + 1..4 {
                    let (dx, dy) = (fx[i] - fx[j], fy[i] - fy[j]);
                    if dx.is_finite() && dy.is_finite() && dx * dy < 0.0 {
                        crossings.push(x + (y - x) * dx / (dx - dy));
                    }
                }
            }
        }
        stops.extend(crossings);
        stops.sort_by(f64::total_cmp);
        stops.dedup_by(|x, y| (*x - *y).abs() < 1e-7);
        let rows: Vec<(f64, [f64; 4])> = stops.iter().map(|u| (*u, heights(*u))).collect();
        let mut out = Vec::new();
        for (i, layer) in [Layer::Bedding, Layer::Surround, Layer::Backfill].into_iter().enumerate() {
            // Runs of stops between which the layer has some thickness.
            let thick = |w: &[(f64, [f64; 4])]| w.iter().any(|(_, h)| h[i + 1] - h[i] > 1e-6);
            let mut run: Vec<(f64, [f64; 4])> = Vec::new();
            let mut close = |run: &mut Vec<(f64, [f64; 4])>| {
                if run.len() >= 2 {
                    let mut ring: Vec<DVec2> = run.iter().map(|(u, h)| DVec2::new(*u, h[i])).collect();
                    ring.extend(run.iter().rev().map(|(u, h)| DVec2::new(*u, h[i + 1])));
                    ring.dedup_by(|x, y| x.distance(*y) < 1e-7);
                    out.push((layer, ring));
                }
                run.clear();
            };
            for w in rows.windows(2) {
                if thick(w) {
                    if run.is_empty() {
                        run.push(w[0]);
                    }
                    run.push(w[1]);
                } else {
                    close(&mut run);
                }
            }
            close(&mut run);
        }
        out
    }
}

/// A pipe of a trench, in the world.
struct Run {
    id: ElementId,
    a: DVec3,
    b: DVec3,
    radius: f64,
}

/// Pipes side by side in one leg: its line, the pipes' extent across it and
/// the lowest line under them and the highest over them, at its ends.
struct Bundle {
    start: DVec2,
    end: DVec2,
    /// From the outside of the first pipe to that of the last.
    extent: f64,
    diameters: f64,
    greatest: f64,
    invert: [f64; 2],
    crown: [f64; 2],
    pipes: Vec<ElementId>,
    /// What they take up.
    volume: f64,
}

/// The width of the bottom of a trench for pipes of `diameters` in all,
/// `extent` from outside to outside.
fn width_of(spec: &TrenchSpec, extent: f64, diameters: f64, count: usize) -> f64 {
    let needed = extent.max(diameters + count.saturating_sub(1) as f64 * spec.pipe_spacing);
    spec.width.unwrap_or_else(|| (needed + 2.0 * spec.side_clearance).max(spec.min_width))
}

/// The legs the pipes make: those side by side, near enough to share a trench, together.
fn bundles(runs: &[Run], spec: &TrenchSpec) -> Vec<Bundle> {
    let line = |r: &Run| (r.b - r.a).truncate();
    let lone = |r: &Run| width_of(spec, 2.0 * r.radius, 2.0 * r.radius, 1);
    // Pipes sharing a stretch of trench, or following one another in it.
    let mut left: Vec<usize> = (0..runs.len()).collect();
    let mut out = Vec::new();
    while let Some(first) = left.first().copied() {
        left.remove(0);
        let axis = line(&runs[first]).normalize_or(DVec2::X);
        let origin = runs[first].a.truncate();
        let place = |r: &Run| {
            let (a, b) = (r.a.truncate() - origin, r.b.truncate() - origin);
            let (s0, s1) = (a.dot(axis), b.dot(axis));
            let across = axis.perp_dot((a + b) / 2.0);
            (s0.min(s1), s0.max(s1), across)
        };
        let mut group = vec![first];
        let mut open = vec![first];
        while let Some(i) = open.pop() {
            let (i0, i1, it) = place(&runs[i]);
            left.retain(|&j| {
                let r = &runs[j];
                let (j0, j1, jt) = place(r);
                let near = axis.perp_dot(line(r).normalize_or(DVec2::X)).abs() < PARALLEL
                    && (it - jt).abs() < ((lone(&runs[i]) + lone(r)) / 2.0).max(1e-3)
                    && j0 < i1 + SHORT
                    && i0 < j1 + SHORT;
                if near {
                    group.push(j);
                    open.push(j);
                }
                !near
            });
        }
        let placed: Vec<(usize, f64, f64, f64)> = group
            .iter()
            .map(|&i| {
                let (s0, s1, t) = place(&runs[i]);
                (i, s0, s1, t)
            })
            .collect();
        let spread = placed.iter().map(|p| p.3).fold(f64::NEG_INFINITY, f64::max)
            - placed.iter().map(|p| p.3).fold(f64::INFINITY, f64::min);
        // Pipes side by side round a corner end one short of the other: there they end together.
        let near = if spread < 1e-3 { SHORT } else { 2.0 * spread };
        let mut stops: Vec<f64> = placed.iter().flat_map(|p| [p.1, p.2]).collect();
        stops.sort_by(f64::total_cmp);
        let (low, high) = (stops[0], stops[stops.len() - 1]);
        let mut kept: Vec<f64> = Vec::new();
        for s in stops {
            if kept.last().is_none_or(|k| s - k > near) {
                kept.push(s);
            }
        }
        if kept.len() > 1 && high - kept[kept.len() - 1] > 0.0 {
            kept.pop();
            kept.push(high);
        }
        if kept.len() < 2 {
            kept = vec![low, high];
        }
        for w in kept.windows(2) {
            let (s0, s1) = (w[0], w[1]);
            let mid = (s0 + s1) / 2.0;
            let mut here: Vec<_> = placed.iter().filter(|p| p.1 <= mid && mid <= p.2).collect();
            here.sort_by(|x, y| x.3.total_cmp(&y.3));
            // Where the pipe between two others has ended they may be too far apart to share.
            let mut from = 0;
            for k in 1..=here.len() {
                let split = k == here.len()
                    || here[k].3 - here[k - 1].3
                        >= ((lone(&runs[here[k].0]) + lone(&runs[here[k - 1].0])) / 2.0).max(1e-3);
                if !split {
                    continue;
                }
                let part = &here[from..k];
                from = k;
                let edge =
                    |sign: f64| part.iter().map(|p| sign * p.3 + runs[p.0].radius).fold(f64::NEG_INFINITY, f64::max);
                let (high, low) = (edge(1.0), -edge(-1.0));
                let level = |r: &Run, s: f64| {
                    let (a, b) = ((r.a.truncate() - origin).dot(axis), (r.b.truncate() - origin).dot(axis));
                    r.a.z + (r.b.z - r.a.z) * (s - a) / (b - a)
                };
                let ends = |pick: fn(f64, f64) -> f64, sign: f64, from: f64| {
                    [s0, s1]
                        .map(|s| part.iter().map(|p| level(&runs[p.0], s) + sign * runs[p.0].radius).fold(from, pick))
                };
                let volume = part
                    .iter()
                    .map(|p| {
                        let r = &runs[p.0];
                        let share = ((s1.min(p.2) - s0.max(p.1)) / (p.2 - p.1)).clamp(0.0, 1.0);
                        std::f64::consts::PI * r.radius * r.radius * r.a.distance(r.b) * share
                    })
                    .sum();
                let center = origin + axis.perp() * (low + high) / 2.0;
                out.push(Bundle {
                    start: center + axis * s0,
                    end: center + axis * s1,
                    extent: high - low,
                    diameters: part.iter().map(|p| 2.0 * runs[p.0].radius).sum(),
                    greatest: part.iter().map(|p| 2.0 * runs[p.0].radius).fold(0.0, f64::max),
                    invert: ends(f64::min, -1.0, f64::INFINITY),
                    crown: ends(f64::max, 1.0, f64::NEG_INFINITY),
                    pipes: part.iter().map(|p| runs[p.0].id).collect(),
                    volume,
                });
            }
        }
    }
    out
}

/// Stretch or shorten `leg` to run from `start` to `end`, points of its
/// line, its bottom and layers going on as they fall.
fn refit(leg: &mut Leg, start: DVec2, end: DVec2) {
    let (l, dir) = (leg.length().max(1e-9), leg.direction());
    let (s0, s1) = ((start - leg.start).dot(dir) / l, (end - leg.start).dot(dir) / l);
    if s1 - s0 < SHORT / l {
        return;
    }
    for z in [&mut leg.bottom, &mut leg.bedding, &mut leg.surround] {
        *z = [along(*z, s0), along(*z, s1)];
    }
    (leg.start, leg.end) = (leg.start + dir * (s0 * l), leg.start + dir * (s1 * l));
}

/// Join the legs at corners, where their center lines cross, and start
/// those that branch off another at its side.
fn join(legs: &mut [Leg]) {
    let before = legs.to_vec();
    for (i, leg) in legs.iter_mut().enumerate() {
        let old = &before[i];
        let mut ends = [old.start, old.end];
        for (k, end) in ends.iter_mut().enumerate() {
            // The leg's line, out through this end.
            let out = if k == 0 { -old.direction() } else { old.direction() };
            let at = *end;
            let mut others = before.iter().enumerate().filter(|(j, x)| {
                *j != i && out.perp_dot(x.direction()).abs() > 0.1 && {
                    let reach = (x.width + old.width) / 2.0;
                    polygon::closest_on_segment(x.start, x.end, at).0.distance(at) < reach
                }
            });
            let Some((_, first)) = others.next() else { continue };
            // It goes on past this end: along the leg crossed, or along the one that follows it.
            let ends_here = |x: &Leg| {
                let near = (first.width + old.width) / 2.0;
                [x.start, x.end].iter().any(|p| p.distance(at) < near)
            };
            let through = !ends_here(first)
                || others.any(|(_, x)| {
                    first.direction().perp_dot(x.direction()).abs() < 0.1 && {
                        // The two legs at either side of the end, on one line.
                        let far = |x: &Leg| if x.start.distance(at) > x.end.distance(at) { x.start } else { x.end };
                        (far(first) - at).dot(far(x) - at) < 0.0
                    }
                });
            // Straight through a crossing with a leg of its own line: nothing ends here.
            let goes_on = before.iter().enumerate().any(|(j, x)| {
                j != i
                    && out.perp_dot(x.direction()).abs() < 0.1
                    && [x.start, x.end].iter().any(|p| p.distance(at) < SHORT)
            });
            if goes_on {
                continue;
            }
            let Some(d) = polygon::line_intersect(at, out, first.start, first.direction()) else { continue };
            let back = if through { first.width / 2.0 / out.perp_dot(first.direction()).abs() } else { 0.0 };
            *end = at + out * (d - back);
        }
        refit(leg, ends[0], ends[1]);
    }
}

/// The corner between two legs that meet at one point, on the outside.
fn corner(a: &Leg, b: &Leg, half: &dyn Fn(&Leg, bool, f64) -> f64) -> Option<Vec<DVec2>> {
    let meet = |x: &Leg, y: &Leg| {
        [(false, x.start), (true, x.end)]
            .into_iter()
            .find(|(_, p)| [y.start, y.end].iter().any(|q| q.distance(*p) < SHORT))
    };
    let ((a_end, at), (b_end, _)) = (meet(a, b)?, meet(b, a)?);
    // Out of the corner along each leg.
    let away = |x: &Leg, end: bool| if end { -x.direction() } else { x.direction() };
    let (da, db) = (away(a, a_end), away(b, b_end));
    let turn = da.perp_dot(db);
    if turn.abs() < 0.05 {
        return None;
    }
    // The outer side of each: away from the other leg.
    let (na, nb) = (da.perp() * -turn.signum(), db.perp() * turn.signum());
    let side = |x: &Leg, n: DVec2| x.direction().perp().dot(n).signum();
    let pa = at + na * half(a, a_end, side(a, na));
    let pb = at + nb * half(b, b_end, side(b, nb));
    let tip = polygon::line_intersect(pa, da, pb, db).map(|d| pa + da * d)?;
    (tip.distance(at) < 4.0 * (pa.distance(at) + pb.distance(at))).then(|| vec![at, pa, tip, pb])
}

fn union(legs: &[Leg], ring: impl Fn(&Leg) -> Vec<DVec2>, half: &dyn Fn(&Leg, bool, f64) -> f64) -> Vec<Vec<DVec2>> {
    let mut rings: Vec<Vec<DVec2>> = legs.iter().map(&ring).collect();
    // Corners are looked for among legs near one another in the list of a sorted sweep.
    let mut order: Vec<usize> = (0..legs.len()).collect();
    let left = |l: &Leg| l.start.x.min(l.end.x);
    order.sort_by(|a, b| left(&legs[*a]).total_cmp(&left(&legs[*b])));
    for (k, &i) in order.iter().enumerate() {
        let right = legs[i].start.x.max(legs[i].end.x) + SHORT;
        for &j in order[k + 1..].iter().take_while(|j| left(&legs[**j]) <= right) {
            rings.extend(corner(&legs[i], &legs[j], half));
        }
    }
    crate::region::covered(&rings, None, MAX_OUTLINE).unwrap_or(rings)
}

/// The ground over the line of a leg, reaching `reach` to its sides: the
/// first terrain over the whole of it, else its level.
fn ground_over(
    surfaces: &[&[[DVec3; 3]]],
    level: f64,
    (a, b): (DVec2, DVec2),
    reach: impl Fn(f64) -> f64,
) -> (Ground, Vec<(f64, f64)>, bool) {
    let mut partly = false;
    for triangles in surfaces {
        let Some(line) = ground_profile(triangles, a, b) else {
            partly |= [a, b].iter().any(|p| ground_profile(triangles, *p, *p).is_some());
            continue;
        };
        let top = triangles.iter().flatten().fold(f64::NEG_INFINITY, |z, p| z.max(p.z));
        let r = reach(top) + 0.1;
        let (lo, hi) = (a.min(b) - r, a.max(b) + r);
        let near = triangles
            .iter()
            .filter(|t| {
                let (x, y) = (t[0].min(t[1]).min(t[2]).truncate(), t[0].max(t[1]).max(t[2]).truncate());
                x.cmple(hi).all() && y.cmpge(lo).all()
            })
            .copied()
            .collect();
        return (Ground::Surface(near), line, false);
    }
    (Ground::Flat(level), vec![(0.0, level), (a.distance(b), level)], partly)
}

/// Build trench `t` of element `e` under the terrains `surfaces`; `None`
/// when it has no pipe that runs in plan.
pub fn trench_geom(project: &Project, e: &Element, t: &Trench, surfaces: &[&[[DVec3; 3]]]) -> Option<TrenchGeom> {
    let default = TrenchSpec::default();
    let spec = match project.element_type(e.type_id).map(|x| &x.data) {
        Some(TypeData::Trench(spec)) => spec,
        _ => &default,
    };
    let level = project.level_elevation(e.level);
    let side_run = spec.side_run();
    let mut warnings = Vec::new();
    let mut legs: Vec<Leg> = Vec::new();
    let mut pipe_volumes = Vec::new();
    let leg = |start, end, width, bottom, bedding, surround, pipes, ground| Leg {
        start,
        end,
        width,
        bottom,
        bedding,
        surround,
        side_run,
        pipes,
        volumes: Volumes::default(),
        ground,
    };
    if t.pipes.is_empty() {
        let width = width_of(spec, 0.0, 0.0, 0);
        for w in t.path.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (ground, line, partly) =
                ground_over(surfaces, level, (a, b), |_| width / 2.0 + side_run * (t.depth + b.distance(a)));
            if partly {
                warnings.push(TrenchWarning::OffTerrain);
            }
            let length = a.distance(b).max(1e-9);
            let at = |d: f64| a + (b - a) * (d / length);
            for p in simplified(&line, TOLERANCE).windows(2) {
                let bottom = [p[0].1 - t.depth, p[1].1 - t.depth];
                let bedding = bottom.map(|z| z + spec.bedding);
                let surround = bedding.map(|z| z + spec.surround);
                legs.push(leg(at(p[0].0), at(p[1].0), width, bottom, bedding, surround, Vec::new(), ground.clone()));
                pipe_volumes.push(0.0);
            }
        }
    } else {
        let runs: Vec<Run> = t
            .pipes
            .iter()
            .filter_map(|id| {
                let pipe = project.element(*id)?;
                let ElementKind::Pipe(s) = &pipe.kind else { return None };
                let radius = project.element_type(pipe.type_id).and_then(|x| x.diameter())? / 2.0;
                let (a, b) = s.points(project.level_elevation(pipe.level));
                (s.plan_length() > SHORT && a.is_finite() && b.is_finite()).then_some(Run { id: *id, a, b, radius })
            })
            .collect();
        for x in bundles(&runs, spec) {
            let width = width_of(spec, x.extent, x.diameters, x.pipes.len());
            if width < x.extent - 1e-9 {
                warnings.push(TrenchWarning::Narrow);
            }
            let mut bottom = x.invert.map(|z| z - spec.bedding);
            let low = bottom[0].min(bottom[1]) - spec.min_cover.unwrap_or(0.0) - x.greatest;
            let (ground, line, partly) =
                ground_over(surfaces, level, (x.start, x.end), |top| width / 2.0 + side_run * (top - low).max(0.0));
            if partly {
                warnings.push(TrenchWarning::OffTerrain);
            }
            let length = x.start.distance(x.end).max(1e-9);
            if let Some(cover) = spec.min_cover {
                // As much lower as its shallowest point needs.
                let deeper = line
                    .iter()
                    .map(|(d, z)| along(bottom, d / length) - (z - cover - x.greatest - spec.bedding))
                    .fold(0.0, f64::max);
                bottom = bottom.map(|z| z - deeper);
            }
            if line.iter().any(|(d, z)| along(x.crown, d / length) > z + 1e-6) {
                warnings.push(TrenchWarning::Exposed);
            }
            let surround = x.crown.map(|z| z + spec.surround);
            legs.push(leg(x.start, x.end, width, bottom, x.invert, surround, x.pipes, ground));
            pipe_volumes.push(x.volume);
        }
    }
    if legs.is_empty() || legs.len() > MAX_LEGS {
        return None;
    }
    join(&mut legs);
    let mut g = TrenchGeom { top_z: f64::NEG_INFINITY, ..Default::default() };
    for (leg, pipes) in legs.iter_mut().zip(pipe_volumes) {
        let pieces = leg.ground_pieces();
        let excavation = leg.dug(&pieces, None);
        let bedding = leg.dug(&pieces, Some(leg.bedding));
        let filled = leg.dug(&pieces, Some(leg.surround)).max(bedding);
        let pipes = pipes.min(filled - bedding);
        leg.volumes = Volumes {
            excavation,
            bedding,
            surround: filled - bedding - pipes,
            backfill: (excavation - filled).max(0.0),
            pipes,
        };
        let v = &mut g.volumes;
        v.excavation += excavation;
        v.bedding += bedding;
        v.surround += leg.volumes.surround;
        v.backfill += leg.volumes.backfill;
        v.pipes += pipes;
        g.length += leg.length();
        g.width = g.width.max(leg.width);
        for (d, z) in leg.ground_line(leg.start, leg.end).unwrap_or_default() {
            g.depth = g.depth.max(z - leg.bottom_at(d));
            g.top_z = g.top_z.max(z);
        }
    }
    if !g.top_z.is_finite() {
        g.top_z = level;
    }
    g.outline = union(&legs, Leg::top_ring, &|l, end, side| l.edge(if end { l.length() } else { 0.0 }, side));
    if side_run > 0.0 {
        g.bottom_outline = union(&legs, Leg::bottom_ring, &|l, _, _| l.width / 2.0);
    }
    warnings.sort_unstable();
    warnings.dedup();
    (g.warnings, g.legs) = (warnings, legs);
    Some(g)
}

impl ModelGeometry {
    /// The trenches, after the terrains and their pads.
    pub(crate) fn build_trenches(&mut self, project: &Project) {
        let trenches = project.elements.values().filter_map(|e| match &e.kind {
            ElementKind::Trench(t) => Some((e, t)),
            _ => None,
        });
        let built: Vec<(ElementId, TrenchGeom)> = {
            let surfaces: Vec<&[[DVec3; 3]]> = self.topographies.values().map(|t| t.triangles.as_slice()).collect();
            trenches.filter_map(|(e, t)| Some((e.id, trench_geom(project, e, t, &surfaces)?))).collect()
        };
        self.trenches.extend(built);
    }
}
