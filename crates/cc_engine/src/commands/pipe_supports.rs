//! Supports along pipes (issue #697): a component on each pipe every so
//! often, as far apart as its series says for its size (see
//! `cc_core::pipe_support`).

use super::{add_element, edit};
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref, finite};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::material::MaterialClass;
use cc_core::pipe_support::{COLD, HOT, MAX_SPACING, MAX_TEMPERATURE, MIN_SPACING, Stop, SupportRow, positions};
use cc_core::{
    Category, Component, ComponentHost, EditCtx, Element, ElementId, ElementKind, ElementType, ElementTypeId,
    MepSegment, Project, SystemKind, TypeData,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// How near two pipes' ends are to meet, meters.
const TOUCH: f64 = 0.005;
/// Most supports made by one command.
const MAX_TOTAL: usize = 50_000;

/// Set supports along pipes: one near each end (a fitting, a change of
/// direction), one on each side of a valve and one past each branch,
/// `end_distance` away, and the others shared evenly between them, no
/// farther apart than the pipe's size allows. That distance is its series'
/// (`pipe_series_supports_set`), else an indicative one for its material
/// and diameter, which the maker's figures should replace. Buried pipes,
/// and the parts of a pipe inside a floor slab, take none. Supports are
/// components: they follow their pipe, go with it, and hang from the slab
/// over them when there is one within `max_hanger`. Run again, the command
/// replaces the supports the pipes had, keeping their type.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct PipeSupportsCreate {
    /// Pipe element ids; or `system`, or `level`.
    #[serde(default)]
    pub pipes: Vec<u64>,
    /// Every pipe of this system: id or name.
    #[serde(default)]
    pub system: Option<Ref>,
    /// Every pipe of this level: id or name.
    #[serde(default)]
    pub level: Option<Ref>,
    /// Component type of the supports, id or name; one whose service data is
    /// `PipeSupport` (default: the type the pipe's supports have, else the
    /// project's first, else a new clamp).
    #[serde(default, rename = "type")]
    pub type_ref: Option<Ref>,
    /// Greatest distance between supports of horizontal and sloped pipes, meters (default: by size).
    #[serde(default)]
    pub horizontal: Option<f64>,
    /// Greatest distance between supports of risers, meters (default: by size).
    #[serde(default)]
    pub vertical: Option<f64>,
    /// Distance from a fitting or valve to its support, meters (default 0.15; at most half the spacing).
    #[serde(default)]
    pub end_distance: Option<f64>,
    /// Temperature of the fluid, °C (default 60 for hot water systems, 20 for the rest).
    #[serde(default)]
    pub temperature: Option<f64>,
    /// Longest hanger to a slab over the pipe, meters (default 2; 0 for no hangers).
    #[serde(default)]
    pub max_hanger: Option<f64>,
}

/// A floor slab in the way of pipes: outline, holes, underside and top.
struct Slab<'a> {
    floor: &'a cc_core::Floor,
    low: f64,
    high: f64,
}

impl Slab<'_> {
    fn covers(&self, at: glam::DVec2) -> bool {
        let inside = |ring: &[glam::DVec2]| cc_geom::polygon::contains(ring, at);
        inside(&self.floor.boundary) && !self.floor.openings.iter().chain(&self.floor.cuts).any(|h| inside(h))
    }
}

fn slabs(p: &Project) -> Vec<Slab<'_>> {
    p.elements
        .values()
        .filter_map(|e| {
            let ElementKind::Floor(floor) = &e.kind else { return None };
            let high = p.level_elevation(e.level) + floor.height_offset;
            Some(Slab { floor, low: high - p.thickness_of(e), high })
        })
        .collect()
}

/// The pipes ending at the ends of `run`, and those branching off it.
struct Joints {
    /// The pipe each end goes on into in a straight line, alone.
    on: [Option<ElementId>; 2],
    branches: Vec<f64>,
}

