//! Pipes laid at a cover depth under a terrain (issue #691): each is split
//! where the ground breaks, and laid again when the ground, or the pipe's
//! own line, changes.

use super::{edit, ids_json, triangles_of};
use crate::error::{EngineError, Result};
use crate::refs;
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::{Buried, EditCtx, ElementId, ElementKind, MepSegment, Project, SystemId};
use glam::{DVec2, DVec3};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// How far a pipe may stray from the ground's profile, meters.
pub const TOLERANCE: f64 = 0.02;

/// Deepest cover, meters.
pub const MAX_COVER: f64 = 50.0;

type Triangles = Vec<[DVec3; 3]>;

/// The surfaces already built, and what is left to lay.
#[derive(Default)]
struct Laying {
    surfaces: BTreeMap<ElementId, Option<Triangles>>,
    /// The pipes still to be laid in this pass: none goes on from them yet.
    pending: BTreeSet<ElementId>,
}

impl Laying {
    fn surface(&mut self, p: &Project, terrain: ElementId) -> Option<&Triangles> {
        self.surfaces.entry(terrain).or_insert_with(|| triangles_of(p, terrain)).as_ref()
    }

    /// The runs pipe `id` makes at `buried`'s cover: its line broken where
    /// the ground breaks. `None` when part of it is off the terrain.
    fn runs(&mut self, p: &Project, id: ElementId, buried: &Buried) -> Option<Vec<MepSegment>> {
        let e = p.element(id)?;
        let ElementKind::Pipe(s) = &e.kind else { return None };
        let radius = p.element_type(e.type_id).and_then(|t| t.diameter()).unwrap_or(0.0) / 2.0;
        let down = p.level_elevation(e.level) + buried.cover + radius;
        let surface = self.surface(p, buried.terrain)?;
        let ground = cc_geom::buried::ground_profile(surface, s.start, s.end)?;
        let mut line = cc_geom::buried::simplified(&ground, TOLERANCE);
        line.iter_mut().for_each(|q| q.1 -= down);
        // A drain never rises: each point at least `min_slope` below the one before,
        // from where the pipe it continues ends.
        if buried.min_slope > 0.0 {
            let level = p.level_elevation(e.level);
            let from = p.elements.values().filter_map(|x| match &x.kind {
                ElementKind::Pipe(o)
                    if x.id != id
                        && o.buried.is_some_and(|b| b.min_slope > 0.0)
                        && !self.pending.contains(&x.id)
                        && o.end.distance(s.start) < 1e-3
                        && o.system() == s.system() =>
                {
                    Some(o.end_offset + p.level_elevation(x.level) - level)
                }
                _ => None,
            });
            if let (Some(low), Some(first)) = (from.reduce(f64::min), line.first_mut()) {
                first.1 = first.1.min(low);
            }
            for i in 1..line.len() {
                line[i].1 = line[i].1.min(line[i - 1].1 - buried.min_slope * (line[i].0 - line[i - 1].0));
            }
        }
        let dir = s.end - s.start;
        let length = s.plan_length().max(1e-12);
        let at = |d: f64| if d >= length - 1e-9 { s.end } else { s.start + dir * (d / length) };
        Some(
            line.windows(2)
                .map(|w| MepSegment {
                    start: at(w[0].0),
                    end: at(w[1].0),
                    start_offset: w[0].1,
                    end_offset: w[1].1,
                    systems: s.systems.clone(),
                    buried: Some(*buried),
                })
                .collect(),
        )
    }

    /// Lay pipe `id`: it keeps the first run, new pipes take the others,
    /// and its valves go to the run they are on. The pipes it makes, or
    /// `None` when part of it is off the terrain.
    fn lay(&mut self, e: &mut EditCtx, id: ElementId, buried: &Buried) -> Option<Vec<ElementId>> {
        let runs = self.runs(e.project(), id, buried)?;
        let first = runs.first()?.clone();
        let old = e.project().element(id)?.clone();
        let ElementKind::Pipe(was) = &old.kind else { return None };
        self.pending.remove(&id);
        let valves: Vec<(ElementId, f64)> =
            e.project().valves_of(id).map(|(v, valve)| (v.id, valve.fraction(was) * was.plan_length())).collect();
        if *was != first
            && let Some(ElementKind::Pipe(s)) = e.element_mut(id).map(|x| &mut x.kind)
        {
            *s = first;
        }
        // What lies in the ground hangs from nothing.
        super::pipe_supports::remove_from(e, id);
        let mut ids = vec![id];
        for run in &runs[1..] {
            let mut piece = old.clone();
            piece.id = ElementId(e.alloc_id());
            piece.uid = Default::default();
            piece.kind = ElementKind::Pipe(run.clone());
            let piece = e.add_element(piece);
            e.join_trenches(id, piece);
            ids.push(piece);
        }
        if was.plan_length() > 0.0 {
            for (valve, mut along) in valves {
                for (i, run) in runs.iter().enumerate() {
                    if along <= run.plan_length() || i + 1 == runs.len() {
                        let at = along.min(run.plan_length()) / run.plan_length().max(1e-12) * run.length();
                        let changed = |v: &cc_core::Valve| v.host != ids[i] || (v.at - at).abs() > 1e-9;
                        if let Some(ElementKind::Valve(v)) = e.element_mut(valve).map(|x| &mut x.kind)
                            && changed(v)
                        {
                            (v.host, v.at) = (ids[i], at);
                        }
                        break;
                    }
                    along -= run.plan_length();
                }
            }
        }
        Some(ids)
    }
}

