//! Cutting geometry by a 3D view's section box (see
//! [`cc_core::section_box`]): what lies outside the box is taken away, for
//! the views and renderers that work on the solids themselves (the GPU
//! viewport discards the outside per pixel instead).

use crate::rebar::Bar;
use crate::{Face, ModelGeometry, Ray, Solid};
use cc_core::section_box::{FIT_MARGIN, SectionBox};
use glam::DVec3;

/// Points within this of a side count as on it.
const ON_SIDE: f64 = 1e-9;

/// A polygon cut by the plane `n · p <= d` (Sutherland–Hodgman): the part
/// inside, possibly empty.
fn clip_polygon(verts: &[DVec3], n: DVec3, d: f64) -> Vec<DVec3> {
    let mut out = Vec::with_capacity(verts.len() + 2);
    let count = verts.len();
    for i in 0..count {
        let (a, b) = (verts[i], verts[(i + 1) % count]);
        let (da, db) = (n.dot(a) - d, n.dot(b) - d);
        let (a_in, b_in) = (da <= ON_SIDE, db <= ON_SIDE);
        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let t = da / (da - db);
            if t.is_finite() {
                out.push(a + (b - a) * t.clamp(0.0, 1.0));
            }
        }
    }
    out
}

/// A face's part inside the box, `None` when nothing (with any area) is.
pub fn clip_face(face: &Face, planes: &[(DVec3, f64); 6]) -> Option<Face> {
    let mut verts = face.verts.clone();
    for (n, d) in planes {
        if verts.iter().all(|p| n.dot(*p) <= *d + ON_SIDE) {
            continue;
        }
        verts = clip_polygon(&verts, *n, *d);
        if verts.len() < 3 {
            return None;
        }
    }
    let clipped = Face { verts, normal: face.normal, smooth: face.smooth };
    (clipped.area() > 1e-12).then_some(clipped)
}

/// Points of a cut this close are one point.
const JOIN: f64 = 1e-6;

/// Most segments a side's cut of one solid is closed from (a guard on the
/// quadratic chaining).
const MAX_CUT_SEGMENTS: usize = 20_000;

/// The faces closing the cut a side `(n, d)` makes through a closed solid
/// whose kept `faces` are already clipped: the edges they leave on that
/// side, chained into loops, each outer loop with the loops inside it as
/// holes, facing out of the box and `inset` inside it. None when the edges
/// do not close (an open surface is left open).
fn caps(faces: &[Face], n: DVec3, d: f64, inset: f64) -> Vec<Face> {
    let on = |p: DVec3| (n.dot(p) - d).abs() <= 1e-7;
    let mut segments: Vec<(DVec3, DVec3)> = Vec::new();
    for f in faces {
        // A face lying on the side is no cut.
        if f.normal.dot(n).abs() > 0.999 && f.verts.iter().all(|p| on(*p)) {
            continue;
        }
        let k = f.verts.len();
        for i in 0..k {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % k]);
            if on(a) && on(b) && a.distance(b) > JOIN {
                segments.push((a, b));
            }
        }
    }
    if segments.len() < 3 || segments.len() > MAX_CUT_SEGMENTS {
        return Vec::new();
    }
    // The plane's axes, so that counter-clockwise in them faces along `n`.
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let flat = |p: DVec3| glam::DVec2::new(p.dot(u), p.dot(v));
    let lift = |q: glam::DVec2| u * q.x + v * q.y + n * (d - inset);
    // Chain the segments into loops by their ends.
    let mut used = vec![false; segments.len()];
    let mut loops: Vec<Vec<glam::DVec2>> = Vec::new();
    for start in 0..segments.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let first = segments[start].0;
        let mut ring = vec![first];
        let mut at = segments[start].1;
        loop {
            if at.distance(first) <= JOIN {
                break;
            }
            ring.push(at);
            let next = (0..segments.len())
                .find(|&j| !used[j] && (segments[j].0.distance(at) <= JOIN || segments[j].1.distance(at) <= JOIN));
            let Some(j) = next else { return Vec::new() };
            used[j] = true;
            let (a, b) = segments[j];
            at = if a.distance(at) <= JOIN { b } else { a };
        }
        if ring.len() >= 3 {
            loops.push(ring.into_iter().map(flat).collect());
        }
    }
    // Loops inside an odd number of others are holes of the innermost one holding them.
    let holders = |i: usize| -> Vec<usize> {
        (0..loops.len()).filter(|&j| j != i && crate::polygon::contains(&loops[j], loops[i][0])).collect()
    };
    let mut out = Vec::new();
    let depth: Vec<Vec<usize>> = (0..loops.len()).map(holders).collect();
    for (i, outer) in loops.iter().enumerate() {
        if depth[i].len() % 2 == 1 {
            continue;
        }
        let holes: Vec<Vec<glam::DVec2>> = (0..loops.len())
            .filter(|&h| depth[h].len() == depth[i].len() + 1 && depth[h].contains(&i))
            .map(|h| loops[h].clone())
            .collect();
        let ring =
            if holes.is_empty() { Some(crate::polygon::ccw(outer)) } else { crate::polygon::keyhole(outer, &holes) };
        let Some(ring) = ring else { continue };
        let face = Face::new(ring.into_iter().map(lift).collect(), n);
        if face.area() > 1e-12 {
            out.push(face);
        }
    }
    out
}

