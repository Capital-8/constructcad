//! Linked models (see [`cc_core::link`]) as the views of the host take them:
//! the linked project and its geometry, read by the engine and attached to
//! the host's [`ModelGeometry::links`], with where the link places them.

use crate::{ModelGeometry, Solid};
use cc_core::link::ModelLink;
use cc_core::{ElementId, Project};
use std::sync::Arc;

/// The element a linked model's solids carry in the host when its own id
/// does not fit in [`linked_id`].
pub const LINKED_ELEMENT: ElementId = ElementId(u64::MAX);

/// Ids from here up are of linked elements (see [`linked_id`]).
const LINKED: u64 = 1 << 63;
/// Bits of the linked element's own id; the link's place stands above them.
const ELEMENT_BITS: u32 = 48;

/// The id element `id` of the linked model at `index` in
/// [`ModelGeometry::links`] goes by in the host while a view is drawn: none
/// of the host's elements has it, so it cannot be picked, selected or
/// changed, and [`linked_of`] tells what it stands for.
pub fn linked_id(index: usize, id: ElementId) -> ElementId {
    let index = index as u64;
    if id.0 >> ELEMENT_BITS != 0 || index >= (LINKED >> ELEMENT_BITS) - 1 {
        return LINKED_ELEMENT;
    }
    ElementId(LINKED | (index << ELEMENT_BITS) | id.0)
}

/// Whether `id` stands for an element of a linked model (see [`linked_id`]).
pub fn is_linked(id: ElementId) -> bool {
    id.0 & LINKED != 0
}

/// The place of the linked model in [`ModelGeometry::links`] and the element
/// of it that `id` stands for (see [`linked_id`]).
pub fn linked_of(id: ElementId) -> Option<(usize, ElementId)> {
    let index = usize::try_from((id.0 & !LINKED) >> ELEMENT_BITS).ok()?;
    (is_linked(id) && id != LINKED_ELEMENT).then_some((index, ElementId(id.0 & ((1 << ELEMENT_BITS) - 1))))
}

/// A linked model read from its file.
#[derive(Debug, Clone)]
pub struct LinkedModel {
    /// The link, as the host keeps it.
    pub link: ModelLink,
    pub project: Arc<Project>,
    pub geom: Arc<ModelGeometry>,
}

impl LinkedModel {
    /// The linked model's solids placed in the host, carrying the
    /// [`linked_id`] of their elements, the model being at `index` of the
    /// host's links (their category, colors and materials kept).
    pub fn host_solids(&self, index: usize) -> impl Iterator<Item = Solid> + '_ {
        let link = &self.link;
        self.geom.solids.iter().map(move |s| {
            let mut s = s.clone();
            s.element = linked_id(index, s.element);
            for f in s.faces.iter_mut().chain(s.joined.iter_mut()) {
                for v in &mut f.verts {
                    *v = link.to_host(*v);
                }
                f.normal = link.dir_to_host(f.normal);
            }
            s
        })
    }
}

impl ModelGeometry {
    /// The solids of the visible linked models, placed in the host.
    pub fn linked_solids(&self) -> Vec<Solid> {
        let shown = self.links.iter().enumerate().filter(|(_, l)| l.link.visible);
        shown.flat_map(|(i, l)| l.host_solids(i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    #[test]
    fn linked_ids_tell_what_they_stand_for() {
        for (index, id) in [(0, 0), (3, 17), (99, (1 << 48) - 1)] {
            let host = linked_id(index, ElementId(id));
            assert!(is_linked(host));
            assert_eq!(linked_of(host), Some((index, ElementId(id))));
        }
        // An id of a crafted file that does not fit stands for no element.
        assert_eq!(linked_id(0, ElementId(1 << 48)), LINKED_ELEMENT);
        assert_eq!(linked_id(1 << 20, ElementId(1)), LINKED_ELEMENT);
        assert_eq!(linked_of(LINKED_ELEMENT), None);
        assert_eq!((is_linked(ElementId(7)), linked_of(ElementId(7))), (false, None));
    }

    #[test]
    fn linked_solids_stand_where_the_link_places_them() {
        let doc = crate::build::tests::sample_house();
        let linked = ModelGeometry::build(&doc.project);
        let (lo, hi) = linked.solids[0].bounds().unwrap();
        let (dx, dy) = (hi.x - lo.x, hi.y - lo.y);
        let link = ModelLink {
            id: cc_core::LinkId(1),
            name: "A".into(),
            path: "a.ccad".into(),
            offset: DVec3::new(100.0, 0.0, 10.0),
            rotation: 90.0,
            visible: true,
            halftone: false,
        };
        let mut host = ModelGeometry::default();
        host.links.push(LinkedModel { link, project: Arc::new(doc.project.clone()), geom: Arc::new(linked) });
        let solids = host.linked_solids();
        assert_eq!(solids.len(), host.links[0].geom.solids.len());
        let (a, b) = solids[0].bounds().unwrap();
        // Turned a quarter: X runs along Y, 100 m east and 10 m up.
        assert!((a.z - (lo.z + 10.0)).abs() < 1e-9 && (b.z - (hi.z + 10.0)).abs() < 1e-9);
        assert!((b.y - a.y - dx).abs() < 1e-9 && (b.x - a.x - dy).abs() < 1e-9, "{a} {b}");
        assert!((a.x - (100.0 - hi.y)).abs() < 1e-9 && (a.y - lo.x).abs() < 1e-9, "{a}");
        for (s, own) in solids.iter().zip(&host.links[0].geom.solids) {
            assert_eq!(linked_of(s.element), Some((0, own.element)));
        }
        host.links[0].link.visible = false;
        assert!(host.linked_solids().is_empty());
    }
}
