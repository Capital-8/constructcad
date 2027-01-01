//! The composition of walls by phase (see [`cc_core::wall_history`]).

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::wall_history::{Stage, set_stages, stages};
use cc_core::{Category, ElementId, Project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A wall's compositions, for `element_get`: the type and the phase each
/// starts in (`null`: the wall is built with it).
pub(crate) fn compositions_json(p: &Project, e: &cc_core::Element) -> Value {
    let Some(w) = e.as_wall() else { return Value::Null };
    let out: Vec<Value> = stages(e, w)
        .into_iter()
        .map(|(phase, type_id)| {
            json!({
                "phase": phase.map(|ph| json!({"id": ph.0, "name": p.phase_name(ph)})),
                "type": {"id": type_id.0, "name": p.type_name(type_id)},
            })
        })
        .collect();
    Value::Array(out)
}

/// Change what walls are made of from a phase on, as when a renovation
/// plasters or lines them: from `phase` until the next change they are of
/// type `type`. The walls stay the same elements, with their doors, windows
/// and joins. Views, schedules and rooms of earlier phases keep the
/// composition of then, and the core (the structure layers) stays where it
/// stands while layers come and go beside it. Without `phase` it is the
/// composition the walls are built with; without `type` the change made in
/// `phase` is taken back. A wall's type is its last composition:
/// `element_set` changes that one. `element_get` lists them all
/// (`compositions`). Curtain walls have one composition. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WallCompositionSet {
    /// Wall ids.
    pub walls: Vec<u64>,
    /// The phase (id or name) the composition starts in, after the one the
    /// walls are built in. None: the composition they are built with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Ref>,
    /// Wall type (id or name); none takes back the change made in `phase`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_ref: Option<Ref>,
}

impl Command for WallCompositionSet {
    const NAME: &'static str = "wall_composition_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let curtain = |id| p.element_type(id).is_some_and(|t| t.curtain().is_some());
        let phase = self.phase.as_ref().map(|r| refs::phase(p, r)).transpose()?;
        let type_id = self.type_ref.as_ref().map(|r| refs::element_type(p, r)).transpose()?;
        if phase.is_none() && type_id.is_none() {
            return Err(EngineError::invalid("give a phase, a type or both"));
        }
        if let Some(id) = type_id
            && (p.element_type(id).is_none_or(|t| t.category() != Category::Wall) || curtain(id))
        {
            return Err(EngineError::invalid("the type is not a wall type with layers"));
        }
        if self.walls.is_empty() {
            return Err(EngineError::invalid("no walls given"));
        }
        let index = phase.and_then(|ph| p.phase_index(ph));
        let mut changes: Vec<(ElementId, Vec<Stage>)> = Vec::new();
        for id in refs::elements(p, &self.walls)? {
            let Some((e, w)) = p.element(id).and_then(|e| Some((e, e.as_wall()?))) else {
                return Err(EngineError::invalid(format!("element {id} is not a wall")));
            };
            if curtain(e.type_id) {
                return Err(EngineError::invalid(format!("wall {id} is a curtain wall: it has one composition")));
            }
            if index.is_some_and(|i| i <= p.created_index(e) || p.demolished_index(e).is_some_and(|d| i >= d)) {
                return Err(EngineError::rejected(t!("msg-composition-phase")));
            }
            let mut list = stages(e, w);
            let at = list.iter().position(|(from, _)| *from == phase);
            match (at, type_id) {
                (Some(i), Some(t)) => {
                    if let Some(stage) = list.get_mut(i) {
                        stage.1 = t;
                    }
                }
                (Some(i), None) => {
                    list.remove(i);
                }
                (None, Some(t)) => {
                    let number = |ph: &Option<_>| ph.and_then(|ph| p.phase_index(ph));
                    let i = list.iter().take_while(|(from, _)| number(from) < index).count();
                    list.insert(i, (phase, t));
                }
                (None, None) => return Err(EngineError::rejected(format!("wall {id} does not change in that phase"))),
            }
            if let Some(t) = type_id {
                super::create::check_arc(p, t, w)?;
                super::wall_spline::check_wall(p, Some(id), t, w)?;
                super::wall_slant::check_wall(p, Some(id), t, w)?;
            }
            changes.push((id, list));
        }
        edit(s, t!("tx-wall-composition"), |e| {
            for (id, list) in &changes {
                if let Some(el) = e.element_mut(*id) {
                    set_stages(el, list);
                }
            }
            Ok(())
        })?;
        let p = s.project();
        let out: Vec<Value> = (changes.iter())
            .filter_map(|(id, _)| p.element(*id))
            .map(|e| json!({"id": e.id.0, "compositions": compositions_json(p, e)}))
            .collect();
        Ok(json!({ "walls": out }))
    }
}
