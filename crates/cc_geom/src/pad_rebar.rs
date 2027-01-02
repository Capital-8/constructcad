//! Pad footing reinforcement: the mesh bars of a pad's bottom and top, one
//! way each, with their ends turned up or down the sides, and the starters
//! (dowels) of the columns that stand on it. They are laid out from the pad
//! when the geometry is built, so they follow its type and its place.
//!
//! The first direction runs along the pad's width, outermost, and the bars
//! `across` it lie inside them. A bar runs from cover to cover, its legs on
//! that line, as a beam's hooks do, and the first and last bars of the other
//! direction stand inside those legs. Under a sloped top, top bars follow the
//! slopes and the legs of bottom bars stop at the cover below them.

use crate::cap_rebar::spliced;
use crate::rebar::Bar;
use cc_core::{
    Element, ElementId, ElementKind, FoundationShape, PadSlope, Project, Rebar, RebarLayout, TypeData, pad_bars,
};
use glam::DVec2;

/// A pad footing as its bars see it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pad {
    position: DVec2,
    /// The plan direction of its width.
    dir: DVec2,
    /// Half its width and half its length.
    half: DVec2,
    /// Elevations of its bottom and its top.
    pub z: (f64, f64),
    /// Its sloped top, if it has one.
    slope: Option<PadSlope>,
}

/// The bars of a pad's other sets that a set stands on or inside.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct PadLayers {
    /// The thickest bar of the first direction in the set's own layer.
    pub first: f64,
    /// The thickest bar with bent ends of the other direction in that layer.
    pub legs: f64,
    /// How high the bottom mesh reaches above the pad's bottom (0: none).
    pub mesh: f64,
}

/// A column's bar to start: where it stands, the way out of the column, and
/// the elevation of the column's base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Starter {
    pub at: DVec2,
    pub out: DVec2,
    pub base: f64,
}

impl Pad {
    /// The pad footing `e`; `None` for other elements and for pile caps.
    pub fn of(project: &Project, e: &Element) -> Option<Pad> {
        let ElementKind::Foundation(f) = &e.kind else { return None };
        let FoundationShape::Pad { position, rotation_deg } = f.shape else { return None };
        let data = &project.element_type(e.type_id)?.data;
        let TypeData::Foundation { width, length, thickness, .. } = data else {
            return None;
        };
        if project.pile_cap(e).is_some() {
            return None;
        }
        let top = project.level_elevation(e.level) + f.top_offset;
        let dir = DVec2::from_angle(rotation_deg.to_radians());
        let half = DVec2::new(*width, *length) / 2.0;
        (half.is_finite() && half.min_element() > 0.0 && thickness.is_finite()).then_some(Pad {
            position,
            dir,
            half,
            z: (top - thickness, top),
            slope: data.pad_slope(),
        })
    }

    /// The plan point `(x, y)` of the pad's frame.
    fn world(&self, x: f64, y: f64) -> DVec2 {
        self.position + self.dir * x + self.dir.perp() * y
    }

    /// The point `p` in the pad's frame.
    fn local(&self, p: DVec2) -> DVec2 {
        let d = p - self.position;
        DVec2::new(d.dot(self.dir), d.dot(self.dir.perp()))
    }

    /// Elevation of its top at `(x, y)` of its frame.
    fn top_at(&self, x: f64, y: f64) -> f64 {
        let height = |s: PadSlope| s.height_at(self.half * 2.0, self.z.1 - self.z.0, DVec2::new(x, y));
        self.slope.map_or(self.z.1, |s| self.z.0 + height(s))
    }

    /// Elevation of the top of its edges.
    fn edge(&self) -> f64 {
        self.slope.map_or(self.z.1, |s| self.z.0 + s.edge_thickness)
    }

    /// Where the top under a line along the width (`across`: along the
    /// length) at `v` from the middle bends, as the distance from its center:
    /// the line is level up to there and slopes down beyond.
    fn bend_at(&self, across: bool, v: f64) -> Option<f64> {
        let s = self.slope?;
        let (half, flat) = if across { (self.half.y, s.top_length / 2.0) } else { (self.half.x, s.top_width / 2.0) };
        let level = if across { self.top_at(v, 0.0) } else { self.top_at(0.0, v) };
        let rise = (level - self.edge()) / (self.z.1 - self.edge());
        (half - flat > 1e-6).then_some(half - (half - flat) * rise)
    }

    /// How far from `at` along the unit `out` the pad reaches, less `cover`.
    fn reach(&self, at: DVec2, out: DVec2, cover: f64) -> f64 {
        let (p, d) = (self.local(at), DVec2::new(out.dot(self.dir), out.dot(self.dir.perp())));
        let side = |p: f64, d: f64, half: f64| {
            if d.abs() < 1e-9 { f64::INFINITY } else { ((half - cover) * d.signum() - p) / d }
        };
        side(p.x, d.x, self.half.x).min(side(p.y, d.y, self.half.y))
    }
}

