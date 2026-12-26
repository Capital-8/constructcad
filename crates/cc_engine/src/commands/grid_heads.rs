//! How elevations and sections show the grids: how far up and down their
//! lines run, which ends carry a bubble, bubbles moved sideways with an
//! elbow, and grids hidden in one view (issue #774).

use super::annotate::MAX_TAG_OFFSET;
use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref, finite};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::grid::BubbleEnds;
use cc_core::grid_head::{GridHead, MAX_ELBOW_AT, MAX_EXTENT};
use cc_core::tag::{TagPlacement, is_projected};
use cc_core::{ElementId, ElementKind, Project, View};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Adjust how an elevation or a section shows some grids, in one undo step:
/// where their lines end at the `top` and at the `bottom` (y of the view's
/// drawing, meters, which is the height in the project; the bubbles stand
/// past the ends, so `bottom: -1.8` leaves room for rows of dimensions
/// between the ground and the bubbles), which ends carry a bubble (`heads`),
/// a bubble moved sideways off its line with an elbow (`top_elbow`,
/// `bottom_elbow`, for grids close together) and where that elbow kinks
/// (`top_elbow_at`, `bottom_elbow_at`), or hide the grids in this view
/// (`hidden`, as `element_hide_in_view` does). Give several grids to keep
/// their ends aligned. `null` clears a field; `reset` puts the grids back as
/// the view draws them by default (shown, with no elbows) before the other
/// fields apply. Each view keeps its own settings; `tag_set` also moves the
/// bubbles freely and hides them alone.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct GridHeadSet {
    /// Elevation, section or interior elevation, id or name.
    pub view: Ref,
    /// The grids (ids or names).
    pub grids: Vec<Ref>,
    /// Where the lines end at the top, y in the view's drawing, meters (`null`: past what the view draws).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub top: Option<Option<f64>>,
    /// Where the lines end at the bottom, y in the view's drawing, meters (`null`: past what the view draws).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Option<f64>>,
    /// Which ends carry a bubble in this view: `top`, `bottom`, `both` or `none` (`null`: as the grid or its type says).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub heads: Option<Option<String>>,
    /// Hide the grids in this view (line and bubbles), or show them again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// How far the top bubble is moved to the right of its line, meters in the view (negative: to the left; 0: back on it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_elbow: Option<f64>,
    /// How far the bottom bubble is moved to the right of its line, meters in the view (negative: to the left; 0: back on it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_elbow: Option<f64>,
    /// How far along the line from the top bubble its elbow kinks, slanting to the line from there, meters in the view (`null`: a square jog at the line's end).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub top_elbow_at: Option<Option<f64>>,
    /// The same for the bottom bubble.
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub bottom_elbow_at: Option<Option<f64>>,
    /// Put the grids back as the view draws them by default, before the other fields apply.
    #[serde(default)]
    pub reset: bool,
}

/// The names `heads` takes: a grid's line runs up, so its end is the top.
fn heads_code(ends: BubbleEnds) -> &'static str {
    match ends {
        BubbleEnds::End => "top",
        BubbleEnds::Start => "bottom",
        BubbleEnds::Both => "both",
        BubbleEnds::None => "none",
    }
}

fn heads(code: &str) -> Result<BubbleEnds> {
    let found = BubbleEnds::ALL.into_iter().find(|e| heads_code(*e).eq_ignore_ascii_case(code.trim()));
    found.ok_or_else(|| EngineError::invalid(format!("heads is top, bottom, both or none, not {code:?}")))
}

fn extent(v: Option<Option<f64>>, what: &str) -> Result<Option<Option<f64>>> {
    match v {
        Some(Some(y)) if finite(y, what)?.abs() > MAX_EXTENT => {
            Err(EngineError::invalid(format!("{what} stays within {MAX_EXTENT} m of the view's origin")))
        }
        other => Ok(other),
    }
}

fn elbow(v: Option<f64>, what: &str) -> Result<Option<f64>> {
    match v {
        Some(x) if finite(x, what)?.abs() > MAX_TAG_OFFSET => {
            Err(EngineError::invalid(format!("{what} stays within {MAX_TAG_OFFSET} m of the line")))
        }
        other => Ok(other),
    }
}

fn elbow_at(v: Option<Option<f64>>, what: &str) -> Result<Option<Option<f64>>> {
    match v {
        Some(Some(a)) if !(a.is_finite() && (0.0..=MAX_ELBOW_AT).contains(&a)) => {
            Err(EngineError::invalid(format!("{what} is from 0 to {MAX_ELBOW_AT} m")))
        }
        other => Ok(other),
    }
}

