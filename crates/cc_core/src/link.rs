//! Linked models: other projects (`.ccad` files) or IFC models shown in
//! this one where they stand, without their elements joining it. The
//! project keeps where each file is and how it is placed (moved by an
//! offset, turned about the vertical); the engine reads the files, and
//! views draw them as references that cannot be picked or changed.

use crate::{LinkId, Project};
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// The most links a project keeps.
pub const MAX_LINKS: usize = 100;
/// The longest name or path.
pub const MAX_TEXT: usize = 4096;
/// The farthest a link may be moved (meters).
pub const MAX_OFFSET: f64 = 1.0e6;

/// A linked model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelLink {
    pub id: LinkId,
    pub name: String,
    /// The file: absolute, or relative to the folder of this project's file.
    pub path: String,
    /// Where the linked model's origin stands in this project (meters).
    #[serde(default)]
    pub offset: DVec3,
    /// Its turn about the vertical through its origin (degrees, counter-clockwise).
    #[serde(default)]
    pub rotation: f64,
    /// Whether views show it.
    #[serde(default = "yes")]
    pub visible: bool,
    /// Whether its lines are drawn faint in 2D views.
    #[serde(default)]
    pub halftone: bool,
}

fn yes() -> bool {
    true
}

impl ModelLink {
    /// Why it is not valid as it stands.
    pub fn check(&self) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some("a linked model needs a name".into());
        }
        if self.path.trim().is_empty() {
            return Some("a linked model needs a file".into());
        }
        if self.name.chars().count() > MAX_TEXT || self.path.chars().count() > MAX_TEXT {
            return Some(format!("names and paths are at most {MAX_TEXT} characters"));
        }
        if !self.offset.is_finite() || self.offset.abs().max_element() > MAX_OFFSET {
            return Some(format!("the offset is at most {MAX_OFFSET} m"));
        }
        if !self.rotation.is_finite() {
            return Some("the rotation must be a number".into());
        }
        None
    }

    fn turn(&self) -> (f64, f64) {
        let a = self.rotation.to_radians();
        (a.sin(), a.cos())
    }

    /// A direction of the linked model in this project's coordinates.
    pub fn dir_to_host(&self, v: DVec3) -> DVec3 {
        let (s, c) = self.turn();
        DVec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
    }

    /// A direction of this project in the linked model's coordinates.
    pub fn dir_to_link(&self, v: DVec3) -> DVec3 {
        let (s, c) = self.turn();
        DVec3::new(v.x * c + v.y * s, -v.x * s + v.y * c, v.z)
    }

    /// A point of the linked model in this project's coordinates.
    pub fn to_host(&self, p: DVec3) -> DVec3 {
        self.dir_to_host(p) + self.offset
    }

    /// A point of this project in the linked model's coordinates.
    pub fn to_link(&self, p: DVec3) -> DVec3 {
        self.dir_to_link(p - self.offset)
    }

    /// A plan point of the linked model in this project's plan.
    pub fn plan_to_host(&self, p: DVec2) -> DVec2 {
        self.to_host(p.extend(0.0)).truncate()
    }
}

impl Project {
    pub fn link(&self, id: LinkId) -> Option<&ModelLink> {
        self.links.iter().find(|l| l.id == id)
    }

    /// Drop invalid links and repeated ids.
    pub(crate) fn repair_links(&mut self) -> usize {
        let before = self.links.len();
        let mut ids = std::collections::BTreeSet::new();
        self.links.retain(|l| l.check().is_none() && ids.insert(l.id));
        self.links.truncate(MAX_LINKS);
        before - self.links.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_go_to_the_host_and_back() {
        let l = ModelLink {
            id: LinkId(1),
            name: "Structure".into(),
            path: "structure.ccad".into(),
            offset: DVec3::new(10.0, 5.0, 3.0),
            rotation: 90.0,
            visible: true,
            halftone: false,
        };
        let p = DVec3::new(1.0, 0.0, 2.0);
        let h = l.to_host(p);
        assert!((h - DVec3::new(10.0, 6.0, 5.0)).length() < 1e-12, "{h}");
        assert!((l.to_link(h) - p).length() < 1e-12);
        assert!((l.dir_to_link(l.dir_to_host(DVec3::Y)) - DVec3::Y).length() < 1e-12);
        assert!(l.check().is_none());
        assert!(ModelLink { rotation: f64::NAN, ..l.clone() }.check().is_some());
        assert!(ModelLink { path: " ".into(), ..l }.check().is_some());
    }
}
