//! Reinforcement of pad footings: a mesh in the bottom and one in the top,
//! and the starters of the columns that stand on them.

use super::pile_rebar::{Todo, add_sets, bar, diameter, family, length, spacing};
use super::rebar::splice;
use super::{ids_json, rebar};
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref, finite};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use cc_core::{Element, ElementId, ElementKind, FoundationShape, Project, RebarLayout, pad_bars};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The mesh in a pad footing's bottom or top, both ways.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct PadMeshBars {
    /// Bar type id or name of the bars along the footing's width (default: the command's `type`;
    /// in the top, the type nearest 8 mm, or 3/8" in imperial projects).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
    /// Bar type id or name of the bars along its length (default: as the others).
    #[serde(default)]
    pub cross_type: Option<Ref>,
    /// Largest distance between the bars, meters (default 0.15; 6" in imperial projects).
    #[serde(default)]
    pub spacing: Option<f64>,
    /// Largest distance between the bars along its length, meters (default: `spacing`).
    #[serde(default)]
    pub cross_spacing: Option<f64>,
    /// The number of bars along the footing's width, instead of a spacing, 1 to 1000.
    #[serde(default)]
    pub count: Option<u32>,
    /// The number of bars along its length (default: `count`, unless `cross_spacing` is given).
    #[serde(default)]
    pub cross_count: Option<u32>,
    /// The legs the bars' ends turn up the sides by (a top bar's down), meters, at most to the
    /// other face less the cover (default: 20 bar diameters in the bottom, 0, straight, in the top).
    #[serde(default)]
    pub bend: Option<f64>,
}

/// The starters of the columns on a pad footing.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct PadDowelBars {
    /// Bar type id or name (default: that of the column's vertical bars, else the command's `type`).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
    /// Starters of each column, 1 to 200 (default: one beside each vertical bar of the column; in a
    /// column without reinforcement four, or six in a round one).
    #[serde(default)]
    pub count: Option<u32>,
    /// The leg on the bottom mesh, turned out of the column, meters, inside the footing's cover
    /// (default 20 bar diameters; 0 for none).
    #[serde(default)]
    pub leg: Option<f64>,
    /// How far they rise above the column's base, meters (default 40 bar diameters).
    #[serde(default)]
    pub lap: Option<f64>,
    /// Concrete cover in a column without reinforcement, meters (default 0.025; 1 1/2" in
    /// imperial projects).
    #[serde(default)]
    pub cover: Option<f64>,
}

/// Reinforce pad footings (`pads`, or those of `level` or of the project
/// that have no reinforcement yet), one set per family and direction, in one
/// undo step. The sets follow the footing's type and place.
///
/// - `bottom`: a mesh, bars along the footing's width under bars along its
///   length, by `spacing` (evenly spread, at most that far apart) or by
///   `count`, the ends turned up the sides by `bend`.
/// - `top`: a second mesh under the top face (none by default), its ends
///   turned down by `bend`.
/// - `dowels`: the starters of the columns standing on the footing: a leg on
///   the bottom mesh, then up into the column, `lap` above its base, beside
///   its vertical bars. A footing without a column gets none.
///
/// Each family is its values or `false` for none. Bars run from cover to
/// cover; mesh bars longer than `max_length` are lap spliced. Pile caps are
/// reinforced by `pile_cap_rebar_create`. Returns the sets created, the
/// footings reinforced and those `skipped` (`{pad, reason}`).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct PadRebarCreate {
    /// Pad footing ids (default: the pads of `level`, or of the project, that have no
    /// reinforcement).
    #[serde(default)]
    pub pads: Vec<u64>,
    /// Level id or name, when no pads are given.
    #[serde(default)]
    pub level: Option<Ref>,
    /// Bar type id or name of the bottom mesh (default: the type nearest 10 mm; 1/2" in
    /// imperial projects).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
    /// The bottom mesh: its values, or `false` for none.
    #[serde(default)]
    pub bottom: Option<Value>,
    /// The top mesh: its values, or `true` for the defaults (default: none).
    #[serde(default)]
    pub top: Option<Value>,
    /// The column starters: their values, or `false` for none.
    #[serde(default)]
    pub dowels: Option<Value>,
    /// Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).
    #[serde(default)]
    pub cover: Option<f64>,
    /// Longest mesh bar, meters (default: the stock length, 12 m, or 40' in imperial
    /// projects): longer bars are lap spliced. 0 keeps whole bars.
    #[serde(default)]
    pub max_length: Option<f64>,
    /// Lap length of the splices, meters (default: 40 bar diameters).
    #[serde(default)]
    pub lap: Option<f64>,
    /// The part of the structure the sets belong to (e.g. "FOUNDATION"), which schedules filter
    /// and group by (default: none).
    #[serde(default)]
    pub partition: Option<String>,
}

