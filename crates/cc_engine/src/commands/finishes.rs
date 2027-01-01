//! Room finishes catalogue, schemes and room surface assignments (see
//! [`cc_core::finish`]). Catalogue and schemes are project settings; room
//! assignments live on the room element. Every edit is one undo step.

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::finish::{
    AreaBasis, FinishAttribute, FinishBuildUp, FinishDef, FinishScheme, FinishUnit, FinishUsers, MAX_FINISHES,
    MAX_SCHEMES, MAX_TEXT, RoomFinishes, SurfaceKind,
};
use cc_core::member_finish::{MemberSide, takes_finishes};
use cc_core::{BuildUpId, EditCtx, ElementId, ElementKind, FinishId, FinishSchemeId, Uid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Unit argument of `finish_create` and `finish_set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UnitArg {
    SquareMetre,
    Metre,
    Each,
}

impl From<UnitArg> for FinishUnit {
    fn from(u: UnitArg) -> Self {
        match u {
            UnitArg::SquareMetre => FinishUnit::SquareMetre,
            UnitArg::Metre => FinishUnit::Metre,
            UnitArg::Each => FinishUnit::Each,
        }
    }
}

fn unit_of(u: UnitArg) -> FinishUnit {
    u.into()
}

fn parse_surface(text: &str) -> Result<SurfaceKind> {
    SurfaceKind::parse(text)
        .ok_or_else(|| EngineError::invalid(format!("invalid_surface: '{text}' is not a valid surface kind slug")))
}

fn parse_attributes(value: &Value) -> Result<Vec<FinishAttribute>> {
    if value.is_null() {
        return Ok(Vec::new());
    }
    serde_json::from_value(value.clone()).map_err(|e| EngineError::invalid(format!("attribute_value: {e}")))
}

fn parse_build_up(value: &Value) -> Result<Option<FinishBuildUp>> {
    if value.is_null() {
        return Ok(None);
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct BuildUpInput {
        #[serde(default)]
        layers: Vec<cc_core::finish::FinishLayer>,
    }
    let input: BuildUpInput =
        serde_json::from_value(value.clone()).map_err(|e| EngineError::invalid(format!("invalid_layer: {e}")))?;
    Ok(Some(FinishBuildUp { id: BuildUpId(0), uid: Uid::default(), layers: input.layers }))
}

fn parse_surfaces(value: &Value) -> Result<BTreeMap<SurfaceKind, FinishId>> {
    serde_json::from_value(value.clone()).map_err(|e| EngineError::invalid(format!("wrong_surface: {e}")))
}

fn check_finish_name(p: &cc_core::Project, name: &str, except: Option<FinishId>) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(EngineError::invalid("empty_name: the finish name is empty"));
    }
    let lower = name.to_lowercase();
    if p.finish_types.values().any(|f| f.name.trim().to_lowercase() == lower && Some(f.id) != except) {
        return Err(EngineError::invalid(format!("duplicate_name: the finish name '{name}' is already used")));
    }
    Ok(name.to_string())
}

fn check_scheme_name(p: &cc_core::Project, name: &str, except: Option<FinishSchemeId>) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(EngineError::invalid("empty_name: the scheme name is empty"));
    }
    let lower = name.to_lowercase();
    if p.finish_schemes.values().any(|f| f.name.trim().to_lowercase() == lower && Some(f.id) != except) {
        return Err(EngineError::invalid(format!("duplicate_name: the scheme name '{name}' is already used")));
    }
    Ok(name.to_string())
}

fn resolve_material(p: &cc_core::Project, r: &Ref) -> Result<String> {
    refs::material(p, r).map_err(|e| EngineError::not_found(format!("unknown_material: {e}")))
}

/// Resolve the definition's main material and layer materials to canonical
/// project material names, refusing unknown ones.
fn canonicalize_materials(p: &cc_core::Project, def: &mut FinishDef) -> Result<()> {
    if let Some(name) = &mut def.material {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(EngineError::invalid("unknown_material: the finish material name is empty"));
        }
        *name = refs::material(p, &Ref::Name(trimmed))
            .map_err(|e| EngineError::not_found(format!("unknown_material: {e}")))?;
    }
    if let Some(build) = &mut def.build_up {
        for layer in &mut build.layers {
            let trimmed = layer.material.trim().to_string();
            if trimmed.is_empty() {
                layer.material.clear();
            } else {
                layer.material = refs::material(p, &Ref::Name(trimmed))
                    .map_err(|e| EngineError::not_found(format!("unknown_material: {e}")))?;
            }
        }
    }
    Ok(())
}

fn validate_finish(p: &cc_core::Project, def: &FinishDef) -> Result<()> {
    if !def.unit.fits_surface(&def.surface) {
        let message = if def.surface.as_str() == SurfaceKind::BASE {
            "a base finish is measured in length"
        } else {
            "an area finish is measured in area, not length"
        };
        return Err(EngineError::invalid(format!("wrong_unit: {message}")));
    }
    def.validate_against(p).map_err(|m| EngineError::invalid(format!("invalid_finish: {m}")))
}

fn validate_scheme(p: &cc_core::Project, scheme: &FinishScheme) -> Result<()> {
    // Before the surfaces are looked at: an empty mapping or a bad name is not a wrong surface.
    let code = if scheme.surfaces.is_empty() || scheme.name.chars().count() > MAX_TEXT {
        "invalid_scheme"
    } else {
        "wrong_surface"
    };
    scheme.validate(p).map_err(|m| EngineError::invalid(format!("{code}: {m}")))
}

fn register_surface(e: &mut EditCtx, surface: &SurfaceKind) {
    if !surface.is_builtin() {
        e.finish_surfaces_mut().insert(surface.clone());
    }
}

fn finish_json(def: &FinishDef) -> Result<Value> {
    serde_json::to_value(def).map_err(|e| EngineError::invalid(format!("finish serialization: {e}")))
}

fn scheme_json(p: &cc_core::Project, scheme: &FinishScheme) -> Value {
    let surfaces: serde_json::Map<String, Value> = scheme
        .surfaces
        .iter()
        .map(|(surface, id)| {
            let details = p.finish_by_id(*id).map(|f| json!({"id": id.0, "name": f.name}));
            (surface.as_str().to_string(), details.unwrap_or_else(|| json!({"id": id.0})))
        })
        .collect();
    json!({
        "id": scheme.id.0,
        "uid": scheme.uid.to_string(),
        "name": scheme.name,
        "surfaces": surfaces,
        "rooms": p.finish_scheme_rooms(scheme.id).len(),
    })
}

fn finish_summary(p: &cc_core::Project, def: &FinishDef) -> Value {
    let users = p.finish_users(def.id);
    json!({
        "id": def.id.0,
        "uid": def.uid.to_string(),
        "name": def.name,
        "description": def.description,
        "surface": def.surface.as_str(),
        "unit": def.unit.code(),
        "material": def.material,
        "attributes": def.attributes.len(),
        "build_up": def.build_up.is_some(),
        "rooms": users.rooms.len(),
        "schemes": users.schemes.len(),
        "members": users.members.len(),
    })
}

fn used_by_json(p: &cc_core::Project, users: &FinishUsers) -> Value {
    let schemes: Vec<Value> = users
        .schemes
        .iter()
        .filter_map(|id| p.finish_scheme_by_id(*id))
        .map(|scheme| json!({"id": scheme.id.0, "name": scheme.name}))
        .collect();
    json!({
        "rooms": users.rooms.iter().map(|id| id.0).collect::<Vec<_>>(),
        "schemes": schemes,
        "members": users.members.iter().map(|id| id.0).collect::<Vec<_>>(),
    })
}

/// The rooms, schemes and members using a finish, by name, for an error message.
fn users_text(p: &cc_core::Project, users: &FinishUsers) -> String {
    const SHOWN: usize = 10;
    let list = |kind: &str, names: Vec<String>| {
        let more = names.len().saturating_sub(SHOWN);
        let shown = names.into_iter().take(SHOWN).collect::<Vec<_>>().join(", ");
        match (shown.is_empty(), more) {
            (true, _) => None,
            (false, 0) => Some(format!("{kind} {shown}")),
            (false, more) => Some(format!("{kind} {shown} and {more} more")),
        }
    };
    let room = |id: &ElementId| match &p.elements.get(id)?.kind {
        ElementKind::Room(r) => Some(format!("'{} {}' (id {})", r.number, r.name, id.0)),
        _ => None,
    };
    let scheme = |id: &FinishSchemeId| p.finish_scheme_by_id(*id).map(|s| format!("'{}' (id {})", s.name, s.id.0));
    let parts = [
        list("rooms", users.rooms.iter().filter_map(room).collect()),
        list("schemes", users.schemes.iter().filter_map(scheme).collect()),
        list("columns and beams", users.members.iter().map(|id| format!("id {}", id.0)).collect()),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join("; ")
}

/// Where a room of an exported set keeps the uids of the finishes and
/// schemes it refers to (see [`export_uids`]).
const UIDS: &str = "/kind/Room/finishes";
/// Where a column or beam of an exported set keeps the uids of its sides' finishes.
const SIDE_UIDS: &str = "side_finish_uids";

/// Finish and scheme ids count up in each project, so an id alone may be
/// another finish elsewhere: add to every room of an exported set the uids
/// of what its ids refer to, as `uids: {finishes: {id: uid}, schemes: {id:
/// uid}}` in its `finishes`. [`paste_uids`] reads them; a model never holds
/// them.
pub(crate) fn export_uids(p: &cc_core::Project, set: &[cc_core::Element], json: &mut Value) {
    let Some(items) = json.as_array_mut() else { return };
    for (element, item) in set.iter().zip(items) {
        if !element.side_finishes.is_empty()
            && let Some(out) = item.as_object_mut()
        {
            let uids: BTreeMap<String, Uid> = (element.side_finishes.values())
                .filter_map(|id| Some((id.0.to_string(), p.finish_by_id(*id)?.uid)))
                .collect();
            out.insert(SIDE_UIDS.into(), json!(uids));
        }
        let ElementKind::Room(room) = &element.kind else { continue };
        let Some(Value::Object(out)) = item.pointer_mut(UIDS) else { continue };
        let finishes: BTreeMap<String, Uid> = room
            .finishes
            .surfaces
            .values()
            .filter_map(|id| Some((id.0.to_string(), p.finish_by_id(*id)?.uid)))
            .collect();
        let schemes: BTreeMap<String, Uid> = (room.finishes.scheme.iter())
            .filter_map(|id| Some((id.0.to_string(), p.finish_scheme_by_id(*id)?.uid)))
            .collect();
        out.insert("uids".into(), json!({ "finishes": finishes, "schemes": schemes }));
    }
}

/// Point the rooms of a set from `elements_export` at the finishes and
/// schemes of this project with the uids they had where they were copied,
/// and drop those this project does not have. Ids without a uid (a set
/// written by hand) are kept, and checked when pasted.
pub(crate) fn paste_uids(p: &cc_core::Project, json: &Value, set: &mut [cc_core::Element]) -> Result<()> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Uids {
        finishes: BTreeMap<String, Uid>,
        schemes: BTreeMap<String, Uid>,
    }
    let Some(items) = json.as_array() else { return Ok(()) };
    for (element, item) in set.iter_mut().zip(items) {
        if !element.side_finishes.is_empty() {
            let uids: BTreeMap<String, Uid> = match item.get(SIDE_UIDS) {
                Some(v) => {
                    BTreeMap::deserialize(v).map_err(|e| EngineError::invalid(format!("invalid elements: {e}")))?
                }
                None => BTreeMap::new(),
            };
            element.side_finishes.retain(|_, id| {
                let Some(uid) = uids.get(&id.0.to_string()) else { return p.finish_by_id(*id).is_some() };
                let found = p.finish_by_id(*id).filter(|d| d.uid == *uid);
                let found = found.or_else(|| p.finish_types.values().find(|d| d.uid == *uid));
                if let Some(def) = found {
                    *id = def.id;
                }
                found.is_some()
            });
        }
        let ElementKind::Room(room) = &mut element.kind else { continue };
        let Some(uids) = item.pointer(UIDS).and_then(|f| f.get("uids")) else { continue };
        let uids = Uids::deserialize(uids).map_err(|e| EngineError::invalid(format!("invalid elements: {e}")))?;
        let finishes = &mut room.finishes;
        finishes.surfaces.retain(|_, id| {
            let Some(uid) = uids.finishes.get(&id.0.to_string()) else { return true };
            // The same id first: it is the usual case, a paste in the same project.
            let found = p.finish_by_id(*id).filter(|d| d.uid == *uid);
            match found.or_else(|| p.finish_types.values().find(|d| d.uid == *uid)) {
                Some(def) => {
                    *id = def.id;
                    true
                }
                None => false,
            }
        });
        if let Some(id) = finishes.scheme
            && let Some(uid) = uids.schemes.get(&id.0.to_string())
        {
            let found = p.finish_scheme_by_id(id).filter(|s| s.uid == *uid);
            finishes.scheme = found.or_else(|| p.finish_schemes.values().find(|s| s.uid == *uid)).map(|s| s.id);
        }
    }
    Ok(())
}

fn room_finishes_json(p: &cc_core::Project, room: &cc_core::Room) -> Value {
    let scheme = room
        .finishes
        .scheme
        .and_then(|id| p.finish_scheme_by_id(id))
        .map(|scheme| json!({"id": scheme.id.0, "name": scheme.name}));
    let mut surfaces = serde_json::Map::new();
    for surface in room.finishes.surfaces_used(p) {
        if let Some((id, source)) = room.finishes.resolved(p, &surface)
            && let Some(def) = p.finish_by_id(id)
        {
            surfaces.insert(
                surface.as_str().to_string(),
                json!({
                    "finish": {"id": id.0, "name": def.name},
                    "source": source.code(),
                }),
            );
        }
    }
    json!({"scheme": scheme, "surfaces": Value::Object(surfaces)})
}

fn validate_rooms(p: &cc_core::Project, rooms: &[u64]) -> Result<Vec<ElementId>> {
    if rooms.is_empty() {
        return Err(EngineError::invalid("invalid_patch: no rooms given"));
    }
    let mut ids = Vec::with_capacity(rooms.len());
    let mut seen = BTreeSet::new();
    for raw in rooms {
        let id = ElementId(*raw);
        if !seen.insert(id) {
            continue;
        }
        let Some(e) = p.elements.get(&id) else {
            return Err(EngineError::not_found(format!("room {} not found", raw)));
        };
        if !matches!(e.kind, ElementKind::Room(_)) {
            return Err(EngineError::invalid(format!("element {} is not a room", raw)));
        }
        ids.push(id);
    }
    Ok(ids)
}

/// The project's finish definitions: id, name, description, surface, unit,
/// counts of attributes/build-ups/rooms/schemes.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct FinishList {}

impl Command for FinishList {
    const NAME: &'static str = "finish_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let mut defs: Vec<&FinishDef> = p.finish_types.values().collect();
        defs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        Ok(json!({ "finishes": defs.iter().map(|d| finish_summary(p, d)).collect::<Vec<_>>() }))
    }
}

/// One finish definition in full (name, description, surface, unit, optional
/// project material name, attributes, build_up with its layers and their
/// project material names), plus the `used_by` rooms and schemes that refer
/// to it.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishGet {
    /// Finish id.
    pub finish: u64,
}