/// The part of a solid inside the box: `None` when none of it is. Painted
/// faces keep their paint on what is left of them; where a side cuts
/// through a closed solid, faces in its color close the cut.
pub fn clip_solid(solid: &Solid, b: &SectionBox) -> Option<Solid> {
    clip_with_caps(solid, b, 0.0).map(|(mut kept, caps)| {
        kept.faces.extend(caps);
        kept
    })
}

/// The faces of `solid` that close the cuts of the box, `inset` inside it,
/// as a solid of their own (`None` when the box cuts nothing closed).
pub fn caps_of(solid: &Solid, b: &SectionBox, inset: f64) -> Option<Solid> {
    let (mut kept, caps) = clip_with_caps(solid, b, inset)?;
    kept.painted.clear();
    kept.joined.clear();
    kept.faces = caps;
    (!kept.faces.is_empty()).then_some(kept)
}

/// The cap solids of every solid of `geom` the box cuts, `inset` inside it
/// (for a viewport that cuts the rest itself; see [`caps_of`]).
pub fn cap_solids(geom: &ModelGeometry, b: &SectionBox, inset: f64) -> Vec<Solid> {
    geom.solids.iter().filter_map(|s| caps_of(s, b, inset)).collect()
}

/// The part of a solid inside the box and the faces closing its cuts.
fn clip_with_caps(solid: &Solid, b: &SectionBox, inset: f64) -> Option<(Solid, Vec<Face>)> {
    let planes = b.planes();
    let mut out = solid.clone();
    out.faces.clear();
    out.painted.clear();
    for (i, face) in solid.faces.iter().enumerate() {
        if let Some(f) = clip_face(face, &planes) {
            if let Some(look) = solid.painted.get(&i) {
                out.painted.insert(out.faces.len(), look.clone());
            }
            out.faces.push(f);
        }
    }
    out.joined = solid.joined.iter().filter_map(|f| clip_face(f, &planes)).collect();
    if out.faces.is_empty() {
        return None;
    }
    // Close the cuts of the sides that cut it.
    let mut closing = Vec::new();
    for (n, d) in planes {
        if solid.faces.iter().any(|f| f.verts.iter().any(|p| n.dot(*p) > d + ON_SIDE)) {
            closing.extend(caps(&out.faces, n, d, inset));
        }
    }
    Some((out, closing))
}

