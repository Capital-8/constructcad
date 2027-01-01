//! Trenches: the ground dug for buried pipes (issue #690), or along a path
//! of their own.
//!
//! A trench keeps only the pipes it holds and its type; where it runs, how
//! wide and deep it is and its volumes are derived from them and from the
//! terrain over them (`cc_geom::trench`), so it follows both. It lives on
//! its first pipe's level, loses the pipes that are deleted, and goes with
//! the last of them.

use crate::{ElementId, ElementKind, Project};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// Most points of a trench's own path.
pub const MAX_PATH: usize = 1024;
/// Widest and deepest trench, and thickest layer, meters.
pub const MAX_SIZE: f64 = 50.0;
/// Sides leaning more than this from the vertical, degrees, are none.
pub const MAX_SIDE_ANGLE: f64 = 80.0;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Trench {
    /// The pipes it holds; those side by side share it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipes: Vec<ElementId>,
    /// A trench without pipes: its center line in plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<DVec2>,
    /// A trench without pipes: meters from the ground to its bottom.
    #[serde(default, skip_serializing_if = "crate::trench::is_zero")]
    pub depth: f64,
}

pub(crate) fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Trench {
    /// It holds pipes, or follows a path of its own at a depth.
    pub fn is_valid(&self) -> bool {
        if !self.pipes.is_empty() {
            return self.path.is_empty() && self.depth == 0.0;
        }
        (2..=MAX_PATH).contains(&self.path.len())
            && self.path.iter().all(|p| p.is_finite())
            && self.path.windows(2).all(|w| w[0].distance(w[1]) > 1e-3)
            && self.depth.is_finite()
            && self.depth > 0.0
            && self.depth <= MAX_SIZE
    }
}

/// How the trenches of a type are dug and filled. Lengths in meters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrenchSpec {
    /// Width of the bottom; `None` takes it from the pipes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    /// Free width on each side of the pipes.
    pub side_clearance: f64,
    /// Least width of the bottom, when it is taken from the pipes.
    pub min_width: f64,
    /// Least free width between pipes that share the trench.
    pub pipe_spacing: f64,
    /// Thickness under the pipes.
    pub bedding: f64,
    pub bedding_material: String,
    /// Thickness of the selected fill over the pipes (it is beside them too).
    pub surround: f64,
    pub surround_material: String,
    /// What the rest is filled with.
    pub backfill_material: String,
    /// Dig until the top of the pipes would lie this deep under the ground;
    /// `None` digs to the bedding under the pipes where they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cover: Option<f64>,
    /// Lean of the sides from the vertical, degrees (0: vertical sides).
    pub side_angle: f64,
}

impl Default for TrenchSpec {
    fn default() -> Self {
        Self {
            width: None,
            side_clearance: 0.15,
            min_width: 0.4,
            pipe_spacing: 0.1,
            bedding: 0.1,
            bedding_material: String::new(),
            surround: 0.15,
            surround_material: String::new(),
            backfill_material: String::new(),
            min_cover: None,
            side_angle: 0.0,
        }
    }
}

impl TrenchSpec {
    /// The first number out of range, by its field's name.
    pub fn check(&self) -> Result<(), &'static str> {
        let size = |v: f64| (0.0..=MAX_SIZE).contains(&v);
        let some = |v: Option<f64>, least: f64| v.is_none_or(|v| (least..=MAX_SIZE).contains(&v));
        for (ok, name) in [
            (some(self.width, 0.01), "width"),
            (size(self.side_clearance), "side_clearance"),
            ((0.01..=MAX_SIZE).contains(&self.min_width), "min_width"),
            (size(self.pipe_spacing), "pipe_spacing"),
            (size(self.bedding), "bedding"),
            (size(self.surround), "surround"),
            (some(self.min_cover, 0.0), "min_cover"),
            ((0.0..=MAX_SIDE_ANGLE).contains(&self.side_angle), "side_angle"),
        ] {
            if !ok {
                return Err(name);
            }
        }
        Ok(())
    }

    /// Reset numbers out of range to a new type's; returns how many.
    pub fn repair(&mut self) -> usize {
        let new = Self::default();
        let mut repairs = 0;
        while let Err(name) = self.check() {
            match name {
                "width" => self.width = None,
                "side_clearance" => self.side_clearance = new.side_clearance,
                "min_width" => self.min_width = new.min_width,
                "pipe_spacing" => self.pipe_spacing = new.pipe_spacing,
                "bedding" => self.bedding = new.bedding,
                "surround" => self.surround = new.surround,
                "min_cover" => self.min_cover = None,
                _ => self.side_angle = new.side_angle,
            }
            repairs += 1;
        }
        repairs
    }

    /// Horizontal run of the sides per unit of height.
    pub fn side_run(&self) -> f64 {
        self.side_angle.clamp(0.0, MAX_SIDE_ANGLE).to_radians().tan()
    }
}

