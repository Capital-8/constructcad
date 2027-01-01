//! Components made for walls and ceilings, and what placed ones hold on to
//! (see [`cc_core::component_host`]).

use super::{edit, ids_json};
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::{ComponentDef, ComponentHost, ComponentHosting, ElementId, ElementKind, LevelId, Project};
use glam::DVec2;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// How far from a wall's face a component made for walls finds it, meters.
pub const WALL_REACH: f64 = 0.5;

/// Where a component goes on its host.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostedPlace {
    pub position: DVec2,
    pub rotation_deg: f64,
    /// Its base above the level, when the host sets it (a ceiling).
    pub base_offset: Option<f64>,
    pub host: ComponentHost,
}

/// The wall of `level` whose face is nearest `at`, within [`WALL_REACH`].
fn nearest_wall(p: &Project, level: LevelId, at: DVec2) -> Option<ElementId> {
    p.elements
        .values()
        .filter(|e| e.level == level)
        .filter_map(|e| {
            let w = e.as_wall()?;
            let (along, _) = w.project(at);
            if along < 0.0 || along > w.length() {
                return None;
            }
            let Some(ComponentHost::Wall { away, .. }) = p.host_on_wall(e.id, at, 0.0) else { return None };
            // Inside the wall it is on it.
            Some((e.id, away.max(0.0)))
        })
        .filter(|(_, d)| *d <= WALL_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// The lowest ceiling of `level` over `at`.
fn ceiling_over(p: &Project, level: LevelId, at: DVec2) -> Option<ElementId> {
    p.elements
        .values()
        .filter(|e| e.level == level)
        .filter_map(|e| match &e.kind {
            ElementKind::Ceiling(c)
                if cc_geom::polygon::contains(&c.boundary, at)
                    && !c.cuts.iter().any(|o| cc_geom::polygon::contains(o, at)) =>
            {
                Some((e.id, c.height_offset))
            }
            _ => None,
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Where a component `def` picked at `at` goes: with its back against the
/// face of the wall there, turned `rotation` degrees from facing the room;
/// or with its top against the ceiling over it. On `host` when given, else
/// on what the component is made for near `at`.
pub fn hosted_place(
    p: &Project,
    def: &ComponentDef,
    level: LevelId,
    at: DVec2,
    rotation: f64,
    host: Option<ElementId>,
) -> Result<HostedPlace> {
    let on = match host {
        Some(id) => id,
        None if def.host == ComponentHosting::Ceiling => ceiling_over(p, level, at)
            .ok_or_else(|| EngineError::invalid("this component goes on a ceiling: there is none over this point"))?,
        None => nearest_wall(p, level, at).ok_or_else(|| {
            EngineError::invalid(format!("this component goes on a wall: there is none within {WALL_REACH} m"))
        })?,
    };
    let (parts, _) = cc_geom::resolve_pieces(def, &Default::default(), &[]);
    let solid = parts.iter().filter(|q| !q.void && !q.plan_only);
    if let Some(z) = p.ceiling_underside(on) {
        let top = solid.map(|q| q.z1).fold(f64::NEG_INFINITY, f64::max);
        let drop = if top.is_finite() { top } else { 0.0 };
        return Ok(HostedPlace {
            position: at,
            rotation_deg: rotation,
            base_offset: Some(z - p.level_elevation(level) - drop),
            host: ComponentHost::Ceiling { ceiling: on, drop },
        });
    }
    let Some(ComponentHost::Wall { wall, left, along, .. }) = p.host_on_wall(on, at, 0.0) else {
        return Err(EngineError::invalid("a component goes on a wall or a ceiling"));
    };
    let back = solid.flat_map(|q| q.footprint.iter().map(|v| v.y)).fold(f64::NEG_INFINITY, f64::max);
    let away = if back.is_finite() { back } else { 0.0 };
    let host = ComponentHost::Wall { wall, left, along, away, turn: rotation };
    let Some((position, rotation_deg)) = p.pose_on_wall(&host) else {
        return Err(EngineError::invalid("the component has no place on this wall"));
    };
    Ok(HostedPlace { position, rotation_deg, base_offset: None, host })
}

/// Say what a component is made to be placed on: `free` (anywhere), `wall`
/// or `ceiling`. One made for walls is placed against the face of the wall
/// at the point picked, facing the room (its back is its +Y side); one made
/// for ceilings hangs from the ceiling over the point. Components already
/// placed stay as they are.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentHostingSet {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// `free`, `wall` or `ceiling`.
    pub hosting: String,
}

impl Command for ComponentHostingSet {
    const NAME: &'static str = "component_hosting_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let hosting = ComponentHosting::from_name(self.hosting.trim())
            .ok_or_else(|| EngineError::invalid("hosting: free, wall or ceiling"))?;
        super::component::edit_def(s, &self.type_ref, &[], |def| {
            use cc_core::ComponentKind as K;
            let in_wall = matches!(def.kind, K::Door | K::Window | K::Niche | K::WallOpening);
            if !hosting.is_free() && (in_wall || def.kind.is_2d()) {
                return Err(EngineError::invalid("this kind of component is not placed on a wall or ceiling this way"));
            }
            def.host = hosting;
            Ok(())
        })?;
        Ok(json!({ "hosting": hosting.name() }))
    }
}

/// Make placed components hold on to a wall or ceiling, where they stand:
/// they then follow it when it moves, turns, is flipped or changes
/// thickness or height, and are deleted with it. Without `host`, each takes
/// the wall within half a meter, or else the ceiling over it. `detach` lets
/// them go.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentHostSet {
    /// Component element ids.
    pub elements: Vec<u64>,
    /// The wall or ceiling element id.
    #[serde(default)]
    pub host: Option<u64>,
    /// Let go of what they are on.
    #[serde(default)]
    pub detach: bool,
}

impl Command for ComponentHostSet {
    const NAME: &'static str = "component_host_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let ids = refs::elements(p, &self.elements)?;
        let host = self.host.map(|id| refs::element(p, id)).transpose()?;
        if self.detach && host.is_some() {
            return Err(EngineError::invalid("give either `host` or `detach`"));
        }
        let mut hosts = Vec::new();
        for id in &ids {
            let Some((e, ElementKind::Component(c))) = p.element(*id).map(|e| (e, &e.kind)) else {
                return Err(EngineError::invalid(format!("element {} is not a component", id.0)));
            };
            if self.detach {
                hosts.push((*id, None));
                continue;
            }
            let on = host
                .or_else(|| nearest_wall(p, e.level, c.position))
                .or_else(|| ceiling_over(p, e.level, c.position))
                .ok_or_else(|| {
                    EngineError::invalid(format!("no wall or ceiling to hold on to near element {}", id.0))
                })?;
            let held = match p.ceiling_underside(on) {
                Some(z) => {
                    let drop = z - p.level_elevation(e.level) - c.base_offset;
                    Some(ComponentHost::Ceiling { ceiling: on, drop })
                }
                None => p.host_on_wall(on, c.position, c.rotation_deg),
            };
            let held = held.ok_or_else(|| EngineError::invalid("a component goes on a wall or a ceiling"))?;
            hosts.push((*id, Some(held)));
        }
        edit(s, t!("tx-component-host"), |e| {
            for (id, host) in hosts {
                if let Some(ElementKind::Component(c)) = e.element_mut(id).map(|x| &mut x.kind) {
                    c.host = host;
                }
            }
            Ok(())
        })?;
        Ok(ids_json(&ids))
    }
}