/// Whether `e` is a pad footing that is no pile cap.
fn is_pad(p: &Project, e: &Element) -> bool {
    matches!(&e.kind, ElementKind::Foundation(f) if matches!(f.shape, FoundationShape::Pad { .. }))
        && p.pile_cap(e).is_none()
}

impl PadRebarCreate {
    /// The two sets of a mesh: their types, layouts and splices.
    fn mesh(
        &self,
        p: &Project,
        b: &PadMeshBars,
        top: bool,
        default_type: cc_core::ElementTypeId,
        default_spacing: f64,
    ) -> Result<Vec<(cc_core::ElementTypeId, RebarLayout, Option<cc_core::Splice>)>> {
        let what = if top { "top" } else { "bottom" };
        let first = if b.type_ref.is_some() { bar(p, &b.type_ref, 0.0)? } else { default_type };
        let second = if b.cross_type.is_some() { bar(p, &b.cross_type, 0.0)? } else { first };
        if (b.count.is_some() && b.spacing.is_some()) || (b.cross_count.is_some() && b.cross_spacing.is_some()) {
            return Err(EngineError::invalid(format!("{what}: give a count or a spacing, not both")));
        }
        let gap = spacing(b.spacing.unwrap_or(default_spacing), &format!("{what}: spacing"))?;
        let cross_gap = spacing(b.cross_spacing.unwrap_or(gap), &format!("{what}: cross_spacing"))?;
        let cross_count = b.cross_count.or(b.count.filter(|_| b.cross_spacing.is_none()));
        let mut out = Vec::new();
        for (across, ty, count, spacing) in [(false, first, b.count, gap), (true, second, cross_count, cross_gap)] {
            if count.is_some_and(|n| !(1..=pad_bars::MAX_BARS).contains(&n)) {
                return Err(EngineError::invalid(format!("{what}: count must be 1 to {}", pad_bars::MAX_BARS)));
            }
            let bend = b.bend.unwrap_or(if top { 0.0 } else { 20.0 * diameter(p, ty) });
            let bend = length(bend, &format!("{what}: bend"), pad_bars::MAX_LENGTH)?;
            let layout = RebarLayout::PadMesh { top, across, count: count.unwrap_or(0), spacing, bend };
            out.push((ty, layout, splice(p, ty, self.max_length, self.lap)?));
        }
        Ok(out)
    }
}

