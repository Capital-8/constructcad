//! How an elevation or a section shows each grid (issue #774): how far up
//! and down its line runs and which ends carry a bubble. Each view keeps its
//! own [`GridHead`] per grid in [`crate::View::grid_heads`]; a grid with
//! none runs a little past what the view draws, with the bubbles its type
//! (or itself) says. A bubble moved sideways off its line is the view's
//! `TagPlacement` of the grid (`offset` the top one, `start_offset` the
//! bottom one), and a grid hidden in the view is one of its graphics'
//! hidden elements, as in plans.

use crate::grid::BubbleEnds;
use crate::tag::is_projected;
use crate::{Element, ElementId, ElementKind, View};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Farthest a grid's line end is kept from the origin of the view, meters.
pub const MAX_EXTENT: f64 = 1e5;
/// Farthest the kink of a bubble's elbow is kept from it, meters.
pub const MAX_ELBOW_AT: f64 = 1000.0;

/// How one elevation or section shows one grid.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GridHead {
    /// Which ends carry a bubble there: `End` the top, `Start` the bottom
    /// (`None`: as the grid or its type says).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heads: Option<BubbleEnds>,
    /// Where the line ends at the top and at the bottom, y in the view's
    /// drawing (meters); the bubbles stand past them. `None` runs the line a
    /// little past what the view draws.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f64>,
    /// How far along the line from the top bubble the elbow of a bubble
    /// moved sideways kinks, meters in the view; the kink slants to the line
    /// from there (`None`: a square jog at the line's end).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_elbow_at: Option<f64>,
    /// The same for the bottom bubble.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_elbow_at: Option<f64>,
}

impl GridHead {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Repair a view's grid heads against the project's `elements`: those of
/// missing grids or kept by views that are no elevation or section go,
/// values out of reach or not finite are reset, a line upside down gets its
/// own ends back, and heads left as the default are removed. Returns how
/// many problems were fixed.
pub fn repair_view_grid_heads(view: &mut View, elements: &BTreeMap<ElementId, Element>) -> usize {
    let mut n = 0;
    let shown = is_projected(&view.kind);
    view.grid_heads.retain(|id, h| {
        if !(shown && elements.get(id).is_some_and(|e| matches!(e.kind, ElementKind::Grid(_)))) {
            n += 1;
            return false;
        }
        for y in [&mut h.top, &mut h.bottom] {
            if y.is_some_and(|y| !(y.is_finite() && y.abs() <= MAX_EXTENT)) {
                *y = None;
                n += 1;
            }
        }
        if let (Some(top), Some(bottom)) = (h.top, h.bottom)
            && top <= bottom
        {
            (h.top, h.bottom) = (None, None);
            n += 1;
        }
        for at in [&mut h.top_elbow_at, &mut h.bottom_elbow_at] {
            if at.is_some_and(|a| !(a.is_finite() && (0.0..=MAX_ELBOW_AT).contains(&a))) {
                *at = None;
                n += 1;
            }
        }
        !h.is_default()
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_heads_are_repaired() {
        let mut p = crate::Project::from_template();
        let view = p.views.values().find(|v| is_projected(&v.kind)).unwrap().id;
        let id = ElementId(p.alloc_id());
        let grid = crate::Grid { start: glam::DVec2::ZERO, end: glam::DVec2::Y, name: "A".into(), ends: None };
        let e = Element {
            id,
            level: p.levels[0].id,
            type_id: p.default_type(crate::Category::Grid).unwrap(),
            mark: String::new(),
            comments: String::new(),
            kind: ElementKind::Grid(grid),
            uid: Default::default(),
            phase_created: Default::default(),
            phase_demolished: None,
            design_option: None,
            paints: Vec::new(),
            side_finishes: Default::default(),
            plugin_data: Default::default(),
            params: Default::default(),
        };
        p.elements.insert(id, e);
        let elements = p.elements.clone();
        let v = p.views.get_mut(&view).unwrap();
        let bad = GridHead { top: Some(f64::NAN), bottom: Some(-2.0), top_elbow_at: Some(-1.0), ..Default::default() };
        v.grid_heads.insert(id, bad);
        v.grid_heads.insert(ElementId(999_999), GridHead { top: Some(1.0), ..Default::default() });
        assert_eq!(repair_view_grid_heads(v, &elements), 3);
        assert_eq!(v.grid_heads[&id], GridHead { bottom: Some(-2.0), ..Default::default() });
        v.grid_heads.insert(id, GridHead { top: Some(0.0), bottom: Some(1.0), ..Default::default() });
        assert_eq!(repair_view_grid_heads(v, &elements), 1);
        assert!(v.grid_heads.is_empty());
    }
}