/// The grid `r` names, by id or by its name.
fn grid(p: &Project, r: &Ref) -> Result<ElementId> {
    let is_grid = |id: &ElementId| p.element(*id).is_some_and(|e| matches!(e.kind, ElementKind::Grid(_)));
    match r {
        Ref::Id(id) => {
            Some(ElementId(*id)).filter(is_grid).ok_or_else(|| EngineError::not_found(format!("no grid with id {id}")))
        }
        Ref::Name(name) => {
            let mut found = super::create::grids(p).filter(|(_, g)| g.name.trim() == name.trim()).map(|(id, _)| id);
            match (found.next(), found.next()) {
                (Some(id), None) => Ok(id),
                (None, _) => Err(EngineError::not_found(format!("no grid named '{name}'"))),
                _ => Err(EngineError::invalid(format!("several grids are named '{name}'; use the id"))),
            }
        }
    }
}

impl Command for GridHeadSet {
    const NAME: &'static str = "grid_head_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let view = refs::view(p, &self.view)?;
        let current = p.view(view).ok_or_else(|| EngineError::not_found("view"))?;
        if !is_projected(&current.kind) {
            return Err(EngineError::invalid("grid lines are adjusted in elevations and sections"));
        }
        if self.grids.is_empty() {
            return Err(EngineError::invalid("give one grid or more"));
        }
        let ends = match &self.heads {
            Some(Some(code)) => Some(Some(heads(code)?)),
            Some(None) => Some(None),
            None => None,
        };
        let (top, bottom) = (extent(self.top, "top")?, extent(self.bottom, "bottom")?);
        let (top_elbow, bottom_elbow) =
            (elbow(self.top_elbow, "top_elbow")?, elbow(self.bottom_elbow, "bottom_elbow")?);
        let (top_at, bottom_at) =
            (elbow_at(self.top_elbow_at, "top_elbow_at")?, elbow_at(self.bottom_elbow_at, "bottom_elbow_at")?);
        let hidden = self.hidden.or(self.reset.then_some(false));
        let mut changed: Vec<(ElementId, GridHead, TagPlacement)> = Vec::new();
        for r in &self.grids {
            let id = grid(p, r)?;
            let (mut h, mut t) = if self.reset {
                Default::default()
            } else {
                (
                    current.grid_heads.get(&id).copied().unwrap_or_default(),
                    current.tags.get(&id).copied().unwrap_or_default(),
                )
            };
            h.heads = ends.unwrap_or(h.heads);
            h.top = top.unwrap_or(h.top);
            h.bottom = bottom.unwrap_or(h.bottom);
            h.top_elbow_at = top_at.unwrap_or(h.top_elbow_at);
            h.bottom_elbow_at = bottom_at.unwrap_or(h.bottom_elbow_at);
            if let (Some(top), Some(bottom)) = (h.top, h.bottom)
                && top <= bottom
            {
                return Err(EngineError::invalid(format!(
                    "the top of grid {} ({top} m) must be above its bottom ({bottom} m)",
                    id.0
                )));
            }
            if let Some(x) = top_elbow {
                t.offset.x = x;
            }
            if let Some(x) = bottom_elbow {
                t.start_offset.x = x;
            }
            changed.push((id, h, t));
        }
        edit(s, t!("tx-set-grid-head"), |e| {
            let v = e.view_mut(view).ok_or_else(|| EngineError::not_found("view"))?;
            for (id, h, t) in &changed {
                if h.is_default() {
                    v.grid_heads.remove(id);
                } else {
                    v.grid_heads.insert(*id, *h);
                }
                if t.is_default() {
                    v.tags.remove(id);
                } else {
                    v.tags.insert(*id, *t);
                }
                match hidden {
                    Some(true) => {
                        v.graphics.hidden.insert(*id);
                    }
                    Some(false) => {
                        v.graphics.hidden.remove(id);
                    }
                    None => {}
                }
            }
            Ok(())
        })?;
        let p = s.project();
        let grids: Vec<Value> =
            changed.iter().filter_map(|(id, ..)| p.view(view).map(|v| head_json(p, v, *id))).collect();
        Ok(json!({ "view": view.0, "grids": grids }))
    }
}

fn head_json(p: &Project, view: &View, id: ElementId) -> Value {
    let h = view.grid_heads.get(&id).copied().unwrap_or_default();
    let t = view.tags.get(&id).copied().unwrap_or_default();
    let name = p.element(id).and_then(|e| match &e.kind {
        ElementKind::Grid(g) => Some(g.name.clone()),
        _ => None,
    });
    json!({
        "id": id.0,
        "name": name,
        "hidden": view.graphics.hidden.contains(&id),
        "heads": h.heads.map(heads_code),
        "top": h.top,
        "bottom": h.bottom,
        "top_elbow": t.offset.x,
        "bottom_elbow": t.start_offset.x,
        "top_elbow_at": h.top_elbow_at,
        "bottom_elbow_at": h.bottom_elbow_at,
    })
}

/// How an elevation or a section shows each grid, for `view_get` (`null`
/// for other views).
pub fn view_grid_heads_json(p: &Project, view: &View) -> Value {
    if !is_projected(&view.kind) {
        return Value::Null;
    }
    super::create::grids(p).map(|(id, _)| head_json(p, view, id)).collect()
}