impl Command for PadRebarCreate {
    const NAME: &'static str = "pad_rebar_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let [default_cover, default_spacing, main_bar, top_bar, _] = p.defaults().rebar;
        let cover = finite(self.cover.unwrap_or(default_cover), "cover")?.max(0.0);
        let mut skipped: Vec<Value> = Vec::new();
        let mut pads: Vec<&Element> = Vec::new();
        if self.pads.is_empty() {
            let level = self.level.as_ref().map(|r| refs::level(p, r)).transpose()?;
            for e in p.elements.values().filter(|e| level.is_none_or(|l| e.level == l) && is_pad(p, e)) {
                match p.rebar_of(e.id).next() {
                    Some(_) => skipped.push(json!({"pad": e.id.0, "reason": "already reinforced"})),
                    None => pads.push(e),
                }
            }
        } else {
            for id in &self.pads {
                let id = refs::element(p, *id)?;
                let e = p.element(id).filter(|e| is_pad(p, e)).ok_or_else(|| {
                    EngineError::invalid(format!(
                        "element {} is not a pad footing (pile caps take `pile_cap_rebar_create`)",
                        id.0
                    ))
                })?;
                if !pads.iter().any(|o| o.id == id) {
                    pads.push(e);
                }
            }
        }
        let main_type = bar(p, &self.type_ref, main_bar)?;
        let mut sets = Vec::new();
        if let Some(b) = family::<PadMeshBars>(&self.bottom, "bottom")? {
            sets.extend(self.mesh(p, &b, false, main_type, default_spacing)?);
        }
        if self.top.is_some()
            && let Some(b) = family::<PadMeshBars>(&self.top, "top")?
        {
            sets.extend(self.mesh(p, &b, true, rebar::bar_type(p, top_bar)?, default_spacing)?);
        }
        let dowels = family::<PadDowelBars>(&self.dowels, "dowels")?;
        let asked = matches!(self.dowels, Some(Value::Object(_) | Value::Bool(true)));
        let mut todo: Todo = Vec::new();
        let mut reinforced = 0;
        for e in pads {
            if let Some(reason) = cc_geom::pad_rebar::room_problem(p, e, cover) {
                skipped.push(json!({"pad": e.id.0, "reason": reason}));
                continue;
            }
            let columns = cc_geom::pad_rebar::columns_on(p, e);
            if asked && columns.is_empty() {
                skipped.push(json!({"pad": e.id.0, "reason": "no column stands on it to start: no dowels"}));
            }
            if sets.is_empty() && (dowels.is_none() || columns.is_empty()) {
                continue;
            }
            reinforced += 1;
            todo.extend(sets.iter().map(|(ty, layout, splice)| (e.id, e.level, *ty, layout.clone(), *splice)));
            if let Some(b) = dowels.as_ref().filter(|_| !columns.is_empty()) {
                let ty = match (&b.type_ref, column_bars(p, &columns)) {
                    (Some(_), _) => bar(p, &b.type_ref, main_bar)?,
                    (None, Some(ty)) => ty,
                    (None, None) => main_type,
                };
                if b.count == Some(0) {
                    return Err(EngineError::invalid("dowels: count must be at least 1"));
                }
                let d = diameter(p, ty);
                let layout = RebarLayout::PadDowels {
                    count: b.count.unwrap_or(0),
                    leg: length(b.leg.unwrap_or(20.0 * d), "dowels: leg", pad_bars::MAX_LENGTH)?,
                    lap: length(b.lap.unwrap_or(40.0 * d), "dowels: lap", pad_bars::MAX_LENGTH)?,
                    cover: length(b.cover.unwrap_or(default_cover), "dowels: cover", pad_bars::MAX_LENGTH)?,
                };
                todo.push((e.id, e.level, ty, layout, None));
            }
        }
        if todo.is_empty() {
            return Ok(json!({"created": [], "pads": reinforced, "skipped": skipped}));
        }
        let created = add_sets(s, todo, cover, self.partition.as_deref())?;
        Ok(json!({"created": ids_json(&created), "pads": reinforced, "skipped": skipped}))
    }
}

/// The type of the vertical bars of the first of `columns` that has some.
fn column_bars(p: &Project, columns: &[ElementId]) -> Option<cc_core::ElementTypeId> {
    let vertical = |id: &ElementId| {
        p.rebar_of(*id).find(|(_, r)| matches!(r.layout, RebarLayout::Longitudinal { .. })).map(|(e, _)| e.type_id)
    };
    columns.iter().find_map(vertical)
}