fn joints(e: &Element, s: &MepSegment, others: &[(&Element, glam::DVec3, glam::DVec3)], z: f64) -> Joints {
    let (a, b) = s.points(z);
    let axis = b - a;
    let length = axis.length();
    let dir = axis / length.max(1e-9);
    let mut at_ends: [Vec<(&Element, glam::DVec3)>; 2] = [Vec::new(), Vec::new()];
    let mut branches = Vec::new();
    for (o, oa, ob) in others.iter().filter(|(o, ..)| o.id != e.id) {
        for (near, far) in [(*oa, *ob), (*ob, *oa)] {
            let along = (near - a).dot(dir);
            if near.distance(a) < TOUCH {
                at_ends[0].push((o, far));
            } else if near.distance(b) < TOUCH {
                at_ends[1].push((o, far));
            } else if along > 0.0 && along < length && near.distance(a + dir * along) < TOUCH {
                branches.push(along);
            }
        }
        // An end of this one in the middle of the other is a branch: a fitting.
        for (i, end) in [a, b].into_iter().enumerate() {
            let line = *ob - *oa;
            let t = (end - *oa).dot(line) / line.length_squared().max(1e-12);
            let inside = t > 0.0 && t < 1.0 && end.distance(*oa) >= TOUCH && end.distance(*ob) >= TOUCH;
            if inside && end.distance(*oa + line * t) < TOUCH {
                at_ends[i].extend([(*o, *oa), (*o, *ob)]);
            }
        }
    }
    let ends = [(a, -dir), (b, dir)];
    let on = [0, 1].map(|i| {
        let [(o, far)] = at_ends[i][..] else { return None };
        let (end, out) = ends[i];
        let straight = (far - end).normalize_or_zero().dot(out) > 1.0 - 1e-6;
        (straight && o.type_id == e.type_id).then_some(o.id)
    });
    Joints { on, branches }
}

/// The supports on `pipe`.
fn supports_on(p: &Project, pipe: ElementId) -> impl Iterator<Item = &Element> {
    p.components_on(pipe).filter(|e| p.is_pipe_support(e.type_id))
}

/// Take away the supports of `pipe` (one that was buried).
pub(crate) fn remove_from(e: &mut EditCtx, pipe: ElementId) -> usize {
    let old: Vec<ElementId> = supports_on(e.project(), pipe).map(|x| x.id).collect();
    for id in &old {
        e.remove_element(*id);
    }
    old.len()
}

/// The built-in clamp as a new type of the project.
fn add_clamp_type(e: &mut EditCtx) -> ElementTypeId {
    let (component, name, def) = cc_core::pipe_support::library(&|k| crate::i18n::tr(k));
    super::devices::ensure_material(e, "tpl-mat-steel", MaterialClass::Metal, [160, 165, 170]);
    let id = ElementTypeId(e.alloc_id());
    e.add_type(ElementType {
        id,
        name,
        data: TypeData::Component { component, def },
        info: Default::default(),
        uid: Default::default(),
    })
}

/// The supports planned on one pipe.
struct Plan {
    pipe: ElementId,
    level: cc_core::LevelId,
    /// Their type; none to make one.
    type_id: Option<ElementTypeId>,
    riser: bool,
    /// Meters along the pipe, and the hanger.
    at: Vec<(f64, f64)>,
}

fn in_range(v: Option<f64>, name: &str, range: std::ops::RangeInclusive<f64>) -> Result<Option<f64>> {
    let v = v.map(|v| finite(v, name)).transpose()?;
    if v.is_some_and(|v| !range.contains(&v)) {
        return Err(EngineError::invalid(format!("{name} must be from {} to {}", range.start(), range.end())));
    }
    Ok(v)
}

impl Command for PipeSupportsCreate {
    const NAME: &'static str = "pipe_supports_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let given = [!self.pipes.is_empty(), self.system.is_some(), self.level.is_some()];
        if given.iter().filter(|g| **g).count() != 1 {
            return Err(EngineError::invalid("give pipes, a system or a level"));
        }
        let is_pipe = |e: &&Element| matches!(e.kind, ElementKind::Pipe(_));
        let ids: BTreeSet<ElementId> = if let Some(r) = &self.system {
            let system = refs::system(p, r)?;
            let of = p.elements.values().filter(is_pipe).filter(|e| e.systems().contains(&system));
            of.map(|e| e.id).collect()
        } else if let Some(r) = &self.level {
            let level = refs::level(p, r)?;
            p.elements.values().filter(is_pipe).filter(|e| e.level == level).map(|e| e.id).collect()
        } else {
            let ids: BTreeSet<ElementId> = refs::elements(p, &self.pipes)?.into_iter().collect();
            if let Some(id) = ids.iter().find(|id| !p.element(**id).as_ref().is_some_and(is_pipe)) {
                return Err(EngineError::invalid(format!("element {} is not a pipe", id.0)));
            }
            ids
        };
        let chosen = self.type_ref.as_ref().map(|r| refs::type_of(p, Category::Component, Some(r))).transpose()?;
        if let Some(ty) = chosen
            && !p.is_pipe_support(ty)
        {
            let name = p.type_name(ty);
            return Err(EngineError::invalid(format!(
                "type '{name}' is no pipe support (its mep data is not PipeSupport)"
            )));
        }
        let horizontal = in_range(self.horizontal, "horizontal", MIN_SPACING..=MAX_SPACING)?;
        let vertical = in_range(self.vertical, "vertical", MIN_SPACING..=MAX_SPACING)?;
        let end = in_range(self.end_distance, "end_distance", 0.0..=MAX_SPACING)?.unwrap_or(0.15);
        let temperature = in_range(self.temperature, "temperature", 0.0..=MAX_TEMPERATURE)?;
        let max_hanger = in_range(self.max_hanger, "max_hanger", 0.0..=MAX_SPACING)?.unwrap_or(2.0);