/// The parts of a bar's center line inside the box, each an open line
/// (a closed bar wholly inside stays closed): what the views draw of it.
fn clip_bar(bar: &Bar, planes: &[(DVec3, f64); 6]) -> Vec<Bar> {
    let inside = |p: &DVec3| planes.iter().all(|(n, d)| n.dot(*p) <= *d + ON_SIDE);
    if bar.points.iter().all(inside) {
        return vec![bar.clone()];
    }
    let closing = bar.closed.then(|| bar.points.first().copied()).flatten();
    let line: Vec<DVec3> = bar.points.iter().copied().chain(closing).collect();
    let mut runs: Vec<Vec<DVec3>> = Vec::new();
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        // The stretch of the segment inside every side.
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (n, d) in planes {
            let (da, db) = (n.dot(a) - d, n.dot(b) - d);
            if da > ON_SIDE && db > ON_SIDE {
                t1 = -1.0;
            } else if da > ON_SIDE {
                t0 = t0.max(da / (da - db));
            } else if db > ON_SIDE {
                t1 = t1.min(da / (da - db));
            }
        }
        if t1 - t0 <= 1e-12 || !(t1 - t0).is_finite() {
            continue;
        }
        let from = if t0 > 0.0 { a.lerp(b, t0) } else { a };
        let to = if t1 < 1.0 { a.lerp(b, t1) } else { b };
        match runs.last_mut() {
            Some(run) if run.last().is_some_and(|p| p.distance(from) < JOIN) => run.push(to),
            _ => runs.push(vec![from, to]),
        }
    }
    // A loop's last run goes on into its first across the point it starts at.
    if closing.is_some() && runs.len() > 1 {
        let meets = runs.last().and_then(|r| r.last()).zip(runs.first().and_then(|r| r.first()));
        if meets.is_some_and(|(a, b)| a.distance(*b) < JOIN)
            && let Some(mut last) = runs.pop()
            && let Some(first) = runs.first_mut()
        {
            last.extend(first.iter().skip(1));
            *first = last;
        }
    }
    runs.into_iter().map(|points| Bar::new(points, false)).collect()
}

/// The geometry with every solid and every reinforcing bar cut by the box
/// (those wholly outside it left out); the rest is kept as it is.
pub fn clip_geometry(geom: &ModelGeometry, b: &SectionBox) -> ModelGeometry {
    let mut out = ModelGeometry { solids: Vec::new(), ..geom.clone() };
    out.solids = geom.solids.iter().filter_map(|s| clip_solid(s, b)).collect();
    let planes = b.planes();
    for set in out.rebar.values_mut() {
        set.bars = set.bars.iter().flat_map(|bar| clip_bar(bar, &planes)).collect();
    }
    out
}

/// The geometry a view shows through its section box: `geom` cut by it
/// when it is on, else `geom` itself.
pub fn shown<'a>(geom: &'a ModelGeometry, b: Option<&SectionBox>) -> std::borrow::Cow<'a, ModelGeometry> {
    match b {
        Some(b) if b.active && b.is_valid() => std::borrow::Cow::Owned(clip_geometry(geom, b)),
        _ => std::borrow::Cow::Borrowed(geom),
    }
}

/// Where `ray` runs inside the box: the distances along it (its direction
/// a unit vector or not) at which it enters and leaves, the entry not
/// before its origin; `None` when it misses the box.
pub fn ray_span(b: &SectionBox, ray: Ray) -> Option<(f64, f64)> {
    let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
    for (n, d) in b.planes() {
        let (along, at) = (n.dot(ray.dir), n.dot(ray.origin) - d);
        if along.abs() < 1e-15 {
            if at > 0.0 {
                return None;
            }
            continue;
        }
        let t = -at / along;
        if along > 0.0 {
            t1 = t1.min(t);
        } else {
            t0 = t0.max(t);
        }
    }
    (t0 <= t1 && t0.is_finite()).then_some((t0, t1))
}

/// The nearest element `shown` accepts that `ray` hits inside the box, and
/// the distance along the ray: what lies outside the box is cut away, so
/// it neither is hit nor hides what is behind it.
pub fn pick(
    geom: &ModelGeometry,
    ray: Ray,
    b: &SectionBox,
    shown: &mut dyn FnMut(cc_core::ElementId) -> bool,
) -> Option<(cc_core::ElementId, f64)> {
    let (t0, t1) = ray_span(b, ray)?;
    let inside = Ray { origin: ray.origin + ray.dir * t0, dir: ray.dir };
    let (id, t) = geom.pick_where(inside, shown)?;
    (t <= t1 - t0).then_some((id, t0 + t))
}

