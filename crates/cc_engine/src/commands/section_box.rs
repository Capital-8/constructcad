//! The section box of 3D views (see `cc_core::section_box`).

use super::edit;
use super::views::view_out;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::ViewKind;
use cc_core::section_box::{BoxSide, SectionBox};
use glam::DVec3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Set a 3D view's section box: the box the view shows the model inside
/// of, everything outside it cut away (in the view, its renders, its
/// exports and on sheets). Give `corners` for a new box, `elements` to fit
/// one around them (0.3 m past them on every side), or neither to fit one
/// around the whole model when the view has none; `side` and `offset` move
/// one side of the box; `rotation` turns it about the vertical through its
/// middle; `active` turns the cut on or off, keeping the box; `remove`
/// takes it away. One undo step. Returns the view, its `section_box` among
/// its `params`.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct SectionBoxSet {
    /// The 3D view (id or name).
    pub view: Ref,
    /// Two opposite corners `[x, y, z]` of a new box square to the project's
    /// axes (unless `rotation` turns it), meters; each side at least 0.1 m long.
    #[serde(default)]
    pub corners: Option<[[f64; 3]; 2]>,
    /// Element ids to fit a new box around.
    #[serde(default)]
    pub elements: Option<Vec<u64>>,
    /// The side of the box to move: `left`, `right` (along the box's X),
    /// `front`, `back` (along its Y), `bottom` or `top`.
    #[serde(default)]
    pub side: Option<String>,
    /// How far to move `side` out of the box (negative: into it), meters;
    /// the opposite side stays and the box keeps at least 0.1 m.
    #[serde(default)]
    pub offset: Option<f64>,
    /// The box's turn about the vertical, degrees counter-clockwise (-180 to 180).
    #[serde(default)]
    pub rotation: Option<f64>,
    /// Cut the model by the box (`true`) or show it whole, keeping the box (`false`).
    #[serde(default)]
    pub active: Option<bool>,
    /// Take the box away.
    #[serde(default)]
    pub remove: bool,
}

/// A side of a section box by its name.
pub fn box_side(name: &str) -> Result<BoxSide> {
    Ok(match name {
        "left" => BoxSide::Left,
        "right" => BoxSide::Right,
        "front" => BoxSide::Front,
        "back" => BoxSide::Back,
        "bottom" => BoxSide::Bottom,
        "top" => BoxSide::Top,
        _ => return Err(EngineError::invalid("side is left, right, front, back, bottom or top")),
    })
}

/// A view's 3D section box, `Err` when the view is not a 3D view.
fn current(s: &Session, view: cc_core::ViewId) -> Result<Option<SectionBox>> {
    match s.project().view(view).map(|v| &v.kind) {
        Some(ViewKind::ThreeD { section_box, .. }) => Ok(*section_box),
        Some(_) => Err(EngineError::invalid("only 3D views have a section box")),
        None => Err(EngineError::not_found("view")),
    }
}

impl SectionBoxSet {
    /// The box the parameters give, from the view's box `old`.
    fn new_box(&self, s: &mut Session, view: cc_core::ViewId, old: Option<SectionBox>) -> Result<Option<SectionBox>> {
        if self.remove {
            let others = self.corners.is_some()
                || self.elements.is_some()
                || self.side.is_some()
                || self.offset.is_some()
                || self.rotation.is_some()
                || self.active.is_some();
            if others {
                return Err(EngineError::invalid("remove takes no other change"));
            }
            return Ok(None);
        }
        if self.corners.is_some() && self.elements.is_some() {
            return Err(EngineError::invalid("give corners or elements, not both"));
        }
        if self.side.is_some() != self.offset.is_some() {
            return Err(EngineError::invalid("side and offset go together"));
        }
        let mut b = if let Some([a, c]) = self.corners {
            let (a, c) = (DVec3::from(a), DVec3::from(c));
            if !a.is_finite() || !c.is_finite() {
                return Err(EngineError::invalid("corners must be numbers"));
            }
            SectionBox::from_corners(a, c)
        } else if let Some(ids) = &self.elements {
            let ids = refs::elements(s.project(), ids)?;
            cc_geom::section_box::fit(s.view_geometry(view), ids)
                .ok_or_else(|| EngineError::invalid("the elements have no 3D shape"))?
        } else if let Some(b) = old {
            b
        } else {
            let all: Vec<_> = s.project().elements.keys().copied().collect();
            cc_geom::section_box::fit(s.view_geometry(view), all)
                .ok_or_else(|| EngineError::invalid("the view shows nothing to fit a box around"))?
        };
        if let Some(r) = self.rotation {
            let r = refs::finite(r, "rotation")?;
            if !(-180.0..=180.0).contains(&r) {
                return Err(EngineError::invalid("rotation is -180 to 180 degrees"));
            }
            b.rotation = r;
        }
        if let (Some(side), Some(offset)) = (&self.side, self.offset) {
            b = b.with_side_moved(box_side(side)?, refs::finite(offset, "offset")?);
        }
        if let Some(a) = self.active {
            b.active = a;
        }
        if !b.is_valid() {
            return Err(EngineError::invalid(format!(
                "the box reaches past {} m from the origin",
                cc_core::section_box::MAX_EXTENT
            )));
        }
        Ok(Some(b))
    }
}

impl Command for SectionBoxSet {
    const NAME: &'static str = "section_box_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = refs::view(s.project(), &self.view)?;
        let old = current(s, id)?;
        if self.remove && old.is_none() {
            return Err(EngineError::not_found("section box"));
        }
        let new = self.new_box(s, id, old)?;
        edit(s, t!("tx-section-box"), |e| {
            let v = e.view_mut(id).ok_or_else(|| EngineError::not_found("view"))?;
            if let ViewKind::ThreeD { section_box, .. } = &mut v.kind {
                *section_box = new;
            }
            Ok(())
        })?;
        Ok(view_out(s, id))
    }
}
