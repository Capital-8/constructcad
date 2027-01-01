//! Derived room-finish quantities of a room: floor and ceiling plan area,
//! wall face area with opening deductions, and base/skirting run length.
//! Quantities are computed from geometry under the project's
//! [`cc_core::finish::FinishMeasurement`]; nothing is stored on assignments.

use crate::{ModelGeometry, polygon};
use cc_core::finish::AreaBasis;
use cc_core::{Category, Element, ElementKind, Project, Room};
use glam::DVec2;

/// Measured quantities of one room's surfaces. `None` from
/// [`room_finish_quantities`] means the room cannot be measured
/// (unmeasured, never zero).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RoomFinishQuantities {
    /// Floor plan area, m².
    pub floor: f64,
    /// Ceiling plan area, m².
    pub ceiling: f64,
    /// Wall face area (length of the wall-backed edges × clear height less
    /// qualifying openings), m².
    pub wall: f64,
    /// Base/skirting run length (length of the wall-backed edges less
    /// floor-level doors), m.
    pub base_length: f64,
}

/// Measure the room element `e` from its own boundary, edges, walls and
/// hosted openings. Edges without a wall (room separation lines) carry no
/// wall or base finish, and only openings standing at the end of the room's
/// phase are deducted. `None` when the room is not enclosed, or when its
/// gross outline cannot be built under the gross area basis (unmeasured).
pub fn room_finish_quantities(
    project: &Project,
    geom: &ModelGeometry,
    e: &Element,
    room: &Room,
) -> Option<RoomFinishQuantities> {
    let boundary = geom.rooms.get(&e.id)?;
    let phase_index = (!project.phases.is_empty()).then(|| project.created_index(e));
    let phase = phase_index.and_then(|i| project.phases.get(i)).map(|p| p.id);
    let edges = geom.room_edges_at(project, e.level, room.position, phase)?;
    let convention = &project.finish_measurement;
    let plan = plan_area(boundary, &edges, convention.area_basis, &|id| geom.walls.get(&id).map_or(0.0, |w| w.half))?;
    let height = room.height.max(0.0);
    let floor_z = project.level_elevation(e.level);
    let threshold = if convention.opening_threshold.is_finite() { convention.opening_threshold.max(0.0) } else { 0.0 };
    let mut wall = 0.0;
    let mut base = 0.0;
    let mut base_deduct = 0.0;
    for edge in &edges {
        let length = edge.a.distance(edge.b);
        if !length.is_finite() || length <= 0.0 {
            continue;
        }
        let Some(wall_id) = edge.wall else { continue };
        let Some(w) = geom.walls.get(&wall_id) else { continue };
        wall += length * height;
        base += length;
        let ua = w.local(edge.a).0;
        let ub = w.local(edge.b).0;
        let (u0, u1) = if ua.is_finite() && ub.is_finite() {
            (ua.min(ub), ua.max(ub))
        } else {
            continue;
        };
        for o in &w.openings {
            let overlap = (u1.min(o.u1) - u0.max(o.u0)).max(0.0);
            if overlap <= 0.0 {
                continue;
            }
            let Some(opening) = project.element(o.element) else { continue };
            if phase_index.is_some_and(|ph| !project.stands_after(opening, ph)) {
                continue;
            }
            let is_door = matches!(opening.kind, ElementKind::Door(_)) || opening.category() == Category::Door;
            // Every floor-level door interrupts the base, whatever its size.
            if convention.deduct_doors_from_base && is_door && (o.z0 - floor_z) <= 0.01 && o.z1 - floor_z > 0.0 {
                base_deduct += overlap.min(length);
            }
            let full_area = (o.u1 - o.u0).max(0.0) * (o.z1 - o.z0).max(0.0);
            if threshold > 0.0 && full_area <= threshold {
                continue;
            }
            let z0 = (o.z0 - floor_z).max(0.0);
            let z1 = (o.z1 - floor_z).min(height);
            let zh = (z1 - z0).max(0.0);
            if convention.deduct_openings_from_walls && zh > 0.0 {
                wall -= overlap.min(length) * zh;
            }
        }
    }
    let base_length = (base - base_deduct).max(0.0);
    Some(RoomFinishQuantities { floor: plan.max(0.0), ceiling: plan.max(0.0), wall: wall.max(0.0), base_length })
}

/// Plan area of the boundary under `basis`; a gross outline that cannot be
/// built is `None`, never a silent fallback to the net area.
fn plan_area(
    boundary: &[DVec2],
    edges: &[crate::BoundaryEdge],
    basis: AreaBasis,
    half_of: &dyn Fn(cc_core::ElementId) -> f64,
) -> Option<f64> {
    match basis {
        AreaBasis::Net => Some(polygon::area(boundary)),
        AreaBasis::Gross => expanded_area(boundary, edges, half_of),
    }
}

