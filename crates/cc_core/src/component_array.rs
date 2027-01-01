//! Arrays of a component's pieces (issue #636): a piece repeated along a
//! line or about a vertical axis, a number of times and at a spacing its
//! expressions give, so louver blades, balusters, shelves or spokes follow
//! the component's size. Expressions read parameters and reference planes:
//! with [`PieceArray::extent`] the copies fill the move from the piece to
//! the last one (`Right - Left`), so an array keeps its ends on two planes.

use crate::component::{ComponentPart, PartError, replace_name};
use crate::expr;
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// Most copies an array makes, the piece itself included: a larger count
/// is brought down to it.
pub const MAX_COPIES: usize = 500;

/// A piece repeated `count` times, itself the first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieceArray {
    pub path: ArrayPath,
    /// How many there are, the piece itself included: an expression, rounded
    /// down (`Length / Spacing + 1`) and kept from 1 to [`MAX_COPIES`].
    pub count: String,
    /// The path's move or angle goes from the first copy to the last, not
    /// from each to the next.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extent: bool,
}

/// Where the copies go; every field is an expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ArrayPath {
    /// Along a line: the move in the component's frame, meters (empty: 0).
    Linear { x: String, y: String, z: String },
    /// About the vertical axis through (`x`, `y`): the angle turned,
    /// degrees counter-clockwise.
    Radial { x: String, y: String, angle: String },
}

/// Where one copy stands: turned about a vertical axis, then moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub shift: DVec3,
    pub center: DVec2,
    /// Radians.
    pub turn: f64,
}

impl Placement {
    /// The piece itself.
    pub const HERE: Self = Self { shift: DVec3::ZERO, center: DVec2::ZERO, turn: 0.0 };

    pub fn plan(&self, p: DVec2) -> DVec2 {
        let turned = match self.turn {
            0.0 => p,
            turn => self.center + DVec2::from_angle(turn).rotate(p - self.center),
        };
        turned + self.shift.truncate()
    }

    pub fn point(&self, p: DVec3) -> DVec3 {
        self.plan(p.truncate()).extend(p.z + self.shift.z)
    }

    /// A copy of `piece` placed here.
    pub fn part(&self, piece: &ComponentPart) -> ComponentPart {
        ComponentPart {
            footprint: piece.footprint.iter().map(|p| self.plan(*p)).collect(),
            z0: piece.z0 + self.shift.z,
            z1: piece.z1 + self.shift.z,
            faces: piece.faces.iter().map(|f| f.iter().map(|p| self.point(*p)).collect()).collect(),
            ..piece.clone()
        }
    }
}

impl PieceArray {
    pub fn expressions_mut(&mut self) -> [&mut String; 4] {
        match &mut self.path {
            ArrayPath::Linear { x, y, z } => [&mut self.count, x, y, z],
            ArrayPath::Radial { x, y, angle } => [&mut self.count, x, y, angle],
        }
    }

    pub fn rename(&mut self, old: &str, new: &str) {
        for e in self.expressions_mut() {
            *e = replace_name(e, old, new);
        }
    }

    /// Where the copies stand, the piece itself first.
    pub fn placements(&self, lookup: &dyn Fn(&str) -> Option<f64>) -> Result<Vec<Placement>, PartError> {
        let value = |field: &'static str, text: &str| match expr::eval(text, lookup) {
            Ok(v) if v.is_finite() => Ok(v),
            Ok(_) => Err(PartError::Degenerate),
            Err(error) => Err(PartError::Expr { field, error }),
        };
        let or_zero = |field: &'static str, text: &str| match text.trim().is_empty() {
            true => Ok(0.0),
            false => value(field, text),
        };
        // (A count a rounding error short of a whole number is that number.)
        let count = (value("count", &self.count)? + 1e-6).floor().clamp(1.0, MAX_COPIES as f64) as usize;
        let part = |i: usize| match self.extent {
            true if count > 1 => i as f64 / (count - 1) as f64,
            _ => i as f64,
        };
        let copies = |f: &dyn Fn(f64) -> Placement| (0..count).map(|i| f(part(i))).collect();
        Ok(match &self.path {
            ArrayPath::Linear { x, y, z } => {
                let step = DVec3::new(or_zero("x", x)?, or_zero("y", y)?, or_zero("z", z)?);
                copies(&|k| Placement { shift: step * k, ..Placement::HERE })
            }
            ArrayPath::Radial { x, y, angle } => {
                let center = DVec2::new(or_zero("x", x)?, or_zero("y", y)?);
                let angle = value("angle", angle)?.to_radians();
                copies(&|k| Placement { center, turn: angle * k, ..Placement::HERE })
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear(count: &str, x: &str, extent: bool) -> PieceArray {
        PieceArray {
            path: ArrayPath::Linear { x: x.into(), y: String::new(), z: String::new() },
            count: count.into(),
            extent,
        }
    }

    fn lookup(name: &str) -> Option<f64> {
        match name {
            "Length" => Some(2.0),
            "Spacing" => Some(0.4),
            _ => None,
        }
    }

    #[test]
    fn copies_follow_their_expressions() {
        // 2 / 0.4 + 1 is six, whatever the rounding.
        let at = linear("Length / Spacing + 1", "Spacing", false).placements(&lookup).unwrap();
        assert_eq!(at.len(), 6);
        assert!((at[5].shift.x - 2.0).abs() < 1e-9);
        // Filling the length instead: the last lands on its end.
        let at = linear("4", "Length", true).placements(&lookup).unwrap();
        assert!((at[1].shift.x - 2.0 / 3.0).abs() < 1e-9 && (at[3].shift.x - 2.0).abs() < 1e-9);
    }

    #[test]
    fn counts_out_of_range_are_brought_into_it() {
        let copies = |count: &str| linear(count, "0.1", true).placements(&lookup).map(|p| p.len());
        assert_eq!(copies("0"), Ok(1));
        assert_eq!(copies("-5"), Ok(1));
        assert_eq!(copies("1e12"), Ok(MAX_COPIES));
        assert!(matches!(copies("Nothing"), Err(PartError::Expr { field: "count", .. })));
        assert!(copies("1 / 0").is_err());
    }

    #[test]
    fn a_radial_array_turns_about_its_axis() {
        let array = PieceArray {
            path: ArrayPath::Radial { x: "1".into(), y: String::new(), angle: "90".into() },
            count: "4".into(),
            extent: false,
        };
        let at = array.placements(&lookup).unwrap();
        assert!(at[1].point(DVec3::new(2.0, 0.0, 0.5)).distance(DVec3::new(1.0, 1.0, 0.5)) < 1e-9);
        assert!(at[2].plan(DVec2::new(2.0, 0.0)).distance(DVec2::ZERO) < 1e-9);
    }
}
