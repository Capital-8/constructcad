//! The section box of a 3D view: a box, turned about the vertical, that the
//! view shows the model inside of. What lies outside it is cut away, so a
//! 3D view can show one storey, one room or a slice of the building.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// The smallest half size of a section box along each of its axes, meters.
pub const MIN_HALF: f64 = 0.05;
/// The largest distance of any value of a section box from the origin, meters.
pub const MAX_EXTENT: f64 = 1.0e5;
/// How much a box fitted to elements reaches past them on each side, meters.
pub const FIT_MARGIN: f64 = 0.3;

fn yes() -> bool {
    true
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// A box in the model, its sides square to its own axes: the vertical and
/// two horizontal ones turned by `rotation` from the project's X and Y.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SectionBox {
    /// Whether the view cuts the model by the box; off, the box is kept
    /// for when it is turned on again.
    #[serde(default = "yes")]
    pub active: bool,
    /// The middle of the box.
    pub center: DVec3,
    /// Half its size along its own X, Y and Z.
    pub half: DVec3,
    /// Its turn about the vertical through its center, degrees
    /// counter-clockwise (-180 to 180).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
}

/// One side of a section box, named by the axis of the box it faces along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoxSide {
    /// The side towards the box's -X.
    Left,
    /// The side towards the box's +X.
    Right,
    /// The side towards the box's -Y.
    Front,
    /// The side towards the box's +Y.
    Back,
    Bottom,
    Top,
}

impl BoxSide {
    pub const ALL: [BoxSide; 6] =
        [BoxSide::Left, BoxSide::Right, BoxSide::Front, BoxSide::Back, BoxSide::Bottom, BoxSide::Top];

    /// The axis of the box (0 X, 1 Y, 2 Z) and the sign of the side along it.
    pub fn axis(self) -> (usize, f64) {
        match self {
            BoxSide::Left => (0, -1.0),
            BoxSide::Right => (0, 1.0),
            BoxSide::Front => (1, -1.0),
            BoxSide::Back => (1, 1.0),
            BoxSide::Bottom => (2, -1.0),
            BoxSide::Top => (2, 1.0),
        }
    }
}

impl SectionBox {
    /// An active, unturned box from two opposite corners (in any order).
    pub fn from_corners(a: DVec3, b: DVec3) -> Self {
        let (min, max) = (a.min(b), a.max(b));
        let half = ((max - min) / 2.0).max(DVec3::splat(MIN_HALF));
        SectionBox { active: true, center: (min + max) / 2.0, half, rotation: 0.0 }
    }

    /// The box's horizontal X and Y axes in the model.
    pub fn axes(&self) -> (DVec2, DVec2) {
        let (s, c) = self.rotation.to_radians().sin_cos();
        (DVec2::new(c, s), DVec2::new(-s, c))
    }

    /// A model point in the box's own frame (its center at the origin).
    pub fn to_local(&self, p: DVec3) -> DVec3 {
        let (x, y) = self.axes();
        let d = p - self.center;
        DVec3::new(d.truncate().dot(x), d.truncate().dot(y), d.z)
    }

    /// A point of the box's own frame in the model.
    pub fn to_model(&self, l: DVec3) -> DVec3 {
        let (x, y) = self.axes();
        let h = x * l.x + y * l.y;
        self.center + DVec3::new(h.x, h.y, l.z)
    }

    /// The point is inside the box or on its sides (within `tol`).
    pub fn contains(&self, p: DVec3, tol: f64) -> bool {
        let l = self.to_local(p);
        l.x.abs() <= self.half.x + tol && l.y.abs() <= self.half.y + tol && l.z.abs() <= self.half.z + tol
    }

    /// The six sides as planes `(normal, offset)`, each normal pointing
    /// out of the box: a point is inside when `normal · p <= offset` for all.
    pub fn planes(&self) -> [(DVec3, f64); 6] {
        BoxSide::ALL.map(|side| {
            let n = self.side_normal(side);
            (n, n.dot(self.side_center(side)))
        })
    }

    /// The outward unit normal of a side, in the model.
    pub fn side_normal(&self, side: BoxSide) -> DVec3 {
        let (x, y) = self.axes();
        let (axis, sign) = side.axis();
        match axis {
            0 => x.extend(0.0) * sign,
            1 => y.extend(0.0) * sign,
            _ => DVec3::Z * sign,
        }
    }

    /// The middle of a side, in the model.
    pub fn side_center(&self, side: BoxSide) -> DVec3 {
        let (axis, sign) = side.axis();
        let mut l = DVec3::ZERO;
        l[axis] = self.half[axis] * sign;
        self.to_model(l)
    }

