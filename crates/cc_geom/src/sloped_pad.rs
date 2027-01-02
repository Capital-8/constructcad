//! Pad footings with a sloped top (#802): a block up to the height of the
//! edges, and above it a frustum up to a flat middle.

use crate::{FoundationGeom, Solid, polygon};
use cc_core::{PadSlope, TypeData};
use glam::{DVec2, DVec3};

/// The body of a pad footing with a sloped top, in world coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct SlopedPad {
    /// The corners of the pad, counter-clockwise.
    pub base: Vec<DVec2>,
    /// The corners of its flat middle, each up the slope from that of `base`.
    pub top: Vec<DVec2>,
    /// Elevations of the bottom, the top of the edges and the flat middle.
    pub z: (f64, f64, f64),
    /// Its volume, exact.
    pub volume: f64,
}

impl SlopedPad {
    /// The body of a pad of type `data`, its top at `top`; `None` for a flat one.
    pub(crate) fn of(data: &TypeData, position: DVec2, rotation_deg: f64, top: f64) -> Option<SlopedPad> {
        let slope: PadSlope = data.pad_slope()?;
        let TypeData::Foundation { width, length, thickness, .. } = data else { return None };
        let bottom = top - thickness;
        Some(SlopedPad {
            base: crate::rect_outline(*width, *length, position, rotation_deg),
            top: crate::rect_outline(slope.top_width, slope.top_length, position, rotation_deg),
            z: (bottom, bottom + slope.edge_thickness, top),
            volume: slope.volume(*width, *length, *thickness),
        })
    }

    /// Its outline at the elevation `z` (that of the nearest face outside it).
    pub fn outline_at(&self, z: f64) -> Vec<DVec2> {
        let (_, edge, top) = self.z;
        let t = ((z - edge) / (top - edge)).clamp(0.0, 1.0);
        self.base.iter().zip(&self.top).map(|(a, b)| a.lerp(*b, t)).collect()
    }

    pub(crate) fn add_to(&self, s: &mut Solid) {
        let (bottom, edge, top) = self.z;
        let at = |pts: &[DVec2], z: f64| pts.iter().map(|p| p.extend(z)).collect::<Vec<DVec3>>();
        let (low, rim, high) = (at(&self.base, bottom), at(&self.base, edge), at(&self.top, top));
        let band = |a: &[DVec3], b: &[DVec3], i: usize| {
            let j = (i + 1) % a.len();
            vec![a[i], a[j], b[j], b[i]]
        };
        let sides = (0..low.len()).map(|i| band(&low, &rim, i));
        let slopes = (0..rim.len()).map(|i| band(&rim, &high, i));
        s.add_polygons(sides.chain(slopes));
        s.add_polygons([low.iter().rev().copied().collect(), high]);
    }
}

impl FoundationGeom {
    /// The plan region cut at the elevation `z` between its bottom and top
    /// (a ring pile cap's with its hole keyed in).
    pub fn cut_region(&self, z: f64) -> Option<Vec<DVec2>> {
        match (&self.sloped, self.holes.is_empty()) {
            (Some(pad), _) => Some(pad.outline_at(z)),
            (None, true) => Some(self.footprint.clone()),
            (None, false) => polygon::keyhole(&self.footprint, &self.holes),
        }
    }
}