impl Command for FinishGet {
    const NAME: &'static str = "finish_get";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = FinishId(self.finish);
        let def = p.finish_by_id(id).ok_or_else(|| EngineError::not_found("finish"))?;
        let mut out = finish_json(def)?;
        if let Some(obj) = out.as_object_mut() {
            obj.insert("used_by".into(), used_by_json(p, &p.finish_users(id)));
        }
        Ok(out)
    }
}

/// Create a finish definition. Required: valid `surface` slug and `unit`.
/// Optional: `name` (unique; default: the localized "New finish" name with a
/// suffix when taken), `material` (a project material name or index for the
/// finish product), `description`, typed `attributes` (`[{name, value: {type,
/// value, unit?}, definition?, source?, allowed?, min?, max?}]`), and
/// `build_up` (`{layers: [{name, role?, thickness?, material?, note?}]}`,
/// substrate first, where each layer's `material` names a project material).
/// Returns the new `id`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishCreate {
    /// Unique finish name (default: the localized "New finish" name, made unique).
    #[serde(default)]
    pub name: Option<String>,
    /// Surface kind slug: `floor`, `wall`, `ceiling`, `base` or a custom slug.
    pub surface: String,
    /// Unit the finish is measured in: `metre` for `base`, `square_metre` or
    /// `each` for `floor`, `wall` and `ceiling`, any for a custom surface.
    pub unit: UnitArg,
    /// Optional project material name or index for the finish product.
    #[serde(default)]
    pub material: Option<Ref>,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Optional typed attributes.
    #[serde(default)]
    pub attributes: Option<Value>,
    /// Optional build-up layers.
    #[serde(default)]
    pub build_up: Option<Value>,
}

