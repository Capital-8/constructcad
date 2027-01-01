//! Finishes on the sides of columns and beams (issue #808): each side of the
//! section may take a finish of the project ([`crate::finish::FinishDef`]),
//! whose build-up gives the layers laid around the structural body. The body,
//! its section and its quantities stay as they are; the layers' geometry is
//! derived (see `cc_geom::member_finish`).

use crate::finish::{FinishDef, FinishUnit};
use crate::{Element, ElementKind, FinishId, Project};
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Most the layers of one side add up to, meters.
pub const MAX_TOTAL: f64 = 0.5;

/// A side of a member's section, by where it faces in the section's axes. A
/// beam's `x` runs to its left, seen from its start, and its `y` up. The
/// facets of a round section belong to the side they face most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberSide {
    XMax,
    YMax,
    XMin,
    YMin,
}

/// The finish of each side that has one.
pub type SideFinishes = BTreeMap<MemberSide, FinishId>;

impl MemberSide {
    pub const ALL: [MemberSide; 4] = [Self::XMax, Self::YMax, Self::XMin, Self::YMin];

    /// The side facing `normal`, an outward direction in the section's axes.
    pub fn facing(normal: DVec2) -> Self {
        match (normal.x.abs() + 1e-9 >= normal.y.abs(), normal.x >= 0.0, normal.y >= 0.0) {
            (true, true, _) => Self::XMax,
            (true, false, _) => Self::XMin,
            (false, _, true) => Self::YMax,
            (false, _, false) => Self::YMin,
        }
    }

    /// The name commands use, a beam's or a column's.
    pub fn code(self, beam: bool) -> &'static str {
        match (self, beam) {
            (Self::XMax, true) => "left",
            (Self::YMax, true) => "top",
            (Self::XMin, true) => "right",
            (Self::YMin, true) => "bottom",
            (Self::XMax, false) => "x_max",
            (Self::YMax, false) => "y_max",
            (Self::XMin, false) => "x_min",
            (Self::YMin, false) => "y_min",
        }
    }

    pub fn from_code(code: &str, beam: bool) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.code(beam).eq_ignore_ascii_case(code.trim()))
    }

    /// The translation key of its name.
    pub fn key(self, beam: bool) -> &'static str {
        match (self, beam) {
            (Self::XMax, true) => "side-left",
            (Self::YMax, true) => "side-top",
            (Self::XMin, true) => "side-right",
            (Self::YMin, true) => "side-bottom",
            (Self::XMax, false) => "side-x-max",
            (Self::YMax, false) => "side-y-max",
            (Self::XMin, false) => "side-x-min",
            (Self::YMin, false) => "side-y-min",
        }
    }

    /// The sides a finish goes on unless told: all but a beam's top.
    pub fn usual(beam: bool) -> &'static [MemberSide] {
        if beam { &[Self::XMax, Self::XMin, Self::YMin] } else { &Self::ALL }
    }
}

/// Whether the element is a beam (`Some(true)`) or a column (`Some(false)`):
/// what takes finishes on its sides.
pub fn takes_finishes(kind: &ElementKind) -> Option<bool> {
    match kind {
        ElementKind::Beam(_) => Some(true),
        ElementKind::Column(_) => Some(false),
        _ => None,
    }
}

/// Swap the sides a mirror in plan swaps: a beam keeps its line, so its left
/// and right change; a column keeps its `x` axis.
pub(crate) fn mirror(finishes: &mut SideFinishes, kind: &ElementKind) {
    let (a, b) = match takes_finishes(kind) {
        Some(true) => (MemberSide::XMax, MemberSide::XMin),
        Some(false) => (MemberSide::YMax, MemberSide::YMin),
        None => return,
    };
    let (fa, fb) = (finishes.remove(&a), finishes.remove(&b));
    finishes.extend(fa.map(|f| (b, f)));
    finishes.extend(fb.map(|f| (a, f)));
}

impl FinishDef {
    /// Thickness of its layers with one, meters.
    pub fn total_thickness(&self) -> f64 {
        self.build_up.iter().flat_map(|b| &b.layers).filter_map(|l| l.thickness).sum()
    }

    /// Why it cannot go on a column or beam (`None`: it can).
    pub fn member_problem(&self) -> Option<String> {
        if self.unit != FinishUnit::SquareMetre {
            return Some(format!("finish '{}' is not measured by area", self.name));
        }
        let total = self.total_thickness();
        if total <= 0.0 {
            return Some(format!("finish '{}' has no build-up layer with a thickness", self.name));
        }
        (total > MAX_TOTAL).then(|| format!("finish '{}' is more than {MAX_TOTAL} m thick", self.name))
    }
}

impl Project {
    /// The columns and beams with finish `id` on a side.
    pub fn finish_members(&self, id: FinishId) -> Vec<crate::ElementId> {
        self.elements.values().filter(|e| e.side_finishes.values().any(|f| *f == id)).map(|e| e.id).collect()
    }

    /// Whether two elements stand together in some phase.
    pub fn coexist(&self, a: &Element, b: &Element) -> bool {
        let from = |e: &Element| self.phase_index(e.phase_created).unwrap_or(0);
        let to = |e: &Element| e.phase_demolished.and_then(|p| self.phase_index(p)).unwrap_or(usize::MAX);
        from(a) < to(b) && from(b) < to(a)
    }

    /// Drop side finishes of finishes that are gone or on elements that take
    /// none; returns how many.
    pub(crate) fn repair_side_finishes(&mut self) -> usize {
        let finishes = &self.finish_types;
        let mut repairs = 0;
        for e in self.elements.values_mut().filter(|e| !e.side_finishes.is_empty()) {
            let before = e.side_finishes.len();
            let takes = takes_finishes(&e.kind).is_some();
            e.side_finishes.retain(|_, f| takes && finishes.contains_key(f));
            repairs += before - e.side_finishes.len();
        }
        repairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_face_their_axes_and_have_names() {
        for (n, side) in [
            (DVec2::X, MemberSide::XMax),
            (DVec2::Y, MemberSide::YMax),
            (DVec2::NEG_X, MemberSide::XMin),
            (DVec2::NEG_Y, MemberSide::YMin),
            (DVec2::new(0.9, 0.3), MemberSide::XMax),
        ] {
            assert_eq!(MemberSide::facing(n), side);
        }
        for beam in [true, false] {
            for side in MemberSide::ALL {
                assert_eq!(MemberSide::from_code(side.code(beam), beam), Some(side));
            }
        }
        assert_eq!(MemberSide::from_code("left", false), None);
    }

    #[test]
    fn a_mirror_swaps_the_sides() {
        let beam = ElementKind::Beam(crate::Beam::new(DVec2::ZERO, DVec2::X, 3.0));
        let mut f = SideFinishes::from([(MemberSide::XMax, FinishId(1)), (MemberSide::YMin, FinishId(2))]);
        mirror(&mut f, &beam);
        assert_eq!(f, SideFinishes::from([(MemberSide::XMin, FinishId(1)), (MemberSide::YMin, FinishId(2))]));
    }
}