        let first = p.types_of(Category::Component).map(|t| t.id).find(|t| p.is_pipe_support(*t));
        let slabs = slabs(p);
        let others: Vec<(&Element, glam::DVec3, glam::DVec3)> = p
            .elements
            .values()
            .filter_map(|e| {
                let ElementKind::Pipe(s) = &e.kind else { return None };
                let (a, b) = s.points(p.level_elevation(e.level));
                Some((e, a, b))
            })
            .collect();
        let (mut plans, mut rows, mut skipped, mut total) = (Vec::new(), Vec::new(), Vec::new(), 0);
        for id in &ids {
            let Some((e, ElementKind::Pipe(run))) = p.element(*id).map(|e| (e, &e.kind)) else { continue };
            if run.buried.is_some() {
                skipped.push(json!({ "pipe": id.0, "reason": "buried" }));
                plans.push(Plan { pipe: *id, level: e.level, type_id: None, riser: false, at: Vec::new() });
                continue;
            }
            let kind = run.system().and_then(|x| p.system(x)).map(|x| x.kind);
            let degrees = temperature.unwrap_or(if kind == Some(SystemKind::HotWater) { HOT } else { COLD });
            let by_size = p.support_spacing(e.type_id, kind.is_some_and(|k| k.is_drainage()), degrees);
            // Steeper than halfway up it stands like a riser.
            let steep = run.rise().abs() > run.plan_length();
            let own = if steep { vertical } else { horizontal };
            let spacing = own.unwrap_or(if steep { by_size.vertical } else { by_size.horizontal });
            let z = p.level_elevation(e.level);
            let j = joints(e, run, &others, z);
            // At a plain joint the pipe of the lower id has the support, if it gets any here.
            let buried = |o| matches!(p.element(o).map(|e| &e.kind), Some(ElementKind::Pipe(x)) if x.buried.is_some());
            let held = j.on.map(|o| o.is_none_or(|o| o > *id || !ids.contains(&o) || buried(o)));
            let mut stops: Vec<Stop> = j.branches.into_iter().map(Stop::Branch).collect();
            stops.extend(p.valves_of(*id).map(|(_, v)| Stop::Valve(v.fraction(run) * run.length())));
            let radius = p.element_type(e.type_id).and_then(|t| t.diameter()).unwrap_or(0.0) / 2.0;
            let (a, b) = run.points(z);
            let mut at = Vec::new();
            for along in positions(run.length(), held, &stops, spacing, end) {
                let c = a.lerp(b, (along / run.length().max(1e-9)).clamp(0.0, 1.0));
                let over: Vec<&Slab> = slabs.iter().filter(|x| x.covers(c.truncate())).collect();
                if over.iter().any(|x| c.z > x.low && c.z < x.high) {
                    continue;
                }
                let rise = |x: &&Slab| x.low - c.z;
                let up = over.iter().map(rise).filter(|h| *h >= radius && *h <= max_hanger).reduce(f64::min);
                at.push((along, up.filter(|_| !steep).unwrap_or(0.0)));
            }
            total += at.len();
            if total > MAX_TOTAL {
                return Err(EngineError::invalid(format!(
                    "more than {MAX_TOTAL} supports: take fewer pipes at a time"
                )));
            }
            rows.push(json!({
                "pipe": id.0,
                "count": at.len(),
                "spacing": spacing,
                "source": if own.is_some() { "given" } else if by_size.from_series { "series" } else { "indicative" },
            }));
            let had = supports_on(p, *id).next().map(|x| x.type_id);
            let type_id = chosen.or(had).or(first);
            plans.push(Plan { pipe: *id, level: e.level, type_id, riser: steep, at });
        }
        let (made, removed) = edit(s, t!("tx-pipe-supports"), |e| {
            let mut new_type = None;
            let (mut made, mut removed) = (Vec::new(), 0);
            for plan in plans {
                removed += remove_from(e, plan.pipe);
                for (along, hanger) in plan.at {
                    let ty = match plan.type_id.or(new_type) {
                        Some(ty) => ty,
                        None => *new_type.insert(add_clamp_type(e)),
                    };
                    let mut c =
                        Component { host: Some(ComponentHost::Pipe { pipe: plan.pipe, along }), ..Default::default() };
                    let Some((position, turn, z)) = e.project().pose_on_pipe(plan.pipe, along, plan.level) else {
                        continue;
                    };
                    (c.position, c.rotation_deg, c.base_offset) = (position, turn.unwrap_or(0.0), z);
                    // The diameter is put in as the pipe's by every edit.
                    if let Some(TypeData::Component { def, .. }) = e.project().element_type(ty).map(|t| &t.data) {
                        let names = def.params.iter().filter(|x| x.instance).map(|x| x.name.clone()).skip(1);
                        c.overrides.extend(names.zip([hanger, f64::from(u8::from(plan.riser))]));
                    }
                    made.push(add_element(e, plan.level, ty, ElementKind::Component(c)));
                }
            }
            Ok((made, removed))
        })?;
        let made: Vec<u64> = made.into_iter().map(|id| id.0).collect();
        Ok(json!({ "supports": made, "removed": removed, "pipes": rows, "skipped": skipped }))
    }
}