impl Command for FinishCreate {
    const NAME: &'static str = "finish_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.finish_types.len() >= MAX_FINISHES {
            return Err(EngineError::rejected(format!(
                "limit_exceeded: a project has at most {MAX_FINISHES} finishes"
            )));
        }
        let name = match &self.name {
            Some(name) => check_finish_name(p, name, None)?,
            None => p.free_finish_name(&t!("finish-new-name")),
        };
        let surface = parse_surface(&self.surface)?;
        let material = match &self.material {
            Some(r) => Some(resolve_material(p, r)?),
            None => None,
        };
        let mut def = FinishDef {
            id: FinishId(0),
            uid: Uid::generate(),
            name,
            description: self.description.unwrap_or_default(),
            surface: surface.clone(),
            unit: unit_of(self.unit),
            material,
            attributes: match &self.attributes {
                Some(v) => parse_attributes(v)?,
                None => Vec::new(),
            },
            build_up: match &self.build_up {
                Some(v) => parse_build_up(v)?,
                None => None,
            },
        };
        canonicalize_materials(p, &mut def)?;
        validate_finish(p, &def)?;
        let id = edit(s, t!("tx-finish-create"), |e| {
            let id = FinishId(e.alloc_id());
            let mut def = def.clone();
            def.id = id;
            if let Some(b) = &mut def.build_up {
                b.id = BuildUpId(e.alloc_id());
                b.uid = Uid::generate();
            }
            register_surface(e, &surface);
            e.finish_types_mut().insert(id, def);
            Ok(id)
        })?;
        Ok(json!({ "id": id.0 }))
    }
}