impl Project {
    /// The trenches that hold pipe `pipe`.
    pub fn trenches_of(&self, pipe: ElementId) -> impl Iterator<Item = (ElementId, &Trench)> {
        self.elements.values().filter_map(move |e| match &e.kind {
            ElementKind::Trench(t) if t.pipes.contains(&pipe) => Some((e.id, t)),
            _ => None,
        })
    }

    /// Drop what is no pipe, or listed twice, from trenches; returns how many.
    pub(crate) fn repair_trenches(&mut self) -> usize {
        let pipes: std::collections::BTreeSet<ElementId> =
            self.elements.values().filter(|e| matches!(e.kind, ElementKind::Pipe(_))).map(|e| e.id).collect();
        let mut repairs = 0;
        for e in self.elements.values_mut() {
            let ElementKind::Trench(t) = &mut e.kind else { continue };
            let mut seen = std::collections::BTreeSet::new();
            let before = t.pipes.len();
            t.pipes.retain(|p| pipes.contains(p) && seen.insert(*p));
            repairs += before - t.pipes.len();
        }
        repairs
    }
}

impl crate::EditCtx<'_> {
    /// Put pipe `new`, a piece of pipe `of`, in the trenches that hold it.
    pub fn join_trenches(&mut self, of: ElementId, new: ElementId) {
        let ids: Vec<ElementId> = self.project().trenches_of(of).map(|(id, _)| id).collect();
        for id in ids {
            if let Some(ElementKind::Trench(t)) = self.element_mut(id).map(|e| &mut e.kind)
                && !t.pipes.contains(&new)
            {
                t.pipes.push(new);
            }
        }
    }

    /// Take pipe `pipe` out of its trenches; returns those left without any.
    pub(crate) fn leave_trenches(&mut self, pipe: ElementId) -> Vec<ElementId> {
        let ids: Vec<ElementId> = self.project().trenches_of(pipe).map(|(id, _)| id).collect();
        let mut empty = Vec::new();
        for id in ids {
            if let Some(ElementKind::Trench(t)) = self.element_mut(id).map(|e| &mut e.kind) {
                t.pipes.retain(|p| *p != pipe);
                if t.pipes.is_empty() {
                    empty.push(id);
                }
            }
        }
        empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trench_holds_pipes_or_follows_a_path() {
        let path = vec![DVec2::ZERO, DVec2::X];
        assert!(Trench { pipes: vec![ElementId(1)], ..Default::default() }.is_valid());
        assert!(Trench { path: path.clone(), depth: 1.0, ..Default::default() }.is_valid());
        assert!(!Trench::default().is_valid());
        assert!(!Trench { path: path.clone(), ..Default::default() }.is_valid(), "no depth");
        assert!(!Trench { path: vec![DVec2::X, DVec2::X], depth: 1.0, ..Default::default() }.is_valid());
        assert!(!Trench { path, depth: 1.0, pipes: vec![ElementId(1)] }.is_valid(), "one or the other");
    }

    #[test]
    fn repair_resets_each_bad_number_once() {
        let mut spec = TrenchSpec {
            width: Some(f64::NAN),
            bedding: -1.0,
            min_width: 0.0,
            min_cover: Some(f64::INFINITY),
            side_angle: 90.0,
            ..Default::default()
        };
        assert_eq!(spec.check(), Err("width"));
        assert_eq!(spec.repair(), 5);
        assert_eq!(spec, TrenchSpec::default());
        assert_eq!(spec.repair(), 0);
    }
}
