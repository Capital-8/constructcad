//! Dimension ends on the faces of columns and beams (issue #808): an end on
//! a face of the body, or on the face of the finish laid on that side, is
//! tied to the face instead of to a fixed distance from the member's axis,
//! so it follows the section and the finish as they change.

use crate::dim_refs::{DimRef, RefAnchor};
use crate::member_finish::{MemberSide, takes_finishes};
use crate::{Element, ElementKind, Project};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// How near a face an end must be to be on it, meters.
const ON_FACE: f64 = 1e-4;

/// A face of a member: its body's on `side`, or the outside of the finish
/// there (the body's again while the side has no finish).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberFace {
    pub side: MemberSide,
    #[serde(default)]
    pub finished: bool,
}

/// The faces an end is on, along each axis of the member's section (a beam's
/// `x` is across it in plan and its `y` up).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RefFaces {
    #[serde(default)]
    pub x: Option<MemberFace>,
    #[serde(default)]
    pub y: Option<MemberFace>,
}

impl RefFaces {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The faces of the mirrored member (see [`crate::member_finish`]).
    pub(crate) fn mirrored(self, target: &ElementKind) -> Self {
        let swap = |f: MemberFace| MemberFace {
            side: match f.side {
                MemberSide::XMax => MemberSide::XMin,
                MemberSide::XMin => MemberSide::XMax,
                MemberSide::YMax => MemberSide::YMin,
                MemberSide::YMin => MemberSide::YMax,
            },
            ..f
        };
        match takes_finishes(target) {
            Some(true) => Self { x: self.x.map(swap), ..self },
            Some(false) => Self { y: self.y.map(swap), ..self },
            None => self,
        }
    }
}

/// The box of a member's section in the coordinates its dimension ends are
/// kept in: a column's own axes; across a beam's line and above its top (what
/// its heights are measured from).
fn member_box(p: &Project, e: &Element) -> Option<(DVec2, DVec2)> {
    let (lo, hi) = p.type_section(&p.element_type(e.type_id)?.data)?.outline.bbox();
    match &e.kind {
        ElementKind::Column(_) => Some((lo, hi)),
        // A sloped beam has no one height, and an arc beam no one line.
        ElementKind::Beam(b) if b.arc().is_none() && b.rise().abs() < 1e-9 => {
            let across = (b.end - b.start).try_normalize()?.perp();
            let shift = (p.beam_axis(e, b).0 - b.start).dot(across);
            let (bottom, top) = p.beam_z(e, b);
            Some((DVec2::new(lo.x + shift, bottom - top), DVec2::new(hi.x + shift, 0.0)))
        }
        _ => None,
    }
}

/// Where `face` is along its axis.
fn face_at(p: &Project, e: &Element, (lo, hi): (DVec2, DVec2), face: MemberFace) -> f64 {
    let finish = || Some(p.finish_types.get(e.side_finishes.get(&face.side)?)?.total_thickness());
    let depth = if face.finished { finish().unwrap_or(0.0) } else { 0.0 };
    match face.side {
        MemberSide::XMax => hi.x + depth,
        MemberSide::YMax => hi.y + depth,
        MemberSide::XMin => lo.x - depth,
        MemberSide::YMin => lo.y - depth,
    }
}

/// The coordinates of `r` across the faces of `e`: where they are kept.
fn coordinates<'a>(e: &Element, r: &'a mut DimRef) -> [Option<&'a mut f64>; 2] {
    match (&e.kind, &mut r.anchor, &mut r.z) {
        (ElementKind::Column(_), RefAnchor::Local { x, y }, _) => [Some(x), Some(y)],
        (ElementKind::Beam(_), RefAnchor::Line { across, .. }, z) => [Some(across), z.as_mut().map(|h| &mut h.dz)],
        _ => [None, None],
    }
}

impl Project {
    /// `r` with the faces of `e` it is on.
    pub(crate) fn on_faces(&self, e: &Element, mut r: DimRef) -> DimRef {
        let Some(extents) = takes_finishes(&e.kind).and_then(|_| member_box(self, e)) else { return r };
        let on = |at: Option<&mut f64>, sides: [MemberSide; 2]| -> Option<MemberFace> {
            let at = *at?;
            // The body's face first: with no finish both are the same.
            [false, true]
                .into_iter()
                .flat_map(|finished| sides.map(|side| MemberFace { side, finished }))
                .find(|f| (face_at(self, e, extents, *f) - at).abs() < ON_FACE)
        };
        let [x, y] = coordinates(e, &mut r);
        let faces =
            RefFaces { x: on(x, [MemberSide::XMax, MemberSide::XMin]), y: on(y, [MemberSide::YMax, MemberSide::YMin]) };
        r.faces = faces;
        r
    }

    /// `r` with the faces it is on where they are now.
    pub(crate) fn at_faces(&self, e: &Element, mut r: DimRef) -> DimRef {
        if r.faces.is_empty() {
            return r;
        }
        let Some(extents) = member_box(self, e) else { return r };
        let faces = r.faces;
        for (at, face) in coordinates(e, &mut r).into_iter().zip([faces.x, faces.y]) {
            if let (Some(at), Some(face)) = (at, face) {
                *at = face_at(self, e, extents, face);
            }
        }
        r
    }
}