/// Copy a finish definition under a new unique name (default: the source name
/// with ` 2`, ` 3`… when taken). The copy has its own id, uid and build-up
/// identity; attributes, layers, material and unit are copied as they are.
/// Returns the new `id`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishDuplicate {
    /// Finish id to copy.
    pub finish: u64,
    /// New unique name (default: the source name with a unique suffix).
    #[serde(default)]
    pub name: Option<String>,
}

impl Command for FinishDuplicate {
    const NAME: &'static str = "finish_duplicate";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = FinishId(self.finish);
        let src = p.finish_by_id(id).ok_or_else(|| EngineError::not_found("finish"))?.clone();
        if p.finish_types.len() >= MAX_FINISHES {
            return Err(EngineError::rejected(format!(
                "limit_exceeded: a project has at most {MAX_FINISHES} finishes"
            )));
        }
        let name = match &self.name {
            Some(name) => check_finish_name(p, name, None)?,
            None => p.free_finish_name(&src.name),
        };
        let mut def = src;
        def.name = name;
        validate_finish(p, &def)?;
        let id = edit(s, t!("tx-finish-create"), |e| {
            let id = FinishId(e.alloc_id());
            let mut def = def.clone();
            def.id = id;
            def.uid = Uid::generate();
            if let Some(b) = &mut def.build_up {
                b.id = BuildUpId(e.alloc_id());
                b.uid = Uid::generate();
            }
            e.finish_types_mut().insert(id, def);
            Ok(id)
        })?;
        Ok(json!({ "id": id.0 }))
    }
}

/// Change one finish definition; omitted fields stay as they are, an empty
/// string clears `description`, an empty list clears a list, and `null`
/// clears `material` or `build_up`. Changing `surface` is refused while
/// rooms or schemes use the finish. Returns the finish id.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishSet {
    /// Finish id.
    pub finish: u64,
    /// New unique name.
    #[serde(default)]
    pub name: Option<String>,
    /// New description (`""` clears).
    #[serde(default)]
    pub description: Option<String>,
    /// New surface kind slug (refused while in use).
    #[serde(default)]
    pub surface: Option<String>,
    /// New unit.
    #[serde(default)]
    pub unit: Option<UnitArg>,
    /// New project material name or index for the finish product (`null` clears).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub material: Option<Option<Ref>>,
    /// New attributes list (`[]` clears).
    #[serde(default)]
    pub attributes: Option<Value>,
    /// New build-up (`null` clears).
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub build_up: Option<Option<Value>>,
}

impl Command for FinishSet {
    const NAME: &'static str = "finish_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = FinishId(self.finish);
        let p = s.project();
        let old = p.finish_by_id(id).ok_or_else(|| EngineError::not_found("finish"))?;
        let mut def = old.clone();
        if let Some(name) = &self.name {
            def.name = check_finish_name(p, name, Some(id))?;
        }
        if let Some(description) = &self.description {
            def.description = description.clone();
        }
        if let Some(surface) = &self.surface {
            let next = parse_surface(surface)?;
            if next != def.surface && !p.finish_users(id).is_empty() {
                return Err(EngineError::rejected(
                    "in_use: a finish used by rooms or schemes cannot change its surface kind",
                ));
            }
            def.surface = next;
        }
        if let Some(unit) = self.unit {
            def.unit = unit_of(unit);
        } else if self.surface.is_some() && !def.unit.fits_surface(&def.surface) {
            def.unit = FinishUnit::for_surface(&def.surface);
        }
        if let Some(slot) = &self.material {
            def.material = match slot {
                Some(r) => Some(resolve_material(p, r)?),
                None => None,
            };
        }
        if let Some(v) = &self.attributes {
            def.attributes = parse_attributes(v)?;
        }
        let build_up_given = self.build_up.as_ref().is_some_and(Option::is_some);
        if let Some(v) = &self.build_up {
            let existing = old.build_up.as_ref().map(|b| (b.id, b.uid));
            def.build_up = match v {
                Some(v) => {
                    let mut parsed = parse_build_up(v)?;
                    if let Some(b) = &mut parsed
                        && let Some((bid, buid)) = existing
                    {
                        b.id = bid;
                        b.uid = buid;
                    }
                    parsed
                }
                None => None,
            };
        }
        canonicalize_materials(p, &mut def)?;
        validate_finish(p, &def)?;
        let surface = def.surface.clone();
        let pending_build = build_up_given && def.build_up.as_ref().is_some_and(|b| b.id.0 == 0);
        edit(s, t!("tx-finish-set"), |e| {
            let mut def = def.clone();
            if pending_build && let Some(b) = &mut def.build_up {
                b.id = BuildUpId(e.alloc_id());
                b.uid = Uid::generate();
            }
            register_surface(e, &surface);
            e.finish_types_mut().insert(id, def);
            Ok(())
        })?;
        Ok(json!({ "finish": id.0 }))
    }
}

/// Delete a finish definition. Refused (`in_use`, naming them) while rooms,
/// schemes, columns or beams use it unless `replace_with` names a finish of the same surface kind:
/// every room override/assignment, scheme entry and member side then moves to the
/// replacement in the same undo step. Returns the deleted id and, when
/// replaced, the replacement id.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishDelete {
    /// Finish id.
    pub finish: u64,
    /// Finish id to replace it with in rooms and schemes.
    #[serde(default)]
    pub replace_with: Option<u64>,
}