    /// The eight corners in the model: bottom ones first, counter-clockwise
    /// from the box's (-X, -Y), then the top ones in the same order.
    pub fn corners(&self) -> [DVec3; 8] {
        let h = self.half;
        let quad = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let mut out = [DVec3::ZERO; 8];
        for (k, z) in [-1.0, 1.0].into_iter().enumerate() {
            for (i, (sx, sy)) in quad.iter().enumerate() {
                out[k * 4 + i] = self.to_model(DVec3::new(sx * h.x, sy * h.y, z * h.z));
            }
        }
        out
    }

    /// The twelve edges as pairs of indices into [`SectionBox::corners`].
    pub const EDGES: [(usize, usize); 12] =
        [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];

    /// The box with one side moved to `offset` along its outward normal
    /// from where it is (positive grows the box); the opposite side stays,
    /// and the box keeps at least its smallest size.
    pub fn with_side_moved(&self, side: BoxSide, offset: f64) -> Self {
        if !offset.is_finite() {
            return *self;
        }
        let (axis, sign) = side.axis();
        let size = (2.0 * self.half[axis] + offset).max(2.0 * MIN_HALF);
        let grown = size / 2.0 - self.half[axis];
        let mut l = DVec3::ZERO;
        l[axis] = grown * sign;
        let mut out = *self;
        out.half[axis] = size / 2.0;
        out.center = self.to_model(l);
        out
    }

    /// Every value is a finite number in range, the box not smaller than
    /// its smallest size.
    pub fn is_valid(&self) -> bool {
        let finite = self.center.is_finite() && self.half.is_finite() && self.rotation.is_finite();
        finite
            && self.center.abs().max_element() <= MAX_EXTENT
            && self.half.max_element() <= MAX_EXTENT
            && self.half.min_element() >= MIN_HALF - 1e-9
            && (-180.0..=180.0).contains(&self.rotation)
    }

    /// Bring the values into range: `None` when they cannot be (a value
    /// that is not a number), else the box with its size and turn bounded.
    pub fn repaired(&self) -> Option<Self> {
        if !(self.center.is_finite() && self.half.is_finite() && self.rotation.is_finite()) {
            return None;
        }
        let mut out = *self;
        out.center = out.center.clamp(DVec3::splat(-MAX_EXTENT), DVec3::splat(MAX_EXTENT));
        out.half = out.half.abs().clamp(DVec3::splat(MIN_HALF), DVec3::splat(MAX_EXTENT));
        out.rotation = wrap_degrees(out.rotation);
        Some(out)
    }
}

/// An angle in degrees brought into -180 to 180.
pub fn wrap_degrees(a: f64) -> f64 {
    let r = a.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned() -> SectionBox {
        SectionBox { active: true, center: DVec3::new(2.0, 1.0, 1.5), half: DVec3::new(2.0, 1.0, 1.5), rotation: 90.0 }
    }

    #[test]
    fn contains_follows_the_turn() {
        let b = turned();
        // Turned a quarter, the box's X runs along the project's Y.
        assert!(b.contains(DVec3::new(2.0, 2.9, 1.0), 0.0));
        assert!(!b.contains(DVec3::new(3.5, 1.0, 1.0), 0.0));
        assert!(b.contains(DVec3::new(2.9, 1.0, 1.0), 0.0));
    }

    #[test]
    fn planes_hold_the_inside() {
        let b = turned();
        let inside = DVec3::new(2.5, 0.0, 0.2);
        let outside = DVec3::new(2.0, 1.0, 3.5);
        assert!(b.planes().iter().all(|(n, d)| n.dot(inside) <= *d + 1e-9));
        assert!(b.planes().iter().any(|(n, d)| n.dot(outside) > *d));
    }

    #[test]
    fn moving_a_side_keeps_the_opposite_one() {
        let b = SectionBox::from_corners(DVec3::ZERO, DVec3::new(4.0, 2.0, 3.0));
        let m = b.with_side_moved(BoxSide::Right, 1.0);
        assert!((m.side_center(BoxSide::Left).x - 0.0).abs() < 1e-9);
        assert!((m.side_center(BoxSide::Right).x - 5.0).abs() < 1e-9);
        let shrunk = b.with_side_moved(BoxSide::Top, -10.0);
        assert!((shrunk.half.z - MIN_HALF).abs() < 1e-9);
        assert!((shrunk.side_center(BoxSide::Bottom).z - 0.0).abs() < 1e-9);
    }

    #[test]
    fn repair_bounds_values_and_drops_nan() {
        let mut b = turned();
        b.half.x = -3.0;
        b.rotation = 270.0;
        let r = b.repaired().unwrap();
        assert!(r.is_valid());
        assert_eq!(r.half.x, 3.0);
        assert_eq!(r.rotation, -90.0);
        b.center.y = f64::NAN;
        assert!(b.repaired().is_none());
    }
}
