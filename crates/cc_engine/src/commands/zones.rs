//! Zones of rooms (see [`cc_core::zone`]): named groups of rooms with a
//! number, a color and a description, and their area and volume.

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::zone::{MAX_ZONES, PALETTE, Zone};
use cc_core::{ElementId, ElementKind, Project, ZoneId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A zone by id, or by its name or number.
pub(crate) fn zone(p: &Project, r: &Ref) -> Result<ZoneId> {
    match r {
        Ref::Id(id) => {
            let id = ZoneId(*id);
            p.zone(id).map(|_| id).ok_or_else(|| EngineError::not_found(format!("no zone with id {}", id.0)))
        }
        Ref::Name(n) => {
            let n = n.trim();
            let by = |f: fn(&Zone) -> &str| p.zones.iter().find(|z| f(z).trim().eq_ignore_ascii_case(n));
            by(|z| &z.name)
                .or_else(|| by(|z| &z.number).filter(|_| !n.is_empty()))
                .map(|z| z.id)
                .ok_or_else(|| EngineError::not_found(format!("no zone {n:?}")))
        }
    }
}

/// The rooms of `ids`, each a room.
fn rooms(p: &Project, ids: &[u64]) -> Result<Vec<ElementId>> {
    let mut out = Vec::new();
    for r in ids {
        let id = refs::element(p, *r)?;
        if !matches!(p.element(id).map(|e| &e.kind), Some(ElementKind::Room(_))) {
            return Err(EngineError::invalid(format!("element {} is not a room", id.0)));
        }
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// A zone as the commands show it, with its rooms, area and volume.
pub(crate) fn zone_json(s: &mut Session, id: ZoneId) -> Value {
    let (p, g) = s.project_and_geometry();
    let Some(z) = p.zone(id) else { return Value::Null };
    let mut area = 0.0;
    let mut volume = 0.0;
    let rooms: Vec<Value> = p
        .zone_rooms(id)
        .into_iter()
        .filter_map(|r| p.element(r))
        .filter_map(|e| match &e.kind {
            ElementKind::Room(room) => {
                let a = g.rooms.get(&e.id).map_or(0.0, |b| cc_geom::polygon::area(b));
                area += a;
                volume += a * room.height;
                Some(json!({"id": e.id.0, "number": room.number, "name": room.name, "area": a}))
            }
            _ => None,
        })
        .collect();
    json!({
        "id": z.id.0,
        "name": z.name,
        "number": z.number,
        "color": z.color,
        "description": z.description,
        "rooms": rooms,
        "area": area,
        "volume": volume,
    })
}

/// The project's zones, each with its rooms (number, name, area) and its
/// area and volume (the sum of its rooms').
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ZonesList {}

impl Command for ZonesList {
    const NAME: &'static str = "zones_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let ids: Vec<ZoneId> = s.project().zones.iter().map(|z| z.id).collect();
        Ok(ids.into_iter().map(|id| zone_json(s, id)).collect())
    }
}

/// Create a zone of rooms. A room leaves its old zone for this one.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ZoneCreate {
    /// Name (unique).
    pub name: String,
    /// Number.
    #[serde(default)]
    pub number: Option<String>,
    /// Color `[r, g, b]` (default: the next of a palette).
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Room ids to put in it.
    #[serde(default)]
    pub rooms: Vec<u64>,
}

fn check_name(p: &Project, name: &str, except: Option<ZoneId>) -> Result<String> {
    let name = name.trim();
    if p.zones.iter().any(|z| Some(z.id) != except && z.name.trim().eq_ignore_ascii_case(name)) {
        return Err(EngineError::rejected(t!("msg-name-taken", "name" => name)));
    }
    Ok(name.to_string())
}

fn set_rooms(e: &mut cc_core::EditCtx, rooms: &[ElementId], zone: Option<ZoneId>) {
    for r in rooms {
        if let Some(el) = e.element_mut(*r)
            && let ElementKind::Room(room) = &mut el.kind
        {
            room.zone = zone;
        }
    }
}

impl Command for ZoneCreate {
    const NAME: &'static str = "zone_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.zones.len() >= MAX_ZONES {
            return Err(EngineError::invalid(format!("at most {MAX_ZONES} zones")));
        }
        let name = check_name(p, &self.name, None)?;
        let rooms = rooms(p, &self.rooms)?;
        let color = self.color.unwrap_or(PALETTE[p.zones.len() % PALETTE.len()]);
        let mut zone = Zone {
            id: ZoneId(0),
            name,
            number: self.number.unwrap_or_default().trim().to_string(),
            color,
            description: self.description.unwrap_or_default().trim().to_string(),
        };
        if let Some(why) = zone.check() {
            return Err(EngineError::invalid(why));
        }
        let id = edit(s, t!("tx-zone-create"), |e| {
            zone.id = ZoneId(e.alloc_id());
            let id = zone.id;
            e.zones_mut().push(zone);
            set_rooms(e, &rooms, Some(id));
            Ok(id)
        })?;
        Ok(zone_json(s, id))
    }
}

