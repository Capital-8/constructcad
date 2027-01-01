//! The ground over a run in plan (issue #691): its profile along the line,
//! and the fewest points that follow it, for pipes laid at a cover depth.

use glam::{DVec2, DVec3};

/// Gaps of the terrain under a line shorter than this are none, meters.
const GAP: f64 = 1e-3;

/// The surface `triangles` along the plan line from `a` to `b`: points
/// `(distance from a, elevation)` in order, one at each triangle edge
/// crossed. `None` when part of the line is off the surface, or it has no
/// length and no surface at `a`.
pub fn ground_profile(triangles: &[[DVec3; 3]], a: DVec2, b: DVec2) -> Option<Vec<(f64, f64)>> {
    let length = a.distance(b);
    if !length.is_finite() {
        return None;
    }
    let dir = (b - a).try_normalize().unwrap_or(DVec2::X);
    let mut pieces: Vec<[(f64, f64); 2]> = Vec::new();
    for t in triangles {
        let [p, q, r] = t.map(|v| v.truncate());
        let area = (q - p).perp_dot(r - p);
        if area.abs() < 1e-12 {
            continue;
        }
        // The part of the line inside the triangle: clipped by its three edges.
        let (mut lo, mut hi) = (0.0_f64, length);
        for (s, e) in [(p, q), (q, r), (r, p)] {
            let edge = (e - s) * area.signum();
            let len = edge.length().max(1e-12);
            // Distance inside the edge, `at + along * d` at the distance `d` along the line.
            let (at, along) = (edge.perp_dot(a - s) / len, edge.perp_dot(dir) / len);
            if along.abs() < 1e-12 {
                if at < -1e-9 {
                    hi = -1.0;
                }
            } else if along > 0.0 {
                lo = lo.max(-at / along);
            } else {
                hi = hi.min(-at / along);
            }
        }
        if hi < lo - 1e-9 {
            continue;
        }
        let z = |d: f64| {
            let v = a + dir * d - p;
            let (u, w) = (v.perp_dot(r - p) / area, (q - p).perp_dot(v) / area);
            t[0].z + u * (t[1].z - t[0].z) + w * (t[2].z - t[0].z)
        };
        let hi = hi.max(lo);
        pieces.push([(lo, z(lo)), (hi, z(hi))]);
    }
    pieces.sort_by(|x, y| x[0].0.total_cmp(&y[0].0).then(x[1].0.total_cmp(&y[1].0)));
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut reached = 0.0;
    for [from, to] in pieces {
        if from.0 > reached + GAP {
            return None;
        }
        for p in [from, to] {
            if out.last().is_none_or(|l| p.0 > l.0 + 1e-6) {
                out.push(p);
            }
        }
        reached = to.0.max(reached);
    }
    let covered = !out.is_empty() && reached >= length - GAP;
    if covered && let Some(last) = out.last_mut() {
        last.0 = length;
    }
    covered.then_some(out)
}

/// The points of `profile` that a polyline needs to stay within `tolerance`
/// of it (its ends always kept).
pub fn simplified(profile: &[(f64, f64)], tolerance: f64) -> Vec<(f64, f64)> {
    let Some(last) = profile.len().checked_sub(1).filter(|n| *n > 0) else { return profile.to_vec() };
    let mut keep = vec![false; profile.len()];
    (keep[0], keep[last]) = (true, true);
    let mut spans = vec![(0, last)];
    while let Some((i, j)) = spans.pop() {
        let (a, b) = (profile[i], profile[j]);
        let run = (b.0 - a.0).max(1e-12);
        let worst = (i + 1..j)
            .map(|k| (k, (profile[k].1 - (a.1 + (b.1 - a.1) * (profile[k].0 - a.0) / run)).abs()))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((k, off)) = worst.filter(|w| w.1 > tolerance) {
            debug_assert!(off.is_finite());
            keep[k] = true;
            spans.extend([(i, k), (k, j)]);
        }
    }
    profile.iter().zip(keep).filter_map(|(p, k)| k.then_some(*p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ridge along Y at x = 5, 2 m high, over 10 × 4 m.
    fn ridge() -> Vec<[DVec3; 3]> {
        let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
        vec![
            [v(0.0, 0.0, 0.0), v(5.0, 0.0, 2.0), v(5.0, 4.0, 2.0)],
            [v(0.0, 0.0, 0.0), v(5.0, 4.0, 2.0), v(0.0, 4.0, 0.0)],
            [v(5.0, 0.0, 2.0), v(10.0, 0.0, 0.0), v(10.0, 4.0, 0.0)],
            [v(5.0, 0.0, 2.0), v(10.0, 4.0, 0.0), v(5.0, 4.0, 2.0)],
        ]
    }

    #[test]
    fn the_profile_follows_the_surface_and_keeps_only_its_breaks() {
        let p = ground_profile(&ridge(), DVec2::new(1.0, 1.0), DVec2::new(9.0, 1.0)).unwrap();
        assert!(p.len() > 3, "a point per edge crossed: {p:?}");
        let s = simplified(&p, 0.01);
        assert_eq!(s.len(), 3, "{s:?}");
        for (got, want) in s.iter().zip([(0.0, 0.4), (4.0, 2.0), (8.0, 0.4)]) {
            assert!((got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9, "{s:?}");
        }
        // Backwards too, along an edge shared by triangles, and at a point.
        assert!(ground_profile(&ridge(), DVec2::new(9.0, 1.0), DVec2::new(1.0, 1.0)).is_some());
        let edge = ground_profile(&ridge(), DVec2::new(5.0, 0.0), DVec2::new(5.0, 4.0)).unwrap();
        assert!(edge.iter().all(|p| (p.1 - 2.0).abs() < 1e-9), "{edge:?}");
        let at = ground_profile(&ridge(), DVec2::new(2.5, 2.0), DVec2::new(2.5, 2.0)).unwrap();
        assert!((at[0].1 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_line_past_the_terrain_has_no_profile() {
        assert!(ground_profile(&ridge(), DVec2::new(1.0, 1.0), DVec2::new(11.0, 1.0)).is_none());
        assert!(ground_profile(&ridge(), DVec2::new(20.0, 1.0), DVec2::new(21.0, 1.0)).is_none());
        assert!(ground_profile(&[], DVec2::ZERO, DVec2::X).is_none());
    }
}
