//! Trenches (`cc_geom::trench`): their outline in plans and their profile,
//! filled layer by layer, in sections.

use crate::projected::Frame;
use crate::{Drawing2D, LineStyle, Prim};
use cc_core::{ElementKind, LevelId, Project, TypeData};
use cc_geom::ModelGeometry;
use glam::DVec2;

/// The trenches of `level`, and those `seen` says reach under its floor:
/// the edge at the ground and, dashed, the bottom's where the sides slope.
pub(crate) fn plan(
    d: &mut Drawing2D,
    project: &Project,
    geom: &ModelGeometry,
    level: LevelId,
    seen: impl Fn(f64) -> bool,
) {
    for (id, g) in &geom.trenches {
        let own = project.element(*id).is_some_and(|e| e.level == level);
        if !own && !seen(g.top_z) {
            continue;
        }
        for ring in &g.outline {
            d.polyline(ring, true, LineStyle::Projection, Some(*id));
        }
        for ring in &g.bottom_outline {
            d.polyline(ring, true, LineStyle::Hidden, Some(*id));
        }
    }
}

/// Where the section plane of `frame` cuts the trenches: over the earth
/// they are dug in, under what lies in them.
pub(crate) fn section(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, frame: &Frame, scale: u32) {
    let (Some(near), Some((x0, x1))) = (frame.near, frame.crop_x) else { return };
    if geom.trenches.is_empty() || frame.right.z.abs() > 1e-6 {
        return;
    }
    let from = frame.origin + frame.forward * near;
    let (a, b) = ((from + frame.right * x0).truncate(), (from + frame.right * x1).truncate());
    let mut cut = Drawing2D::default();
    for (id, g) in &geom.trenches {
        let default = cc_core::trench::TrenchSpec::default();
        let spec = match project.element(*id).and_then(|e| project.element_type(e.type_id)).map(|t| &t.data) {
            Some(TypeData::Trench(spec)) => spec,
            _ => &default,
        };
        for (layer, ring) in g.legs.iter().flat_map(|l| l.cut(a, b)) {
            let ring: Vec<DVec2> = ring.iter().map(|p| DVec2::new(p.x + x0, p.y - frame.origin.z)).collect();
            crate::cut::cut_fill(
                &mut cut,
                project,
                layer.material(spec),
                ring.clone(),
                crate::cut::spacing(scale),
                Some(*id),
            );
            cut.polyline(&ring, true, LineStyle::Projection, Some(*id));
        }
    }
    // The terrains are drawn before the pipes in them.
    let earth = |p: &Prim| {
        let e = p.element().and_then(|id| project.element(id));
        e.is_some_and(|e| matches!(e.kind, ElementKind::Topography(_)))
    };
    let at = d.prims.iter().rposition(earth).map_or(0, |i| i + 1);
    d.prims.splice(at..at, cut.prims);
}