/// Change a zone: its name, number, color or description, and which rooms
/// it holds (`add` moves rooms into it from their zones; `remove` leaves
/// them in none).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ZoneSet {
    /// The zone: id, name or number.
    pub zone: Ref,
    /// New name (unique).
    #[serde(default)]
    pub name: Option<String>,
    /// Number.
    #[serde(default)]
    pub number: Option<String>,
    /// Color `[r, g, b]`.
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Room ids to put in it.
    #[serde(default)]
    pub add: Vec<u64>,
    /// Room ids to take out of it.
    #[serde(default)]
    pub remove: Vec<u64>,
}

impl Command for ZoneSet {
    const NAME: &'static str = "zone_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = zone(p, &self.zone)?;
        let mut z = p.zone(id).cloned().ok_or_else(|| EngineError::not_found("zone"))?;
        if let Some(n) = &self.name {
            z.name = check_name(p, n, Some(id))?;
        }
        if let Some(v) = self.number {
            z.number = v.trim().to_string();
        }
        if let Some(c) = self.color {
            z.color = c;
        }
        if let Some(v) = self.description {
            z.description = v.trim().to_string();
        }
        if let Some(why) = z.check() {
            return Err(EngineError::invalid(why));
        }
        let add = rooms(p, &self.add)?;
        let remove: Vec<ElementId> =
            rooms(p, &self.remove)?.into_iter().filter(|r| p.room_zone(*r).is_some_and(|x| x.id == id)).collect();
        edit(s, t!("tx-zone-set"), |e| {
            if let Some(slot) = e.zones_mut().iter_mut().find(|x| x.id == id) {
                *slot = z;
            }
            set_rooms(e, &add, Some(id));
            set_rooms(e, &remove, None);
            Ok(())
        })?;
        Ok(zone_json(s, id))
    }
}

/// Delete a zone; its rooms stay, in no zone.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ZoneDelete {
    /// The zone: id, name or number.
    pub zone: Ref,
}

impl Command for ZoneDelete {
    const NAME: &'static str = "zone_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = zone(p, &self.zone)?;
        let rooms = p.zone_rooms(id);
        edit(s, t!("tx-zone-delete"), |e| {
            set_rooms(e, &rooms, None);
            e.zones_mut().retain(|z| z.id != id);
            Ok(())
        })?;
        Ok(json!({"deleted": id.0, "rooms": rooms.len()}))
    }
}

/// A `params` patch for a room with its zone given by id, name or number
/// turned into the model's form.
pub(crate) fn normalize_patch(p: &Project, patch: &Value) -> Result<Value> {
    let mut patch = patch.clone();
    if let Some(given) = patch.get("zone").filter(|v| !v.is_null()) {
        let r: Ref = serde_json::from_value(given.clone()).map_err(|e| EngineError::invalid(e.to_string()))?;
        let id = zone(p, &r)?;
        if let Some(o) = patch.as_object_mut() {
            o.insert("zone".into(), json!(id.0));
        }
    }
    Ok(patch)
}