/// The buried pipes `picked` takes and the drains that go on from them, each
/// after the pipes it continues (a loop is opened at its lowest id).
fn along_the_flow(p: &Project, picked: impl Fn(ElementId, &Buried) -> bool) -> Vec<(ElementId, MepSegment, Buried)> {
    type Joint = (i64, i64, Option<SystemId>);
    let joint =
        |at: DVec2, s: &MepSegment| -> Joint { ((at.x * 1e3).round() as i64, (at.y * 1e3).round() as i64, s.system()) };
    let mut pipes: BTreeMap<ElementId, (MepSegment, Buried)> = BTreeMap::new();
    let mut starting: BTreeMap<Joint, Vec<ElementId>> = BTreeMap::new();
    for x in p.elements.values() {
        let ElementKind::Pipe(s) = &x.kind else { continue };
        let Some(buried) = s.buried else { continue };
        pipes.insert(x.id, (s.clone(), buried));
        if buried.min_slope > 0.0 {
            starting.entry(joint(s.start, s)).or_default().push(x.id);
        }
    }
    let next = |id: &ElementId| -> &[ElementId] {
        let drain = pipes.get(id).filter(|(_, b)| b.min_slope > 0.0);
        drain.and_then(|(s, _)| starting.get(&joint(s.end, s))).map_or(&[], Vec::as_slice)
    };
    let mut taken: BTreeSet<ElementId> =
        pipes.iter().filter(|(id, (_, b))| picked(**id, b)).map(|(id, _)| *id).collect();
    let mut open: Vec<ElementId> = taken.iter().copied().collect();
    while let Some(id) = open.pop() {
        open.extend(next(&id).iter().copied().filter(|n| taken.insert(*n)));
    }
    // How many of the pipes taken still come before each.
    let mut before: BTreeMap<ElementId, usize> = taken.iter().map(|id| (*id, 0)).collect();
    for n in taken.iter().flat_map(|id| next(id).iter().filter(move |n| *n != id)) {
        *before.entry(*n).or_default() += 1;
    }
    let mut ready: Vec<ElementId> = before.iter().filter(|(_, n)| **n == 0).map(|(id, _)| *id).rev().collect();
    let mut out = Vec::new();
    while let Some(id) = ready.pop().or_else(|| taken.first().copied()) {
        if !taken.remove(&id) {
            continue;
        }
        for n in next(&id).iter().filter(|n| **n != id) {
            if let Some(count) = before.get_mut(n) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    ready.push(*n);
                }
            }
        }
        out.extend(pipes.get(&id).map(|(s, b)| (id, s.clone(), *b)));
    }
    out
}

/// Lay again the buried pipes this edit touched: those under a terrain it
/// changed (its points, outline, level or pads), those whose own line it
/// changed and the drains that go on from any of them. One given other elevations by hand is no longer kept at its
/// cover, nor one whose terrain is gone; one now partly off the terrain
/// stays as it is.
pub(crate) fn follow(e: &mut EditCtx) {
    let any = e.project().elements.values().any(|x| matches!(&x.kind, ElementKind::Pipe(s) if s.buried.is_some()));
    if !any {
        return;
    }
    let p = e.project();
    let mut terrains = BTreeSet::new();
    let mut touched: BTreeMap<ElementId, Option<MepSegment>> = BTreeMap::new();
    for (id, before) in e.element_changes() {
        for state in [before, p.element(id)].into_iter().flatten() {
            match &state.kind {
                ElementKind::Topography(_) => {
                    terrains.insert(id);
                }
                ElementKind::Pad(pad) => {
                    terrains.insert(pad.host);
                }
                _ => {}
            }
        }
        if matches!(p.element(id).map(|x| &x.kind), Some(ElementKind::Pipe(_))) {
            let was = before.and_then(|b| match &b.kind {
                ElementKind::Pipe(s) => Some(s.clone()),
                _ => None,
            });
            touched.insert(id, was);
        }
    }
    let work = along_the_flow(p, |id, buried| terrains.contains(&buried.terrain) || touched.contains_key(&id));
    let mut laying = Laying { pending: work.iter().map(|w| w.0).collect(), ..Default::default() };
    for (id, now, buried) in work {
        laying.pending.remove(&id);
        let gone = !matches!(e.project().element(buried.terrain).map(|x| &x.kind), Some(ElementKind::Topography(_)));
        // The elevations of an unmoved pipe changed, and not to where the ground puts them.
        let by_hand = !terrains.contains(&buried.terrain)
            && touched.get(&id).and_then(|w| w.as_ref()).is_some_and(|was| {
                was.buried == now.buried
                    && was.start == now.start
                    && was.end == now.end
                    && (was.start_offset != now.start_offset || was.end_offset != now.end_offset)
                    && laying.runs(e.project(), id, &buried).is_some_and(|runs| {
                        runs.len() != 1
                            || (runs[0].start_offset - now.start_offset).abs() > 1e-6
                            || (runs[0].end_offset - now.end_offset).abs() > 1e-6
                    })
            });
        if gone || by_hand {
            if let Some(ElementKind::Pipe(s)) = e.element_mut(id).map(|x| &mut x.kind) {
                s.buried = None;
            }
            continue;
        }
        laying.lay(e, id, &buried);
    }
}