/// An unturned box around the solids of `elements` with [`FIT_MARGIN`]
/// on every side; `None` when none of them has a solid.
pub fn fit(geom: &ModelGeometry, elements: impl IntoIterator<Item = cc_core::ElementId>) -> Option<SectionBox> {
    let ids: std::collections::BTreeSet<_> = elements.into_iter().collect();
    let (lo, hi) = geom
        .solids
        .iter()
        .filter(|s| ids.contains(&s.element))
        .flat_map(|s| s.faces.iter().flat_map(|f| f.verts.iter().copied()))
        .filter(|p| p.is_finite())
        .fold(None, |b: Option<(DVec3, DVec3)>, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))?;
    let m = DVec3::splat(FIT_MARGIN);
    Some(SectionBox::from_corners(lo - m, hi + m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::{Category, ElementId};
    use glam::DVec2;

    fn cube() -> Solid {
        let mut s = Solid::new(ElementId(1), Category::Wall, [200, 200, 200]);
        s.add_box(DVec2::ZERO, DVec2::X, DVec2::Y, 0.0, 2.0, 0.0, 2.0, 0.0, 2.0);
        s
    }

    #[test]
    fn a_solid_half_inside_keeps_its_half() {
        let b = SectionBox::from_corners(DVec3::new(-1.0, -1.0, -1.0), DVec3::new(1.0, 3.0, 3.0));
        let s = clip_solid(&cube(), &b).unwrap();
        let (lo, hi) = s.bounds().unwrap();
        assert!((hi.x - 1.0).abs() < 1e-9 && lo.x.abs() < 1e-9, "{lo} {hi}");
        // The face beyond the box is gone; the cut ones remain, and a cap closes the cut.
        assert_eq!(s.faces.len(), 6);
        let cap = s.faces.last().unwrap();
        assert!((cap.normal - DVec3::X).length() < 1e-9);
        assert!((cap.area() - 4.0).abs() < 1e-9);
        assert!(cap.verts.iter().all(|p| (p.x - 1.0).abs() < 1e-9));
    }

    /// Issue 797: bars are cut where they cross the box, and a loop that
    /// leaves it is what is left of it, in one piece across its first point.
    #[test]
    fn bars_are_cut_with_the_solids() {
        let b = SectionBox::from_corners(DVec3::new(-1.0, -1.0, 1.0), DVec3::new(1.0, 1.0, 1.5));
        let planes = b.planes();
        let line = |pts: &[[f64; 3]], closed: bool| Bar::new(pts.iter().map(|p| DVec3::from(*p)).collect(), closed);
        let cut = clip_bar(&line(&[[0.0, 0.0, 0.0], [0.0, 0.0, 3.0]], false), &planes);
        assert_eq!(cut.len(), 1);
        assert!((cut[0].length() - 0.5).abs() < 1e-9 && (cut[0].points[0].z - 1.0).abs() < 1e-9);
        // A stirrup inside stays closed; one above the box is gone.
        let ring = |z: f64, x: f64| {
            line(&[[x - 0.5, -0.5, z], [x + 0.5, -0.5, z], [x + 0.5, 0.5, z], [x - 0.5, 0.5, z]], true)
        };
        assert_eq!(clip_bar(&ring(1.2, 0.0), &planes), vec![ring(1.2, 0.0)]);
        assert!(clip_bar(&ring(2.0, 0.0), &planes).is_empty());
        // Half out: the side away and half of two others are gone.
        let half = clip_bar(&ring(1.2, 1.0), &planes);
        assert_eq!(half.len(), 1, "{half:?}");
        assert!(!half[0].closed && (half[0].length() - 2.0).abs() < 1e-9, "{half:?}");
    }

    #[test]
    fn a_cut_through_a_hollow_solid_leaves_its_hole_open() {
        // A square tube along z, 4×4 outside with a 2×2 hole, cut by a box ending at z = 1.
        let mut s = Solid::new(ElementId(1), Category::Column, [200, 200, 200]);
        let ring = |r: f64| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| DVec2::new(x, y));
        let (o, i) = (ring(2.0), ring(1.0));
        for k in 0..4 {
            let (a, b) = (o[k], o[(k + 1) % 4]);
            let q = [a.extend(0.0), b.extend(0.0), b.extend(2.0), a.extend(2.0)];
            s.faces.push(Face::of_polygon(q.to_vec()).unwrap());
            let (a, b) = (i[k], i[(k + 1) % 4]);
            let q = [b.extend(0.0), a.extend(0.0), a.extend(2.0), b.extend(2.0)];
            s.faces.push(Face::of_polygon(q.to_vec()).unwrap());
        }
        let b = SectionBox::from_corners(DVec3::splat(-5.0), DVec3::new(5.0, 5.0, 1.0));
        let cut = clip_solid(&s, &b).unwrap();
        let caps: Vec<&Face> = cut.faces.iter().filter(|f| f.verts.iter().all(|p| (p.z - 1.0).abs() < 1e-9)).collect();
        let area: f64 = caps.iter().map(|f| f.area()).sum();
        assert!((area - 12.0).abs() < 1e-9, "{area}");
        assert!(caps.iter().all(|f| (f.normal - DVec3::Z).length() < 1e-9));
    }

    #[test]
    fn caps_alone_lie_inside_the_box() {
        let b = SectionBox::from_corners(DVec3::new(-1.0, -1.0, -1.0), DVec3::new(1.0, 3.0, 3.0));
        let geom = ModelGeometry { solids: vec![cube()], ..Default::default() };
        let caps = cap_solids(&geom, &b, 1e-3);
        assert_eq!(caps.len(), 1);
        assert_eq!(caps[0].faces.len(), 1);
        assert!(caps[0].faces[0].verts.iter().all(|p| (p.x - 0.999).abs() < 1e-9));
        let around = SectionBox::from_corners(DVec3::splat(-1.0), DVec3::splat(3.0));
        assert!(cap_solids(&geom, &around, 1e-3).is_empty());
    }

    #[test]
    fn an_open_surface_is_not_capped() {
        let mut s = cube();
        // Three walls of the cube: its sides but one, no top or bottom.
        s.faces.retain(|f| f.normal.z.abs() < 0.5);
        s.faces.remove(0);
        assert_eq!(s.faces.len(), 3);
        let b = SectionBox::from_corners(DVec3::splat(-1.0), DVec3::new(3.0, 3.0, 1.0));
        let cut = clip_solid(&s, &b).unwrap();
        assert!(cut.faces.iter().all(|f| !f.verts.iter().all(|p| (p.z - 1.0).abs() < 1e-9)));
    }

    #[test]
    fn a_solid_outside_is_left_out_and_one_inside_kept_whole() {
        let far = SectionBox::from_corners(DVec3::splat(5.0), DVec3::splat(6.0));
        assert!(clip_solid(&cube(), &far).is_none());
        let around = SectionBox::from_corners(DVec3::splat(-1.0), DVec3::splat(3.0));
        assert_eq!(clip_solid(&cube(), &around).unwrap().faces, cube().faces);
    }

    #[test]
    fn picking_skips_what_the_box_cuts_away() {
        let mut near = cube();
        near.element = ElementId(2);
        let mut far = cube();
        far.faces.iter_mut().for_each(|f| f.verts.iter_mut().for_each(|p| p.y += 5.0));
        let geom = ModelGeometry { solids: vec![near, far], ..Default::default() };
        let ray = Ray { origin: DVec3::new(1.0, -10.0, 1.0), dir: DVec3::Y };
        assert_eq!(geom.pick_where(ray, &mut |_| true).map(|h| h.0), Some(ElementId(2)));
        // A box around the far cube only: the near one is cut away and hides nothing.
        let b = SectionBox::from_corners(DVec3::new(-1.0, 4.0, -1.0), DVec3::new(3.0, 8.0, 3.0));
        let (id, t) = pick(&geom, ray, &b, &mut |_| true).unwrap();
        assert_eq!(id, ElementId(1));
        assert!((t - 15.0).abs() < 1e-9, "{t}");
        // The part of a solid inside the box is hit where the box cuts it.
        let cut = SectionBox::from_corners(DVec3::new(-1.0, 1.0, -1.0), DVec3::new(3.0, 1.5, 3.0));
        assert!(pick(&geom, ray, &cut, &mut |_| true).is_none());
        let miss = Ray { origin: DVec3::new(10.0, -10.0, 1.0), dir: DVec3::Y };
        assert!(pick(&geom, miss, &b, &mut |_| true).is_none());
    }

    #[test]
    fn fit_wraps_the_elements_with_a_margin() {
        let geom = ModelGeometry { solids: vec![cube()], ..Default::default() };
        let b = fit(&geom, [ElementId(1)]).unwrap();
        assert!(b.contains(DVec3::splat(-FIT_MARGIN + 1e-6), 0.0));
        assert!(!b.contains(DVec3::splat(-FIT_MARGIN - 1e-3), 0.0));
        assert!(fit(&geom, [ElementId(9)]).is_none());
    }
}
