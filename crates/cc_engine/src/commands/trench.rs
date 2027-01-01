//! Trenches along buried pipes, or along a path (issue #690): their width,
//! layers and depth come from their type, their quantities from the pipes
//! and the ground (see `cc_geom::trench`).

use super::{add_element, created, edit};
use crate::error::{EngineError, Result};
use crate::refs::{self, Point, Ref, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::material::MaterialClass;
use cc_core::trench::{MAX_PATH, MAX_SIDE_ANGLE, MAX_SIZE, Trench, TrenchSpec};
use cc_core::{Category, EditCtx, ElementId, ElementKind, ElementType, ElementTypeId, Project, TypeData};
use cc_geom::trench::{TrenchGeom, Volumes};
use glam::DVec2;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Color of the sand of new trench types.
const SAND_COLOR: [u8; 3] = [222, 203, 158];

/// A new trench type: the usual numbers, bedded in sand and filled with
/// earth, both added to the project when it has none.
fn add_trench_type(e: &mut EditCtx, name: Option<String>, spec: TrenchSpec) -> ElementTypeId {
    let earth = super::topography::ensure_earth(e);
    let sand = super::devices::ensure_material(e, "tpl-mat-sand", MaterialClass::Mortar, SAND_COLOR);
    let or = |given: &str, new: &str| if given.is_empty() { new.to_string() } else { given.to_string() };
    let spec = TrenchSpec {
        bedding_material: or(&spec.bedding_material, &sand),
        surround_material: or(&spec.surround_material, &sand),
        backfill_material: or(&spec.backfill_material, &earth),
        ..spec
    };
    let id = ElementTypeId(e.alloc_id());
    e.add_type(ElementType {
        id,
        name: name.unwrap_or_else(|| t!("tpl-type-trench")),
        data: TypeData::Trench(spec),
        info: Default::default(),
        uid: Default::default(),
    })
}

pub(crate) fn check_spec(spec: &TrenchSpec) -> Result<()> {
    spec.check().map_err(|name| {
        EngineError::invalid(format!("{name} is out of range (up to {MAX_SIZE} m; side_angle up to {MAX_SIDE_ANGLE}°)"))
    })
}

/// Dig a trench for `pipes`, or along a `path` at a `depth`. Pipes that run
/// side by side, near enough for their trenches to overlap, share it. Its
/// width, bedding, cover and sides are its type's (`trench_type_create`,
/// `type_set`); it is measured to the terrain over it, else to its level,
/// and follows the pipes and the terrain. Vertical pipes take no trench, and
/// a pipe is in one trench at most. `element_get` gives its quantities,
/// `trench_takeoff` those of all. A project without a trench type gets one.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct TrenchCreate {
    /// Pipe element ids; or `path`.
    #[serde(default)]
    pub pipes: Vec<u64>,
    /// Center line `[[x, y], …]` in plan of a trench without pipes.
    #[serde(default)]
    pub path: Vec<Point>,
    /// With `path`: meters from the ground to the bottom.
    #[serde(default)]
    pub depth: Option<f64>,
    /// With `path`: level id or name (default: the first).
    #[serde(default)]
    pub level: Option<Ref>,
    /// Type id or name (default: the category's default type).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
}

impl Command for TrenchCreate {
    const NAME: &'static str = "trench_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let (trench, level) = if self.path.is_empty() {
            if self.depth.is_some() || self.level.is_some() {
                return Err(EngineError::invalid("depth and level go with a path; pipes have their own"));
            }
            let mut seen = BTreeSet::new();
            let ids: Vec<ElementId> =
                refs::elements(p, &self.pipes)?.into_iter().filter(|id| seen.insert(*id)).collect();
            let mut level = None;
            for id in &ids {
                let Some((e, ElementKind::Pipe(run))) = p.element(*id).map(|e| (e, &e.kind)) else {
                    return Err(EngineError::invalid(format!("element {} is not a pipe", id.0)));
                };
                if let Some((trench, _)) = p.trenches_of(*id).next() {
                    return Err(EngineError::invalid(format!("pipe {} is already in trench {}", id.0, trench.0)));
                }
                if !run.is_vertical() {
                    level = level.or(Some(e.level));
                }
            }
            let level = level.ok_or_else(|| EngineError::invalid("give at least one pipe that is not vertical"))?;
            (Trench { pipes: ids, ..Default::default() }, level)
        } else {
            if !self.pipes.is_empty() {
                return Err(EngineError::invalid("give pipes or a path, not both"));
            }
            let depth = self.depth.ok_or_else(|| EngineError::invalid("give the depth of the path, in meters"))?;
            let path = self.path.iter().map(|q| point(*q)).collect::<Result<Vec<DVec2>>>()?;
            let trench = Trench { path, depth, ..Default::default() };
            if !trench.is_valid() {
                return Err(EngineError::invalid(format!(
                    "path: 2 to {MAX_PATH} points apart from one another; depth: more than 0, up to {MAX_SIZE} m"
                )));
            }
            (trench, refs::level_or_first(p, self.level.as_ref())?)
        };
        let ty = match (&self.type_ref, p.default_type(Category::Trench)) {
            (None, None) => None,
            (r, _) => Some(refs::type_of(p, Category::Trench, r.as_ref())?),
        };
        let id = edit(s, t!("tx-create-trench"), |e| {
            let type_id = ty.unwrap_or_else(|| add_trench_type(e, None, TrenchSpec::default()));
            Ok(add_element(e, level, type_id, ElementKind::Trench(trench)))
        })?;
        Ok(created(s, id))
    }
}