/// The bars of the set `r` (bars `d` thick) in `pad`.
pub(crate) fn pad_bars(pad: &Pad, r: &Rebar, d: f64, layers: PadLayers, starters: &[Starter]) -> Vec<Bar> {
    let cover = r.cover;
    let low = pad.z.0 + cover;
    if !(cover.is_finite() && pad.edge() - cover - low > d) {
        return Vec::new();
    }
    match r.layout {
        RebarLayout::PadMesh { top, across, count, spacing, bend } => {
            // Along the pad's width, or across it: the half run of the bars and where they stand.
            let (run, side) = if across { (pad.half.y, pad.half.x) } else { (pad.half.x, pad.half.y) };
            let (run, side) = (run - cover, side - cover - layers.legs / 2.0 - d / 2.0);
            if !(run > 1e-6 && side >= 0.0) {
                return Vec::new();
            }
            let inside = d / 2.0 + if across { layers.first } else { 0.0 };
            // The top less the cover over a point of the line at `v`: a top bar follows it.
            let under = |u: f64, v: f64| if across { pad.top_at(v, u) } else { pad.top_at(u, v) } - cover;
            let n = match count {
                0 => ((2.0 * side / spacing) - 1e-9).ceil().max(0.0) as usize + 1,
                n => n as usize,
            };
            let n = n.min(pad_bars::MAX_BARS as usize);
            let point = |u: f64, v: f64, z: f64| if across { pad.world(v, u) } else { pad.world(u, v) }.extend(z);
            let lines = (0..n)
                .map(|i| {
                    let v = if n > 1 { -side + 2.0 * side * i as f64 / (n - 1) as f64 } else { 0.0 };
                    let z = |u: f64| if top { under(u, v) - inside } else { low + inside };
                    let end = z(run);
                    let leg = if top { -bend.min(end - low) } else { bend.min(under(run, v) - end) };
                    let mut points = vec![point(-run, v, end)];
                    if let Some(u) = pad.bend_at(across, v).filter(|u| top && run - u > 1e-6) {
                        // Level over the middle, and a single point where the slopes meet.
                        points.extend((u > 1e-6).then(|| point(-u, v, z(u))));
                        points.push(point(u, v, z(u)));
                    }
                    points.push(point(run, v, end));
                    if (if top { -leg } else { leg }) > 1e-6 {
                        points.insert(0, point(-run, v, end + leg));
                        points.push(point(run, v, end + leg));
                    }
                    points
                })
                .collect();
            spliced(r, lines)
        }
        RebarLayout::PadDowels { leg, lap, .. } => {
            // Standing on the bottom mesh, the leg out along it.
            let z = pad.z.0 + cover.max(layers.mesh) + d / 2.0;
            starters
                .iter()
                .filter(|s| s.base + lap - z > 1e-6)
                .map(|s| {
                    let foot = s.at.extend(z);
                    let leg = leg.min(pad.reach(s.at, s.out, cover)).max(0.0);
                    let mut points = vec![foot, s.at.extend(s.base + lap)];
                    if leg > 1e-6 {
                        points.insert(0, foot + (s.out * leg).extend(0.0));
                    }
                    Bar::new(points, false)
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// The columns that stand on the pad footing `e`: their axis within it and
/// their base at its top (or in it). None for other elements.
pub fn columns_on(project: &Project, e: &Element) -> Vec<ElementId> {
    /// How far above the pad's top a column may start.
    const GAP: f64 = 0.05;
    let Some(pad) = Pad::of(project, e) else { return Vec::new() };
    let stands = |c: &Element| {
        let ElementKind::Column(column) = &c.kind else { return false };
        let at = pad.local(column.position).abs();
        let (base, top) = project.column_span(c, column);
        at.x <= pad.half.x && at.y <= pad.half.y && base >= pad.z.0 && base <= pad.z.1 + GAP && top > pad.z.1
    };
    project.elements.values().filter(|c| stands(c)).map(|c| c.id).collect()
}

/// Why the pad footing `e` has no room for bars `cover` inside its faces
/// (`None` when it has room for bars of up to 2 cm both ways).
pub fn room_problem(project: &Project, e: &Element, cover: f64) -> Option<&'static str> {
    const BAR: f64 = 0.02;
    let pad = Pad::of(project, e)?;
    if pad.half.min_element() - cover < 2.0 * BAR {
        return Some("the cover leaves no room in the footing's plan");
    }
    (pad.edge() - pad.z.0 - 2.0 * cover < 2.0 * BAR).then_some("the footing is too thin for the cover")
}