impl Command for FinishDelete {
    const NAME: &'static str = "finish_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = FinishId(self.finish);
        let p = s.project();
        let def = p.finish_by_id(id).ok_or_else(|| EngineError::not_found("finish"))?;
        let users = p.finish_users(id);
        let replacement = self.replace_with.map(FinishId);
        if !users.is_empty() {
            let Some(rep) = replacement else {
                return Err(EngineError::rejected(format!(
                    "in_use: finish {} is used by {}; give replace_with to reassign it",
                    def.name,
                    users_text(p, &users)
                )));
            };
            if rep == id {
                return Err(EngineError::invalid("invalid_patch: replace_with is the finish itself"));
            }
            let Some(rd) = p.finish_by_id(rep) else {
                return Err(EngineError::not_found("replacement finish"));
            };
            if rd.surface != def.surface {
                return Err(EngineError::invalid(format!(
                    "wrong_surface: replacement {} is for surface '{}', not '{}'",
                    rd.name, rd.surface, def.surface
                )));
            }
            if let Some(problem) = rd.member_problem().filter(|_| !users.members.is_empty()) {
                return Err(EngineError::invalid(format!("columns and beams use {}: {problem}", def.name)));
            }
        }
        let replacement = if users.is_empty() { None } else { replacement };
        edit(s, t!("tx-finish-delete"), |e| {
            if let Some(rep) = replacement {
                for scheme in e.finish_schemes_mut().values_mut() {
                    for finish in scheme.surfaces.values_mut() {
                        if *finish == id {
                            *finish = rep;
                        }
                    }
                }
                let FinishUsers { rooms, members, .. } = e.project().finish_users(id);
                for member in members {
                    for finish in e.element_mut(member).into_iter().flat_map(|el| el.side_finishes.values_mut()) {
                        if *finish == id {
                            *finish = rep;
                        }
                    }
                }
                for rid in rooms {
                    if let Some(ElementKind::Room(room)) = e.element_mut(rid).map(|el| &mut el.kind) {
                        for finish in room.finishes.surfaces.values_mut() {
                            if *finish == id {
                                *finish = rep;
                            }
                        }
                    }
                }
            }
            e.finish_types_mut().remove(&id);
            Ok(())
        })?;
        Ok(match replacement {
            Some(r) => json!({"deleted": id.0, "replaced_with": r.0}),
            None => json!({"deleted": id.0}),
        })
    }
}

/// The project's finish schemes, sorted by name: id, name, each surface's
/// finish (id, name) and the number of rooms following it.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct FinishSchemeList {}

impl Command for FinishSchemeList {
    const NAME: &'static str = "finish_scheme_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let mut schemes: Vec<&FinishScheme> = p.finish_schemes.values().collect();
        schemes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        Ok(json!({ "schemes": schemes.iter().map(|scheme| scheme_json(p, scheme)).collect::<Vec<_>>() }))
    }
}

/// Create a finish scheme from `surfaces`, an object mapping surface kind
/// slugs to finish ids (e.g. `{"floor": 3, "wall": 4}`); every finish must
/// exist and match the surface kind. `name` is optional (default: the
/// localized "New scheme" name, made unique). Returns the new scheme `id`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishSchemeCreate {
    /// Unique scheme name (default: the localized "New scheme" name, made unique).
    #[serde(default)]
    pub name: Option<String>,
    /// Surface kind slug to finish id.
    pub surfaces: Value,
}

impl Command for FinishSchemeCreate {
    const NAME: &'static str = "finish_scheme_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.finish_schemes.len() >= MAX_SCHEMES {
            return Err(EngineError::rejected(format!("limit_exceeded: a project has at most {MAX_SCHEMES} schemes")));
        }
        let name = match &self.name {
            Some(name) => check_scheme_name(p, name, None)?,
            None => p.free_finish_scheme_name(&t!("finish-scheme-new-name")),
        };
        let surfaces = parse_surfaces(&self.surfaces)?;
        let scheme = FinishScheme { id: FinishSchemeId(0), uid: Uid::generate(), name, surfaces };
        validate_scheme(p, &scheme)?;
        let surfaces: Vec<SurfaceKind> = scheme.surfaces.keys().cloned().collect();
        let id = edit(s, t!("tx-finish-scheme-create"), |e| {
            let id = FinishSchemeId(e.alloc_id());
            let mut scheme = scheme.clone();
            scheme.id = id;
            for surface in &surfaces {
                register_surface(e, surface);
            }
            e.finish_schemes_mut().insert(id, scheme);
            Ok(id)
        })?;
        Ok(json!({ "id": id.0 }))
    }
}

/// Copy a finish scheme under a new unique name (default: the source name with
/// ` 2`, ` 3`… when taken), with its own id and uid. Returns the new scheme
/// `id`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishSchemeDuplicate {
    /// Scheme id to copy.
    pub scheme: u64,
    /// New unique name (default: the source name with a unique suffix).
    #[serde(default)]
    pub name: Option<String>,
}

impl Command for FinishSchemeDuplicate {
    const NAME: &'static str = "finish_scheme_duplicate";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = FinishSchemeId(self.scheme);
        let src = p.finish_scheme_by_id(id).ok_or_else(|| EngineError::not_found("finish scheme"))?.clone();
        if p.finish_schemes.len() >= MAX_SCHEMES {
            return Err(EngineError::rejected(format!("limit_exceeded: a project has at most {MAX_SCHEMES} schemes")));
        }
        let name = match &self.name {
            Some(name) => check_scheme_name(p, name, None)?,
            None => p.free_finish_scheme_name(&src.name),
        };
        let mut scheme = src;
        scheme.name = name;
        validate_scheme(p, &scheme)?;
        let surfaces: Vec<SurfaceKind> = scheme.surfaces.keys().cloned().collect();
        let id = edit(s, t!("tx-finish-scheme-create"), |e| {
            let id = FinishSchemeId(e.alloc_id());
            let mut scheme = scheme.clone();
            scheme.id = id;
            scheme.uid = Uid::generate();
            for surface in &surfaces {
                register_surface(e, surface);
            }
            e.finish_schemes_mut().insert(id, scheme);
            Ok(id)
        })?;
        Ok(json!({ "id": id.0 }))
    }
}