/// Lay pipes at a depth under the ground: the top of each stays `cover`
/// below the terrain along its whole length (within 2 cm), so it is split
/// where the ground breaks, its valves going to the piece they are on. With
/// `min_slope` (percent, along the flow from each pipe's start) it goes
/// deeper where the ground would make it rise, each pipe going on from the
/// end of the one before in `pipes`. The pipes follow the terrain, its pads
/// and their own ends when they change, until their elevations are given by
/// hand; `release` leaves them where they are. Returns the ids of all the
/// pipes made of them.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeBury {
    /// Pipe element ids, along the flow.
    pub pipes: Vec<u64>,
    /// Depth of the pipe's top below the ground, meters.
    #[serde(default)]
    pub cover: Option<f64>,
    /// Terrain element id (default: the one over the first pipe).
    #[serde(default)]
    pub terrain: Option<u64>,
    /// Least fall along the flow, percent (default 0: it may rise).
    #[serde(default)]
    pub min_slope: Option<f64>,
    /// Stop following the ground.
    #[serde(default)]
    pub release: bool,
}

/// The terrain over the whole of `s`.
fn terrain_over(p: &Project, laying: &mut Laying, s: &MepSegment) -> Option<ElementId> {
    let terrains = p.elements.values().filter(|e| matches!(e.kind, ElementKind::Topography(_))).map(|e| e.id);
    terrains
        .into_iter()
        .find(|id| laying.surface(p, *id).is_some_and(|t| cc_geom::buried::ground_profile(t, s.start, s.end).is_some()))
}

impl Command for PipeBury {
    const NAME: &'static str = "pipe_bury";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let ids = refs::elements(p, &self.pipes)?;
        let mut segments = Vec::new();
        for id in &ids {
            let Some(ElementKind::Pipe(seg)) = p.element(*id).map(|e| &e.kind) else {
                return Err(EngineError::invalid(format!("element {} is not a pipe", id.0)));
            };
            if seg.is_vertical() && !self.release {
                return Err(EngineError::invalid(format!("pipe {} is vertical: it has no cover", id.0)));
            }
            segments.push(seg.clone());
        }
        let Some(first) = segments.first() else { return Err(EngineError::invalid("give at least one pipe")) };
        if self.release {
            if self.cover.is_some() || self.terrain.is_some() || self.min_slope.is_some() {
                return Err(EngineError::invalid("`release` goes alone"));
            }
            edit(s, t!("tx-pipe-bury"), |e| {
                for id in &ids {
                    if let Some(ElementKind::Pipe(s)) = e.element_mut(*id).map(|x| &mut x.kind) {
                        s.buried = None;
                    }
                }
                Ok(())
            })?;
            return Ok(ids_json(&ids));
        }
        let cover = self.cover.ok_or_else(|| EngineError::invalid("give the `cover`, in meters"))?;
        let min_slope = self.min_slope.unwrap_or(0.0) / 100.0;
        if !(0.0..=MAX_COVER).contains(&cover) || !(0.0..=1.0).contains(&min_slope) {
            return Err(EngineError::invalid(format!("cover: 0 to {MAX_COVER} m; min_slope: 0 to 100 %")));
        }
        let mut laying = Laying::default();
        let terrain = match self.terrain {
            Some(id) => refs::element(p, id)?,
            None => terrain_over(p, &mut laying, first)
                .ok_or_else(|| EngineError::invalid("no terrain covers the whole of the first pipe"))?,
        };
        if laying.surface(p, terrain).is_none() {
            return Err(EngineError::invalid(format!("element {} is not a terrain with a surface", terrain.0)));
        }
        let buried = Buried { terrain, cover, min_slope };
        let out = edit(s, t!("tx-pipe-bury"), |e| {
            let mut out = Vec::new();
            laying.pending = ids.iter().copied().collect();
            for id in &ids {
                let made = laying
                    .lay(e, *id, &buried)
                    .ok_or_else(|| EngineError::invalid(format!("pipe {} is partly off the terrain", id.0)))?;
                out.extend(made);
            }
            Ok(out)
        })?;
        Ok(ids_json(&out))
    }
}