/// How many supports of each type hold pipes of each size, for
/// `pipe_takeoff`.
pub(crate) fn takeoff(p: &Project, level: Option<cc_core::LevelId>) -> Vec<Value> {
    let mut counts: std::collections::BTreeMap<(ElementTypeId, String, String), u64> = Default::default();
    for e in p.elements.values() {
        let ElementKind::Component(c) = &e.kind else { continue };
        if !p.is_pipe_support(e.type_id) || level.is_some_and(|l| e.level != l) {
            continue;
        }
        let host = match c.host {
            Some(ComponentHost::Pipe { pipe, .. }) => p.element(pipe).and_then(|x| p.element_type(x.type_id)),
            _ => None,
        };
        let row = host.and_then(|t| p.pipe_row(&t.data));
        let size = match (row, host.and_then(|t| t.diameter())) {
            (Some((_, r)), _) => r.size.clone(),
            (None, Some(d)) => format!("Ø{}", (d * 100_000.0).round() / 100.0),
            (None, None) => String::new(),
        };
        let series = row.map_or_else(String::new, |(s, _)| s.code.clone());
        *counts.entry((e.type_id, series, size)).or_default() += 1;
    }
    let some = |s: String| (!s.is_empty()).then_some(s);
    counts
        .into_iter()
        .map(|((ty, series, size), count)| {
            json!({ "type": ty.0, "name": p.type_name(ty), "series": some(series), "size": some(size), "count": count })
        })
        .collect()
}

/// The support spacing of one size of a series.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SupportSpacing {
    /// The size's label (`25`, `3/4"`…).
    pub size: String,
    /// Greatest distance between supports along horizontal pipes, meters (0.05 to 20).
    pub horizontal: f64,
    /// Greatest distance between supports along risers, meters (0.05 to 20).
    pub vertical: f64,
    /// The highest temperature this holds for, °C (default: any). A size may have a row for each.
    #[serde(default)]
    pub temperature: Option<f64>,
}

/// Set how far apart the supports of the pipes of a project series stand,
/// by size and temperature, as its maker gives them:
/// `pipe_supports_create` follows them. The rows replace those the series
/// had; none go back to the indicative distances. They are kept in exported
/// series files. Supports already made stay until that command is run again.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeSeriesSupportsSet {
    /// The series' id, code or name.
    pub series: Ref,
    /// The whole table.
    #[serde(default)]
    pub rows: Vec<SupportSpacing>,
}

impl Command for PipeSeriesSupportsSet {
    const NAME: &'static str = "pipe_series_supports_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = refs::pipe_series(p, &self.series)?;
        let mut series = p.pipe_series_by_id(id).ok_or_else(|| EngineError::not_found("pipe series"))?.clone();
        series.supports = self
            .rows
            .into_iter()
            .map(|r| SupportRow {
                size: r.size.trim().to_string(),
                horizontal: r.horizontal,
                vertical: r.vertical,
                temperature: r.temperature,
            })
            .collect();
        series.check().map_err(|e| EngineError::invalid(e.to_string()))?;
        let count = series.supports.len();
        edit(s, t!("tx-pipe-series-supports"), |e| {
            e.pipe_series_mut().insert(id, series);
            Ok(())
        })?;
        Ok(json!({ "series": id.0, "rows": count }))
    }
}