/// Change one finish scheme: omitted fields stay, `surfaces` replaces the
/// whole mapping and must be valid (at least one surface, and every finish
/// exists and matches its surface). Returns the scheme id.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishSchemeSet {
    /// Scheme id.
    pub scheme: u64,
    /// New unique scheme name.
    #[serde(default)]
    pub name: Option<String>,
    /// New surface kind slug to finish id mapping.
    #[serde(default)]
    pub surfaces: Option<Value>,
}

impl Command for FinishSchemeSet {
    const NAME: &'static str = "finish_scheme_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = FinishSchemeId(self.scheme);
        let p = s.project();
        let old = p.finish_scheme_by_id(id).ok_or_else(|| EngineError::not_found("finish scheme"))?;
        let mut scheme = old.clone();
        if let Some(name) = &self.name {
            scheme.name = check_scheme_name(p, name, Some(id))?;
        }
        if let Some(v) = &self.surfaces {
            scheme.surfaces = parse_surfaces(v)?;
        }
        validate_scheme(p, &scheme)?;
        let surfaces: Vec<SurfaceKind> = scheme.surfaces.keys().cloned().collect();
        edit(s, t!("tx-finish-scheme-set"), |e| {
            for surface in &surfaces {
                register_surface(e, surface);
            }
            e.finish_schemes_mut().insert(id, scheme.clone());
            Ok(())
        })?;
        Ok(json!({ "scheme": id.0 }))
    }
}

/// Delete a finish scheme. Rooms that follow it keep their finishes as
/// individual assignments (existing overrides win): the scheme's surfaces
/// are materialised into each room before the scheme goes. Returns the
/// deleted id and the rooms changed.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishSchemeDelete {
    /// Scheme id.
    pub scheme: u64,
}

impl Command for FinishSchemeDelete {
    const NAME: &'static str = "finish_scheme_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = FinishSchemeId(self.scheme);
        let p = s.project();
        let scheme = p.finish_scheme_by_id(id).ok_or_else(|| EngineError::not_found("finish scheme"))?.clone();
        let rooms = p.finish_scheme_rooms(id);
        edit(s, t!("tx-finish-scheme-delete"), |e| {
            for rid in &rooms {
                if let Some(ElementKind::Room(room)) = e.element_mut(*rid).map(|el| &mut el.kind)
                    && room.finishes.scheme == Some(id)
                {
                    {
                        let existing = std::mem::take(&mut room.finishes.surfaces);
                        let mut surfaces = BTreeMap::new();
                        for (surface, finish) in &scheme.surfaces {
                            if let Some(own) = existing.get(surface) {
                                surfaces.insert(surface.clone(), *own);
                            } else {
                                surfaces.insert(surface.clone(), *finish);
                            }
                        }
                        for (surface, finish) in existing {
                            surfaces.entry(surface).or_insert(finish);
                        }
                        room.finishes.surfaces = surfaces;
                        room.finishes.scheme = None;
                    }
                }
            }
            e.finish_schemes_mut().remove(&id);
            Ok(())
        })?;
        Ok(json!({
            "deleted": id.0,
            "detached": rooms.iter().map(|r| r.0).collect::<Vec<_>>(),
        }))
    }
}

/// Assign finishes to rooms in one undo step. Give either `finish` with
/// `surface` (sets that surface; when the room follows a scheme this
/// creates an override for that surface only) or `scheme` (the room
/// follows the scheme; fills its surfaces and clears all overrides).
/// Every id must be an existing room element.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoomFinishSet {
    /// Room element ids.
    pub rooms: Vec<u64>,
    /// Surface kind slug (required with `finish`, omitted with `scheme`).
    #[serde(default)]
    pub surface: Option<String>,
    /// Finish id to assign.
    #[serde(default)]
    pub finish: Option<u64>,
    /// Scheme id to apply.
    #[serde(default)]
    pub scheme: Option<u64>,
}

impl Command for RoomFinishSet {
    const NAME: &'static str = "room_finish_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let room_ids = validate_rooms(s.project(), &self.rooms)?;
        match (self.finish, self.scheme) {
            (Some(fid), None) => {
                let surface_text = self
                    .surface
                    .as_deref()
                    .ok_or_else(|| EngineError::invalid("invalid_patch: surface is required with finish"))?;
                let surface = parse_surface(surface_text)?;
                let finish = FinishId(fid);
                let p = s.project();
                let def = p.finish_by_id(finish).ok_or_else(|| EngineError::not_found("finish"))?;
                if def.surface != surface {
                    return Err(EngineError::invalid(format!(
                        "wrong_surface: finish {} is for surface '{}', not '{}'",
                        def.name, def.surface, surface
                    )));
                }
                edit(s, t!("tx-room-finish-set"), |e| {
                    register_surface(e, &surface);
                    for rid in &room_ids {
                        if let Some(ElementKind::Room(room)) = e.element_mut(*rid).map(|el| &mut el.kind) {
                            room.finishes.surfaces.insert(surface.clone(), finish);
                        }
                    }
                    Ok(())
                })?;
            }
            (None, Some(sid)) => {
                if self.surface.is_some() {
                    return Err(EngineError::invalid("invalid_patch: surface is not used with scheme"));
                }
                let scheme = FinishSchemeId(sid);
                let p = s.project();
                if p.finish_scheme_by_id(scheme).is_none() {
                    return Err(EngineError::not_found("finish scheme"));
                }
                let surfaces: Vec<SurfaceKind> = p
                    .finish_scheme_by_id(scheme)
                    .map(|scheme| scheme.surfaces.keys().cloned().collect())
                    .unwrap_or_default();
                edit(s, t!("tx-room-finish-set"), |e| {
                    for surface in &surfaces {
                        register_surface(e, surface);
                    }
                    for rid in &room_ids {
                        if let Some(ElementKind::Room(room)) = e.element_mut(*rid).map(|el| &mut el.kind) {
                            room.finishes.scheme = Some(scheme);
                            room.finishes.surfaces.clear();
                        }
                    }
                    Ok(())
                })?;
            }
            _ => return Err(EngineError::invalid("invalid_patch: give exactly one of finish or scheme")),
        }
        Ok(json!({ "rooms": room_ids.iter().map(|id| id.0).collect::<Vec<_>>() }))
    }
}

