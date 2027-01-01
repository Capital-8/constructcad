//! Rooms colored by a value in floor plans, with a legend (see
//! [`cc_core::room_colors`]).

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Point, Ref, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::room_colors::{
    ColorBy, MAX_AREA_STEP, MAX_COLORS, MAX_LEGEND_OFFSET, MAX_TEXT, MIN_AREA_STEP, RoomColors, from_hex, to_hex,
};
use cc_core::{ViewId, ViewKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The floor plan named by `view`.
fn floor_plan(s: &Session, view: &Ref) -> Result<ViewId> {
    let id = refs::view(s.project(), view)?;
    match s.project().view(id).map(|v| &v.kind) {
        Some(ViewKind::FloorPlan { structural: false, .. }) => Ok(id),
        _ => Err(EngineError::invalid("room colors are for floor plans")),
    }
}

/// The plan's room colors and the values of its rooms, as JSON.
fn colors_out(s: &mut Session, id: ViewId) -> Value {
    s.view_geometry(id);
    let p = s.project();
    let Some(view) = p.view(id) else { return json!({ "view": id.0 }) };
    let Some(c) = &view.room_colors else { return json!({ "view": id.0, "room_colors": Value::Null }) };
    let geom = s.geom_for(id);
    let entries: Vec<Value> = cc_views::room_colors::entries(p, geom, view, &crate::i18n::tr)
        .into_iter()
        .map(|e| {
            json!({
                "key": e.key,
                "label": e.label,
                "color": to_hex(e.color),
                "own_color": c.colors.contains_key(&e.key),
                "rooms": e.count,
                "area": e.area,
            })
        })
        .collect();
    let legend_at = c.legend_at.or_else(|| cc_views::room_colors::default_legend_at(p, geom, view));
    json!({
        "view": id.0,
        "room_colors": {
            "by": c.by.code(),
            "area_step": c.area_step,
            "legend": c.legend,
            "legend_at": legend_at.map(|p| [p.x, p.y]),
            "legend_placed": c.legend_at.is_some(),
            "title": c.title,
        },
        "entries": entries,
    })
}

/// Color the rooms of a floor plan by a value of theirs, with a legend: by
/// `name`, `number`, `comments` or `area` (ranges of `area_step` square
/// meters). Rooms of one value share a color: one picked for the value, or
/// one given in `colors` (by the value's `key`, as `room_colors_get` lists
/// them, or by its text; `null` gives a value its picked color back).
/// `remove` stops coloring the plan. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RoomColorsSet {
    /// The floor plan (id or name).
    pub view: Ref,
    /// The value that picks the color: `name`, `number`, `comments` or `area`
    /// (needed when the plan colors no rooms yet; changing it keeps the colors given).
    #[serde(default)]
    pub by: Option<String>,
    /// Colors of values, `#rrggbb` (or `null` to drop one), by key or text.
    #[serde(default)]
    pub colors: Option<BTreeMap<String, Option<String>>>,
    /// Size of each range of areas, square meters (0.1 to 100000; default 10).
    #[serde(default)]
    pub area_step: Option<f64>,
    /// Draw the legend (default true).
    #[serde(default)]
    pub legend: Option<bool>,
    /// The legend's top left corner in the plan (`[x, y]`, meters), or `null` for beside the rooms.
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub legend_at: Option<Option<Point>>,
    /// The legend's title (empty: the value's name).
    #[serde(default)]
    pub title: Option<String>,
    /// Stop coloring the plan's rooms.
    #[serde(default)]
    pub remove: bool,
}

impl Command for RoomColorsSet {
    const NAME: &'static str = "room_colors_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = floor_plan(s, &self.view)?;
        let current = s.project().view(id).and_then(|v| v.room_colors.clone());
        let next = if self.remove {
            None
        } else {
            let by = match self.by.as_deref() {
                Some(code) => Some(ColorBy::from_code(code).ok_or_else(|| {
                    EngineError::invalid(format!("unknown `by` {code:?}: name, number, comments or area"))
                })?),
                None => None,
            };
            let mut c = match (current, by) {
                (Some(mut c), Some(by)) => {
                    c.by = by;
                    c
                }
                (Some(c), None) => c,
                (None, Some(by)) => RoomColors::new(by),
                (None, None) => RoomColors::new(ColorBy::Name),
            };
            if let Some(step) = self.area_step {
                if !step.is_finite() || !(MIN_AREA_STEP..=MAX_AREA_STEP).contains(&step) {
                    return Err(EngineError::invalid(format!(
                        "area_step must be {MIN_AREA_STEP} to {MAX_AREA_STEP} square meters"
                    )));
                }
                c.area_step = step;
            }
            if let Some(on) = self.legend {
                c.legend = on;
            }
            if let Some(at) = self.legend_at {
                c.legend_at = match at {
                    Some(p) => {
                        let p = point(p)?;
                        if p.abs().max_element() > MAX_LEGEND_OFFSET {
                            return Err(EngineError::invalid("legend_at is too far"));
                        }
                        Some(p)
                    }
                    None => None,
                };
            }
            if let Some(title) = self.title {
                if title.chars().count() > MAX_TEXT {
                    return Err(EngineError::invalid(format!("the title is at most {MAX_TEXT} characters")));
                }
                c.title = title.trim().to_string();
            }
            for (value, color) in self.colors.unwrap_or_default() {
                let key = match c.by {
                    ColorBy::Area => value.trim().to_string(),
                    _ => value.trim().to_lowercase(),
                };
                if key.chars().count() > MAX_TEXT {
                    return Err(EngineError::invalid(format!("values are at most {MAX_TEXT} characters")));
                }
                match color {
                    Some(hex) => {
                        let rgb = from_hex(&hex)
                            .ok_or_else(|| EngineError::invalid(format!("{hex:?} is not a #rrggbb color")))?;
                        c.colors.insert(key, rgb);
                    }
                    None => {
                        c.colors.remove(&key);
                    }
                }
            }
            if c.colors.len() > MAX_COLORS {
                return Err(EngineError::invalid(format!("at most {MAX_COLORS} colors")));
            }
            Some(c)
        };
        edit(s, t!("tx-room-colors"), |e| {
            let v = e.view_mut(id).ok_or_else(|| EngineError::not_found("view"))?;
            v.room_colors = next;
            Ok(())
        })?;
        Ok(colors_out(s, id))
    }
}

/// How a floor plan colors its rooms (`room_colors`, `null` when it does
/// not) and the values of its rooms, in the legend's order: each with its
/// `key`, the `label` the legend writes, its `color`, whether the color was
/// given (`own_color`), and the number of `rooms` and their `area`.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RoomColorsGet {
    /// The floor plan (id or name).
    pub view: Ref,
}

impl Command for RoomColorsGet {
    const NAME: &'static str = "room_colors_get";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = floor_plan(s, &self.view)?;
        Ok(colors_out(s, id))
    }
}