/// Plan area of the boundary expanded outward by half the wall thickness on
/// each wall-backed edge (edges with no wall stay put), by intersecting the
/// shifted edge lines at each vertex.
fn expanded_area(
    boundary: &[DVec2],
    edges: &[crate::BoundaryEdge],
    half_of: &dyn Fn(cc_core::ElementId) -> f64,
) -> Option<f64> {
    if boundary.len() < 3 || edges.len() < 3 {
        return None;
    }
    let ccw = polygon::signed_area(boundary) >= 0.0;
    // Shifted infinite line `(point, direction)` of each edge.
    let lines: Vec<(DVec2, DVec2)> = edges
        .iter()
        .filter_map(|edge| {
            let d = edge.b - edge.a;
            let dir = d.try_normalize()?;
            let thickness = edge.wall.map_or(0.0, half_of);
            let normal = if ccw { DVec2::new(dir.y, -dir.x) } else { DVec2::new(-dir.y, dir.x) };
            Some((edge.a + normal * thickness, dir))
        })
        .collect();
    if lines.len() < 3 {
        return None;
    }
    let n = lines.len();
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let &(p, r) = lines.get((i + n - 1) % n)?;
        let &(q, s) = lines.get(i)?;
        let den = r.perp_dot(s);
        if den.abs() > 1e-12 {
            let t = (q - p).perp_dot(s) / den;
            let point = p + r * t;
            if point.is_finite() {
                pts.push(point);
                continue;
            }
        }
        // Parallel (collinear split or step): use the middle of the shifted
        // end of the previous edge and start of this one.
        let prev = edges.get((i + n - 1) % n);
        let cur = edges.get(i);
        let (Some(prev), Some(cur)) = (prev, cur) else { return None };
        let d = prev.b - prev.a;
        let dir = d.try_normalize()?;
        let thickness = prev.wall.map_or(0.0, half_of);
        let normal = if ccw { DVec2::new(dir.y, -dir.x) } else { DVec2::new(-dir.y, dir.x) };
        let p_end = prev.b + normal * thickness;
        let d2 = cur.b - cur.a;
        let dir2 = d2.try_normalize()?;
        let thickness2 = cur.wall.map_or(0.0, half_of);
        let normal2 = if ccw { DVec2::new(dir2.y, -dir2.x) } else { DVec2::new(-dir2.y, dir2.x) };
        let q_start = cur.a + normal2 * thickness2;
        let mid = (p_end + q_start) * 0.5;
        if !mid.is_finite() {
            return None;
        }
        pts.push(mid);
    }
    Some(polygon::area(&pts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::ElementId;

    #[test]
    fn gross_area_expands_half_thickness_per_edge() {
        // A 4 x 3 rectangle with 0.2 m walls all round: 4.2 x 3.2.
        let boundary = vec![DVec2::new(0.0, 0.0), DVec2::new(4.0, 0.0), DVec2::new(4.0, 3.0), DVec2::new(0.0, 3.0)];
        let edges = vec![
            crate::BoundaryEdge { a: boundary[0], b: boundary[1], wall: Some(ElementId(1)) },
            crate::BoundaryEdge { a: boundary[1], b: boundary[2], wall: Some(ElementId(2)) },
            crate::BoundaryEdge { a: boundary[2], b: boundary[3], wall: Some(ElementId(3)) },
            crate::BoundaryEdge { a: boundary[3], b: boundary[0], wall: Some(ElementId(4)) },
        ];
        let half = |_id: ElementId| 0.1;
        let area = expanded_area(&boundary, &edges, &half).expect("area");
        assert!((area - 4.2 * 3.2).abs() < 1e-9, "{area}");
        // Separator edges (no wall) do not expand.
        let mut open = edges.clone();
        open[1].wall = None;
        let area = expanded_area(&boundary, &open, &half).expect("area");
        assert!(area < 4.2 * 3.2 && area > 4.0 * 3.0, "{area}");
    }

    #[test]
    fn gross_outline_failure_is_unmeasured_not_net() {
        let boundary = vec![DVec2::new(0.0, 0.0), DVec2::new(4.0, 0.0), DVec2::new(4.0, 3.0), DVec2::new(0.0, 3.0)];
        let half = |_id: ElementId| 0.1;
        let net = plan_area(&boundary, &[], AreaBasis::Net, &half).expect("net area");
        assert!((net - 12.0).abs() < 1e-9, "{net}");
        // Without edge geometry the gross outline cannot be built: unmeasured, not net.
        assert_eq!(plan_area(&boundary, &[], AreaBasis::Gross, &half), None);
    }
}