/// Clear finish assignments from rooms in one undo step. With `surface`,
/// removes that surface's override or assignment: a room following a
/// scheme then shows the scheme's value again (or Not set when the
/// scheme has none). Without `surface`, clears the room's scheme and all
/// surface assignments.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoomFinishClear {
    /// Room element ids.
    pub rooms: Vec<u64>,
    /// Surface kind slug to clear (omitted: clear the whole finishes layer).
    #[serde(default)]
    pub surface: Option<String>,
}

impl Command for RoomFinishClear {
    const NAME: &'static str = "room_finish_clear";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let room_ids = validate_rooms(s.project(), &self.rooms)?;
        let surface = match &self.surface {
            Some(text) => Some(parse_surface(text)?),
            None => None,
        };
        edit(s, t!("tx-room-finish-clear"), |e| {
            for rid in &room_ids {
                if let Some(ElementKind::Room(room)) = e.element_mut(*rid).map(|el| &mut el.kind) {
                    match &surface {
                        Some(surface) => {
                            room.finishes.surfaces.remove(surface);
                        }
                        None => room.finishes = RoomFinishes::default(),
                    }
                }
            }
            Ok(())
        })?;
        Ok(json!({ "rooms": room_ids.iter().map(|id| id.0).collect::<Vec<_>>() }))
    }
}

/// The project's room-finish measurement convention: floor/ceiling area
/// basis (`net` or `gross`), opening deduction threshold, and whether wall
/// openings and floor-level doors are deducted.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct FinishMeasurementGet {}

impl Command for FinishMeasurementGet {
    const NAME: &'static str = "finish_measurement_get";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        serde_json::to_value(&s.project().finish_measurement)
            .map_err(|e| EngineError::invalid(format!("measurement serialization: {e}")))
    }
}

/// Area basis argument of `finish_measurement_set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AreaBasisArg {
    Net,
    Gross,
}

impl From<AreaBasisArg> for AreaBasis {
    fn from(a: AreaBasisArg) -> Self {
        match a {
            AreaBasisArg::Net => AreaBasis::Net,
            AreaBasisArg::Gross => AreaBasis::Gross,
        }
    }
}

/// Change the project's room-finish measurement convention; omitted fields
/// stay as they are. One undo step; quantities in schedules and the finishes
/// index recompute on refresh.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishMeasurementSet {
    /// Floor/ceiling plan area basis (`net` or `gross`).
    #[serde(default)]
    pub area_basis: Option<AreaBasisArg>,
    /// Wall openings with an area at or below this many square metres are
    /// not deducted from wall areas; floor-level doors still interrupt the base.
    #[serde(default)]
    pub opening_threshold: Option<f64>,
    /// Deduct openings over the threshold from wall areas.
    #[serde(default)]
    pub deduct_openings_from_walls: Option<bool>,
    /// Deduct floor-level doors from base/skirting runs.
    #[serde(default)]
    pub deduct_doors_from_base: Option<bool>,
}

impl Command for FinishMeasurementSet {
    const NAME: &'static str = "finish_measurement_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let mut next = s.project().finish_measurement.clone();
        if let Some(basis) = self.area_basis {
            next.area_basis = basis.into();
        }
        if let Some(v) = self.opening_threshold {
            next.opening_threshold = v;
        }
        if let Some(v) = self.deduct_openings_from_walls {
            next.deduct_openings_from_walls = v;
        }
        if let Some(v) = self.deduct_doors_from_base {
            next.deduct_doors_from_base = v;
        }
        next.validate().map_err(|m| EngineError::invalid(format!("invalid_measurement: {m}")))?;
        let saved = next.clone();
        edit(s, t!("tx-finish-measurement-set"), |e| {
            *e.finish_measurement_mut() = next;
            Ok(())
        })?;
        serde_json::to_value(&saved).map_err(|e| EngineError::invalid(format!("measurement serialization: {e}")))
    }
}

/// The Finishes Index: every definition with unit, total measured quantity
/// across the rooms that use it (derived from room assignments and geometry
/// under the project measurement convention) and the rooms/surfaces using
/// it. A use with no quantity (an unclosed room, or a unit its surface is
/// not measured in) has `unmeasured: true` and adds nothing to the total.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct FinishIndex {}