/// Create a trench type. Lengths in meters.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct TrenchTypeCreate {
    /// Type name (default: the template's trench name).
    #[serde(default)]
    pub name: Option<String>,
    /// Width of the bottom (default: from the pipes and the clearances).
    #[serde(default)]
    pub width: Option<f64>,
    /// Free width on each side of the pipes (default 0.15).
    #[serde(default)]
    pub side_clearance: Option<f64>,
    /// Least width, when it is taken from the pipes (default 0.4).
    #[serde(default)]
    pub min_width: Option<f64>,
    /// Least free width between pipes sharing the trench (default 0.1).
    #[serde(default)]
    pub pipe_spacing: Option<f64>,
    /// Thickness of the bedding under the pipes (default 0.1).
    #[serde(default)]
    pub bedding: Option<f64>,
    /// Material of the bedding (default: sand).
    #[serde(default)]
    pub bedding_material: Option<Ref>,
    /// Thickness of the selected fill over the pipes (default 0.15).
    #[serde(default)]
    pub surround: Option<f64>,
    /// Material of the selected fill (default: sand).
    #[serde(default)]
    pub surround_material: Option<Ref>,
    /// Material of the backfill (default: earth).
    #[serde(default)]
    pub backfill_material: Option<Ref>,
    /// Dig at least to where the top of the pipes would lie this deep under
    /// the ground (default: to the bedding under the pipes where they are).
    #[serde(default)]
    pub min_cover: Option<f64>,
    /// Lean of the sides from the vertical, degrees (default 0, vertical; up to 80).
    #[serde(default)]
    pub side_angle: Option<f64>,
}

impl Command for TrenchTypeCreate {
    const NAME: &'static str = "trench_type_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let material =
            |r: &Option<Ref>| r.as_ref().map(|r| refs::material(p, r)).transpose().map(Option::unwrap_or_default);
        let new = TrenchSpec::default();
        let spec = TrenchSpec {
            width: self.width,
            side_clearance: self.side_clearance.unwrap_or(new.side_clearance),
            min_width: self.min_width.unwrap_or(new.min_width),
            pipe_spacing: self.pipe_spacing.unwrap_or(new.pipe_spacing),
            bedding: self.bedding.unwrap_or(new.bedding),
            bedding_material: material(&self.bedding_material)?,
            surround: self.surround.unwrap_or(new.surround),
            surround_material: material(&self.surround_material)?,
            backfill_material: material(&self.backfill_material)?,
            min_cover: self.min_cover,
            side_angle: self.side_angle.unwrap_or(new.side_angle),
        };
        check_spec(&spec)?;
        let name = self.name.filter(|n| !n.trim().is_empty());
        let id = edit(s, t!("tx-create-trench-type"), |e| Ok(add_trench_type(e, name, spec)))?;
        Ok(json!({ "id": id.0 }))
    }
}

fn volumes(v: &Volumes) -> Value {
    json!({
        "excavation": v.excavation,
        "bedding": v.bedding,
        "surround": v.surround,
        "backfill": v.backfill,
        "pipes": v.pipes,
    })
}

/// What `element_get` and `trench_takeoff` give of a trench.
fn figures(g: &TrenchGeom) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    out.insert("length".into(), json!(g.length));
    out.insert("width".into(), json!(g.width));
    out.insert("depth".into(), json!(g.depth));
    if let Value::Object(v) = volumes(&g.volumes) {
        out.extend(v);
    }
    out.insert("warnings".into(), json!(g.warnings.iter().map(|w| w.code()).collect::<Vec<_>>()));
    out
}

/// The figures `element_get` shows for a trench, as `trench`, with its legs.
pub(crate) fn derived(g: &TrenchGeom, derived: &mut serde_json::Map<String, Value>) {
    let mut out = figures(g);
    let legs: Vec<Value> = g
        .legs
        .iter()
        .map(|l| {
            json!({
                "start": l.start.to_array(),
                "end": l.end.to_array(),
                "width": l.width,
                "bottom": l.bottom,
                "pipes": l.pipes.iter().map(|p| p.0).collect::<Vec<_>>(),
                "volumes": volumes(&l.volumes),
            })
        })
        .collect();
    out.insert("legs".into(), json!(legs));
    derived.insert("trench".into(), Value::Object(out));
}

/// The quantities of the trenches: for each its `length`, greatest `width`
/// and `depth`, and the volumes of the `excavation` (up to the terrain, or
/// the level where there is none), of the `bedding`, of the `surround` (the
/// selected fill, without the pipes), of the `backfill` over it and of the
/// `pipes`; then the `total`. Meters and cubic meters, as dug: no bulking.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct TrenchTakeoff {
    /// Level id or name (default: every level).
    #[serde(default)]
    pub level: Option<Ref>,
}

impl Command for TrenchTakeoff {
    const NAME: &'static str = "trench_takeoff";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let level = self.level.as_ref().map(|r| refs::level(s.project(), r)).transpose()?;
        let (p, g): (&Project, _) = s.project_and_geometry();
        let (mut total, mut length, mut rows) = (Volumes::default(), 0.0, Vec::new());
        for (id, t) in &g.trenches {
            let Some(e) = p.element(*id).filter(|e| level.is_none_or(|l| e.level == l)) else { continue };
            let mut row = figures(t);
            row.insert("id".into(), json!(id.0));
            row.insert("mark".into(), json!(e.mark));
            row.insert("type".into(), json!(p.type_name(e.type_id)));
            rows.push(Value::Object(row));
            length += t.length;
            total.excavation += t.volumes.excavation;
            total.bedding += t.volumes.bedding;
            total.surround += t.volumes.surround;
            total.backfill += t.volumes.backfill;
            total.pipes += t.volumes.pipes;
        }
        let mut sum = volumes(&total);
        sum["length"] = json!(length);
        Ok(json!({ "trenches": rows, "total": sum }))
    }
}
