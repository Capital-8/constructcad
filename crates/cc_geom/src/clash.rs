//! Clash detection: the elements of one set whose bodies run into those of
//! another (see [`cc_core::clash`]). Bounding boxes sorted along X find the
//! pairs that may touch; the common part of their solids
//! ([`crate::csg::intersect`]) says whether they overlap, how deep and by
//! how much.

use crate::{ModelGeometry, Solid};
use cc_core::clash::{Clash, ClashSet, ClashStatus};
use cc_core::{Category, ElementId, Project};
use glam::DVec3;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The most candidate pairs of solids one run checks.
pub const MAX_CANDIDATES: usize = 200_000;
/// Overlaps sharing less volume than this are touches, not clashes (m³).
const MIN_VOLUME: f64 = 1e-9;

/// A body the run takes: one solid of an element, with its bounds.
struct Item<'a> {
    element: ElementId,
    solid: &'a Solid,
    lo: DVec3,
    hi: DVec3,
}

/// Categories never checked: no body of their own that can be built into.
fn skipped(c: Category) -> bool {
    matches!(c, Category::Room | Category::Area | Category::Topography | Category::Mass)
}

fn items<'a>(project: &Project, geom: &'a ModelGeometry, set: &ClashSet) -> Vec<Item<'a>> {
    geom.solids
        .iter()
        .filter(|s| !s.secondary && !skipped(s.category) && set.takes(s.category))
        .filter(|s| project.element(s.element).is_some())
        .filter_map(|s| {
            let (lo, hi) = s.bounds()?;
            Some(Item { element: s.element, solid: s, lo, hi })
        })
        .collect()
}

/// The pairs never reported: an element and what it hosts or is joined to.
fn related(project: &Project, a: ElementId, b: ElementId) -> bool {
    let hosts = |x: ElementId, y: ElementId| {
        project.element(x).is_some_and(|e| {
            e.as_hosted().is_some_and(|h| h.host == y)
                || matches!(&e.kind, cc_core::ElementKind::Rebar(r) if r.host == y)
        })
    };
    project.joins.contains(&(a, b)) || project.joins.contains(&(b, a)) || hosts(a, b) || hosts(b, a)
}

fn polygons(s: &Solid) -> Vec<Vec<DVec3>> {
    s.faces.iter().map(crate::Face::outward).collect()
}

/// Volume of a closed mesh (divergence theorem over fans of its polygons).
fn mesh_volume(mesh: &[Vec<DVec3>]) -> f64 {
    let mut v = 0.0;
    for poly in mesh {
        let Some(&o) = poly.first() else { continue };
        for w in poly.windows(2).skip(1) {
            v += o.dot(w[0].cross(w[1]));
        }
    }
    (v / 6.0).abs()
}

/// What two elements share, summed over their solids.
#[derive(Default)]
struct Overlap {
    volume: f64,
    lo: Option<(DVec3, DVec3)>,
}

/// The clashes of set `a` with set `b` (each pair once, the element of `a`
/// first; an element in both sets is not checked against itself), deeper
/// than `tolerance` (meters). They come with status `New` and no uid: see
/// [`cc_core::clash::ClashTest::merge_run`]. The second value is whether the
/// run stopped at [`MAX_CANDIDATES`].
pub fn find(project: &Project, geom: &ModelGeometry, a: &ClashSet, b: &ClashSet, tolerance: f64) -> (Vec<Clash>, bool) {
    let left = items(project, geom, a);
    let mut right = items(project, geom, b);
    right.sort_by(|x, y| x.lo.x.total_cmp(&y.lo.x));
    let tolerance = if tolerance.is_finite() { tolerance.max(0.0) } else { 0.0 };
    let mut meshes: HashMap<*const Solid, Vec<Vec<DVec3>>> = HashMap::new();
    let mut overlaps: BTreeMap<(ElementId, ElementId), Overlap> = BTreeMap::new();
    let mut checked: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut candidates = 0usize;
    let mut cut_short = false;
    'outer: for l in &left {
        // Bodies of `right` whose X range starts before `l`'s ends.
        let end = right.partition_point(|r| r.lo.x <= l.hi.x);
        for r in &right[..end] {
            if r.element == l.element || r.hi.x < l.lo.x || !(r.lo.cmple(l.hi).all() && l.lo.cmple(r.hi).all()) {
                continue;
            }
            // Boxes must overlap by more than the tolerance on every axis.
            let common = l.hi.min(r.hi) - l.lo.max(r.lo);
            if common.min_element() <= tolerance {
                continue;
            }
            let key = (l.element.min(r.element), l.element.max(r.element));
            // In an all-against-all test each pair of solids comes twice.
            let pair = (l.solid as *const Solid as usize, r.solid as *const Solid as usize);
            if !checked.insert((pair.0.min(pair.1), pair.0.max(pair.1))) {
                continue;
            }
            if related(project, l.element, r.element) {
                continue;
            }
            candidates += 1;
            if candidates > MAX_CANDIDATES {
                cut_short = true;
                break 'outer;
            }
            meshes.entry(l.solid as *const Solid).or_insert_with(|| polygons(l.solid));
            meshes.entry(r.solid as *const Solid).or_insert_with(|| polygons(r.solid));
            let (Some(ma), Some(mb)) = (meshes.get(&(l.solid as *const Solid)), meshes.get(&(r.solid as *const Solid)))
            else {
                continue;
            };
            let Some(common) = crate::csg::intersect(ma, mb) else { continue };
            let volume = mesh_volume(&common);
            if volume < MIN_VOLUME {
                continue;
            }
            let Some(bounds) = common.iter().flatten().fold(None, |acc: Option<(DVec3, DVec3)>, p| {
                Some(acc.map_or((*p, *p), |(lo, hi)| (lo.min(*p), hi.max(*p))))
            }) else {
                continue;
            };
            let entry = overlaps.entry(key).or_default();
            entry.volume += volume;
            entry.lo = Some(entry.lo.map_or(bounds, |(lo, hi)| (lo.min(bounds.0), hi.max(bounds.1))));
        }
    }
    let in_a: BTreeSet<ElementId> = left.iter().map(|i| i.element).collect();
    let clashes = overlaps
        .into_iter()
        .filter_map(|((x, y), o)| {
            let (lo, hi) = o.lo?;
            let depth = (hi - lo).min_element();
            if depth <= tolerance || o.volume < MIN_VOLUME {
                return None;
            }
            let (a, b) = if in_a.contains(&x) { (x, y) } else { (y, x) };
            Some(Clash {
                a,
                b,
                point: (lo + hi) / 2.0,
                depth,
                volume: o.volume,
                status: ClashStatus::New,
                note: String::new(),
                found: String::new(),
                uid: cc_core::Uid::default(),
            })
        })
        .collect();
    (clashes, cut_short)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_of_a_unit_cube() {
        let p = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
        let cube = vec![
            vec![p(0., 0., 0.), p(0., 1., 0.), p(1., 1., 0.), p(1., 0., 0.)],
            vec![p(0., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(0., 1., 1.)],
            vec![p(0., 0., 0.), p(1., 0., 0.), p(1., 0., 1.), p(0., 0., 1.)],
            vec![p(0., 1., 0.), p(0., 1., 1.), p(1., 1., 1.), p(1., 1., 0.)],
            vec![p(0., 0., 0.), p(0., 0., 1.), p(0., 1., 1.), p(0., 1., 0.)],
            vec![p(1., 0., 0.), p(1., 1., 0.), p(1., 1., 1.), p(1., 0., 1.)],
        ];
        assert!((mesh_volume(&cube) - 1.0).abs() < 1e-12);
    }
}