impl Command for FinishIndex {
    const NAME: &'static str = "finish_index";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (p, g) = s.project_and_geometry();
        let mut defs: Vec<&FinishDef> = p.finish_types.values().collect();
        defs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        // Each room is measured once, whatever the number of its finishes.
        let rooms: Vec<_> = p
            .elements
            .values()
            .filter_map(|e| match &e.kind {
                ElementKind::Room(room) => Some((e, room, cc_geom::finish::room_finish_quantities(p, g, e, room))),
                _ => None,
            })
            .collect();
        let mut out = Vec::new();
        for def in defs {
            let mut total = 0.0_f64;
            let mut measured = 0usize;
            let mut usages = Vec::new();
            for (e, room, quantities) in &rooms {
                for surface in room.finishes.surfaces_used(p) {
                    let Some((fid, _)) = room.finishes.resolved(p, &surface) else { continue };
                    if fid != def.id {
                        continue;
                    }
                    let quantities = *quantities;
                    let quantity = quantities
                        .and_then(|q| match (def.unit, surface.as_str()) {
                            (FinishUnit::SquareMetre, SurfaceKind::FLOOR) => Some(q.floor),
                            (FinishUnit::SquareMetre, SurfaceKind::WALL) => Some(q.wall),
                            (FinishUnit::SquareMetre, SurfaceKind::CEILING) => Some(q.ceiling),
                            (FinishUnit::Metre, SurfaceKind::BASE) => Some(q.base_length),
                            (FinishUnit::Each, _) => Some(1.0),
                            _ => None,
                        })
                        .filter(|q| q.is_finite());
                    let unmeasured = quantity.is_none();
                    if let Some(q) = quantity {
                        total += q;
                        measured += 1;
                    }
                    usages.push(json!({
                        "room": e.id.0,
                        "number": room.number,
                        "name": room.name,
                        "surface": surface.as_str(),
                        "quantity": quantity,
                        "unmeasured": unmeasured,
                    }));
                }
            }
            usages.sort_by(|a, b| {
                a["room"].as_u64().cmp(&b["room"].as_u64()).then(a["surface"].as_str().cmp(&b["surface"].as_str()))
            });
            out.push(json!({
                "id": def.id.0,
                "uid": def.uid.to_string(),
                "name": def.name,
                "description": def.description,
                "surface": def.surface.as_str(),
                "unit": def.unit.code(),
                "total": (measured > 0).then_some(total),
                "rooms": usages,
                "unmeasured": usages.iter().filter(|u| u["unmeasured"] == json!(true)).count(),
            }));
        }
        Ok(json!({ "finishes": out, "basis": p.finish_measurement }))
    }
}

/// JSON for a room's finishes as `element_get` derives them.
pub(crate) fn derived_room_finishes(p: &cc_core::Project, room: &cc_core::Room) -> Value {
    room_finishes_json(p, room)
}

/// What a column or beam has on its sides, for `element_get`: the finish of
/// each side and the layers, with the area they cover and their volume.
pub(crate) fn side_finishes_json(p: &cc_core::Project, g: &cc_geom::ModelGeometry, e: &cc_core::Element) -> Value {
    let beam = takes_finishes(&e.kind).unwrap_or(false);
    let name = |id: FinishId| p.finish_by_id(id).map(|d| d.name.clone());
    let sides: serde_json::Map<String, Value> = (e.side_finishes.iter())
        .map(|(side, id)| (side.code(beam).to_string(), json!({"id": id.0, "name": name(*id)})))
        .collect();
    let geom = g.member_finishes.get(&e.id);
    let layers: Vec<Value> = (geom.iter().flat_map(|g| &g.parts))
        .map(|l| {
            json!({
                "finish": l.finish.0,
                "layer": l.layer,
                "sides": l.sides.iter().map(|s| s.code(beam)).collect::<Vec<_>>(),
                "material": l.material,
                "thickness": l.thickness,
                "area": l.area,
                "volume": l.volume,
            })
        })
        .collect();
    json!({
        "sides": sides,
        "layers": layers,
        "area": geom.map_or(0.0, |g| g.area()),
        "volume": geom.map_or(0.0, |g| g.volume()),
    })
}

/// Put a finish of the project on the sides of columns and beams, or take it
/// off: the layers of its build-up that have a thickness are laid around the
/// structural body, from the body out, and lose what slabs, walls and other
/// members occupy. The body, its section and its volume stay as they are;
/// `element_get` gives the area and volume of the layers (`side_finishes`),
/// and column and beam schedules have fields for them. The finish is
/// measured by area and at most 0.5 m thick; changing it changes every
/// member with it. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MemberFinishSet {
    /// Ids of columns and beams.
    pub elements: Vec<u64>,
    /// Finish id; none takes the finish off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<u64>,
    /// The sides: `left`, `right`, `top` and `bottom` of a beam (seen from
    /// its start), `x_max`, `y_max`, `x_min` and `y_min` of a column (where
    /// they face in its section). Default: every side, but for a finish on a
    /// beam's top, which has to be named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<Vec<String>>,
}

impl Command for MemberFinishSet {
    const NAME: &'static str = "member_finish_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let finish = self.finish.map(FinishId);
        if let Some(id) = finish {
            let def = p.finish_by_id(id).ok_or_else(|| EngineError::not_found("finish"))?;
            if let Some(problem) = def.member_problem() {
                return Err(EngineError::invalid(problem));
            }
        }
        if self.elements.is_empty() {
            return Err(EngineError::invalid("no elements"));
        }
        let mut targets: Vec<(ElementId, Vec<MemberSide>)> = Vec::new();
        for id in &self.elements {
            let id = refs::element(p, *id)?;
            let beam = (p.element(id).and_then(|e| takes_finishes(&e.kind)))
                .ok_or_else(|| EngineError::invalid(format!("element {id} is not a column or beam")))?;
            let sides = match &self.sides {
                Some(names) => names
                    .iter()
                    .map(|n| {
                        MemberSide::from_code(n, beam).ok_or_else(|| {
                            let known = MemberSide::ALL.map(|s| s.code(beam)).join(", ");
                            EngineError::invalid(format!("unknown side '{n}' of element {id}: use {known}"))
                        })
                    })
                    .collect::<Result<Vec<_>>>()?,
                None if finish.is_none() => MemberSide::ALL.to_vec(),
                None => MemberSide::usual(beam).to_vec(),
            };
            targets.push((id, sides));
        }
        edit(s, t!("tx-member-finish"), |e| {
            for (id, sides) in &targets {
                let Some(el) = e.element_mut(*id) else { continue };
                for side in sides {
                    match finish {
                        Some(f) => el.side_finishes.insert(*side, f),
                        None => el.side_finishes.remove(side),
                    };
                }
            }
            Ok(())
        })?;
        let (p, g) = s.project_and_geometry();
        let out: Vec<Value> = (targets.iter())
            .filter_map(|(id, _)| p.element(*id))
            .map(|e| json!({"id": e.id.0, "side_finishes": side_finishes_json(p, g, e)}))
            .collect();
        Ok(json!({ "elements": out }))
    }
}
