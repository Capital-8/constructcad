//! Linked models in 2D views (see [`cc_geom::link`]): a floor or ceiling
//! plan draws the plan of the linked model's level at its cut; elevations,
//! sections and 3D views on sheets paint the linked model with the host's,
//! each hiding what stands behind it (see [`projected::render`]). While the
//! drawing is made what they draw goes by [`cc_geom::link::linked_id`], so
//! the view's categories and filters apply to it; then it belongs to no
//! element of the host (it is not picked nor snapped to), and a link set to
//! halftone draws faint.

use crate::projected::{Frame, Links};
use crate::{Drawing2D, LineStyle, Prim};
use cc_core::link::ModelLink;
use cc_core::{Project, View, ViewKind};
use cc_geom::ModelGeometry;
use cc_geom::link::{LinkedModel, is_linked, linked_id, linked_of};
use glam::DVec2;

/// Add the linked models of `geom` that `view` shows to `d`, the drawing of
/// the view when it is a plan of `project`.
pub(crate) fn plans(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View) {
    let (ViewKind::FloorPlan { level, cut_height, .. } | ViewKind::CeilingPlan { level, cut_height, .. }) = &view.kind
    else {
        return;
    };
    let ceiling = matches!(view.kind, ViewKind::CeilingPlan { .. });
    let cut_z = project.level_elevation(*level) + cut_height;
    for (index, linked) in Links::of(geom, view).shown() {
        d.prims.extend(plan(linked, view, cut_z, ceiling).into_iter().filter_map(|p| tagged(p, index)));
    }
}

/// `prim` of the linked model at `index`, drawn as the element the host
/// knows it by; what belongs to no element of it is left out.
fn tagged(mut prim: Prim, index: usize) -> Option<Prim> {
    let (Prim::Line { element, .. }
    | Prim::Fill { element, .. }
    | Prim::Text { element, .. }
    | Prim::Image { element, .. }) = &mut prim;
    *element = Some(linked_id(index, (*element)?));
    Some(prim)
}

/// Once the view's graphics are applied to `d`, make what it draws of the
/// linked models belong to no element, and halftone links faint.
pub(crate) fn settle(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry) {
    if geom.links.is_empty() {
        return;
    }
    d.prims = std::mem::take(&mut d.prims)
        .into_iter()
        .filter_map(|prim| match prim.element().filter(|id| is_linked(*id) && project.element(*id).is_none()) {
            Some(id) => {
                let link = linked_of(id).and_then(|(index, _)| geom.links.get(index));
                take(prim, link.is_some_and(|l| l.link.halftone))
            }
            None => Some(prim),
        })
        .collect();
}

/// A primitive of a linked model as the host draws it: its model's lines,
/// fills and texts, belonging to no element (faint when `halftone`).
fn take(prim: Prim, halftone: bool) -> Option<Prim> {
    Some(match prim {
        Prim::Line { a, b, style, pen, .. } => {
            let style = if halftone { LineStyle::Faint } else { style };
            Prim::Line { a, b, style, element: None, pen: if halftone { None } else { pen } }
        }
        Prim::Fill { pts, mut color, cut, layer, .. } => {
            if halftone {
                for c in color.iter_mut().take(3) {
                    *c = (f64::from(*c) + (255.0 - f64::from(*c)) * 0.66).round() as u8;
                }
            }
            Prim::Fill { pts, color, element: None, cut, layer }
        }
        Prim::Text { pos, text, size, anchor, angle, color, font, .. } => {
            Prim::Text { pos, text, size, anchor, angle, element: None, color, font }
        }
        Prim::Image { .. } => return None,
    })
}

/// The plan of the linked model's level at the host's cut (`cut_z`, meters
/// above the host's origin): the highest level of the linked model at or
/// under the cut, or its lowest; put in the host's plan.
fn plan(linked: &LinkedModel, view: &View, cut_z: f64, ceiling: bool) -> Vec<Prim> {
    let (p, link) = (&*linked.project, &linked.link);
    let z = cut_z - link.offset.z;
    let level = p.levels.iter().filter(|l| l.elevation <= z + 1e-6).max_by(|a, b| a.elevation.total_cmp(&b.elevation));
    let Some(level) = level.or_else(|| p.levels.first()) else { return Vec::new() };
    let drawn = (view.detail, view.style());
    let d = crate::plan::plan_of(p, &linked.geom, level.id, z - level.elevation, (ceiling, false), view.scale, drawn);
    let turn = link.rotation.to_radians();
    d.prims
        .iter()
        .map(|prim| {
            let mut moved = prim.mapped(|q: DVec2| link.plan_to_host(q));
            if let Prim::Text { angle, .. } = &mut moved {
                *angle += turn;
            }
            moved
        })
        .collect()
}

/// `frame` of the host put in the coordinates of `link`.
pub(crate) fn frame_in(link: &ModelLink, frame: &Frame) -> Frame {
    let mut f = *frame;
    f.origin = link.to_link(frame.origin);
    f.right = link.dir_to_link(frame.right);
    f.up = link.dir_to_link(frame.up);
    f.forward = link.dir_to_link(frame.forward);
    if let Some(eye) = &mut f.eye {
        eye.position = link.to_link(eye.position);
    }
    f
}
