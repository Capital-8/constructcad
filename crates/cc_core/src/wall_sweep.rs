//! Sweeps on walls (issue #571): a [`Sweep`] that runs along one face of a
//! wall at a height, and follows the wall. A molding stands off the face
//! (baseboards, string courses, crown moldings); a reveal cuts its profile
//! into the wall. Each belongs to one wall: it goes, moves, copies and is
//! phased with it, and `cc_geom` miters those of walls that meet.
//!
//! The sweep's path, level, height and side are kept in step with its wall
//! by every edit ([`Project::wall_sweep_path`]).

use crate::profile_sweep::Sweep;
use crate::{Element, ElementId, ElementKind, LevelId, Project};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// Farthest a sweep may be from its wall's base or top, meters.
pub const MAX_HEIGHT: f64 = 1000.0;

/// The wall a sweep runs along, and where on it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SweepHost {
    pub wall: ElementId,
    /// On the right (interior) face instead of the left (exterior) one.
    #[serde(default)]
    pub right: bool,
    /// Height of the path above the wall's base, or below its top with `from_top`, meters.
    pub height: f64,
    /// Measure `height` down from the wall's top.
    #[serde(default)]
    pub from_top: bool,
    /// Cut the profile into the wall instead of standing it off the face.
    #[serde(default)]
    pub reveal: bool,
}

impl SweepHost {
    pub fn is_valid(&self) -> bool {
        self.height.is_finite() && self.height.abs() <= MAX_HEIGHT
    }
}

/// Where a wall puts a sweep.
#[derive(Debug, Clone, PartialEq)]
pub struct WallSweepPath {
    pub level: LevelId,
    pub path: [DVec2; 2],
    pub bulge: f64,
    pub base_offset: f64,
}

impl Project {
    /// The sweeps along `wall`.
    pub fn sweeps_of(&self, wall: ElementId) -> impl Iterator<Item = (&Element, &Sweep)> {
        self.elements.values().filter_map(move |e| match &e.kind {
            ElementKind::Sweep(s) if s.host.is_some_and(|h| h.wall == wall) => Some((e, s)),
            _ => None,
        })
    }

    /// Whether `id` is a wall that takes sweeps: upright, straight or an
    /// arc, and no curtain wall.
    pub fn takes_sweeps(&self, id: ElementId) -> bool {
        self.element(id).is_some_and(|e| {
            e.as_wall().is_some_and(|w| w.spline.is_none() && w.cross_section.is_vertical())
                && self.element_type(e.type_id).is_none_or(|t| t.curtain().is_none())
        })
    }

    /// The path `host` gives a sweep: along the wall's face, the wall on its
    /// right, so that the profile (on its left) stands off the face.
    /// `None` when the wall takes no sweeps or has no such face.
    pub fn wall_sweep_path(&self, host: &SweepHost) -> Option<WallSweepPath> {
        if !host.is_valid() || !self.takes_sweeps(host.wall) {
            return None;
        }
        let e = self.element(host.wall)?;
        let w = e.as_wall()?;
        let half = self.thickness_of(e) * 0.5;
        let side = if host.right { -half } else { half };
        let (start, end) = w.offset_line(side - self.wall_line_offset(e, w));
        // An arc tighter than its half thickness has no face there.
        if start.distance(end) < 1e-6 || (end - start).dot(w.end - w.start) <= 0.0 {
            return None;
        }
        let (path, bulge) = if host.right { ([end, start], -w.bulge) } else { ([start, end], w.bulge) };
        let z = if host.from_top { self.wall_top_z(e, w) - host.height } else { self.wall_base_z(e, w) + host.height };
        Some(WallSweepPath { level: e.level, path, bulge, base_offset: z - self.level_elevation(e.level) })
    }
}

impl crate::EditCtx<'_> {
    /// Sweeps on walls take their path from them (see the module); one whose
    /// wall takes no sweeps any more stays where it was, a plain sweep (a
    /// reveal, which is nothing without its wall, goes).
    pub(crate) fn sync_wall_sweeps(&mut self) {
        let p = self.project();
        let mut changed: Vec<(ElementId, Option<WallSweepPath>)> = Vec::new();
        for e in p.elements.values() {
            let ElementKind::Sweep(s) = &e.kind else { continue };
            let Some(host) = &s.host else { continue };
            let want = p.wall_sweep_path(host);
            let same = want.as_ref().is_some_and(|w| {
                let bulge = s.bulge(0) == w.bulge && s.bulges.len() <= 1;
                e.level == w.level
                    && s.path == w.path
                    && bulge
                    && s.base_offset == w.base_offset
                    && !s.closed
                    && s.flip == host.reveal
            });
            if !same {
                changed.push((e.id, want));
            }
        }
        for (id, want) in changed {
            let reveal = match self.project().element(id).map(|e| &e.kind) {
                Some(ElementKind::Sweep(s)) => s.host.is_some_and(|h| h.reveal),
                _ => false,
            };
            if want.is_none() && reveal {
                self.remove_element(id);
                continue;
            }
            let Some(e) = self.element_mut(id) else { continue };
            if let Some(w) = &want {
                e.level = w.level;
            }
            let ElementKind::Sweep(s) = &mut e.kind else { continue };
            match want {
                Some(w) => {
                    s.path = w.path.to_vec();
                    s.bulges = if w.bulge == 0.0 { Vec::new() } else { vec![w.bulge] };
                    (s.closed, s.flip, s.base_offset) = (false, reveal, w.base_offset);
                }
                None => s.host = None,
            }
        }
    }
}
