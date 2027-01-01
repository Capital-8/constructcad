//! Project parameters (see `cc_core::parameter`): defining them, and the
//! values elements and types hold for them.

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::parameter::{DEFAULT_PSET, MAX_PARAMETERS, ParamType, ParamValue, ParamValues, ProjectParameter};
use cc_core::{Category, ParameterId, Project, Uid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The largest parameter file read, bytes.
const MAX_FILE_BYTES: u64 = 8 << 20;
/// The format of parameter files.
const FILE_FORMAT: &str = "ccad-parameters";

/// A project parameter by id or name.
pub fn parameter(p: &Project, r: &Ref) -> Result<ParameterId> {
    match r {
        Ref::Id(id) => {
            let id = ParameterId(*id);
            p.parameter(id).map(|_| id).ok_or_else(|| EngineError::not_found(format!("no parameter with id {}", id.0)))
        }
        Ref::Name(n) => p
            .parameter_named(n)
            .map(|x| x.id)
            .ok_or_else(|| EngineError::not_found(format!("no parameter named '{n}'"))),
    }
}

/// A parameter's value as JSON: text, integer, number (SI units) or boolean.
pub fn value_json(v: &ParamValue) -> Value {
    match v {
        ParamValue::Text(s) => json!(s),
        ParamValue::Integer(i) => json!(i),
        ParamValue::Number(n) => json!(n),
        ParamValue::Bool(b) => json!(b),
    }
}

/// A JSON value for parameter `param`: `None` for `null` (no value).
pub fn value_from_json(param: &ProjectParameter, v: &Value) -> Result<Option<ParamValue>> {
    let bad = || {
        EngineError::invalid(format!(
            "'{}' takes a {} value",
            param.name,
            match param.kind {
                ParamType::Text => "text",
                ParamType::Integer => "whole number",
                ParamType::YesNo => "true or false",
                _ => "number",
            }
        ))
    };
    let value = match (param.kind, v) {
        (_, Value::Null) => return Ok(None),
        (ParamType::Text, Value::String(s)) => ParamValue::Text(s.clone()),
        (ParamType::Text, Value::Number(n)) => ParamValue::Text(n.to_string()),
        (ParamType::Integer, Value::Number(n)) => {
            let i =
                n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 9.0e15).map(|f| f as i64));
            ParamValue::Integer(i.ok_or_else(bad)?)
        }
        (ParamType::YesNo, Value::Bool(b)) => ParamValue::Bool(*b),
        (t, Value::Number(n)) if t.is_real() => ParamValue::Number(n.as_f64().ok_or_else(bad)?),
        _ => return Err(bad()),
    };
    if !value.fits(param.kind) {
        return Err(bad());
    }
    Ok(Some(value))
}

/// `values` with `patch` (parameter name or id → value, `null` removing
/// it) applied, for an element (`by_type` false) or a type of `category`.
pub fn patch_values(
    p: &Project,
    category: Category,
    by_type: bool,
    values: &ParamValues,
    patch: &Map<String, Value>,
) -> Result<ParamValues> {
    let mut out = values.clone();
    for (key, v) in patch {
        let r = key.parse::<u64>().map_or_else(|_| Ref::Name(key.clone()), Ref::Id);
        let id = parameter(p, &r)?;
        let param = p.parameter(id).ok_or_else(|| EngineError::not_found("parameter"))?;
        if !param.applies_to(category) {
            return Err(EngineError::invalid(format!(
                "'{}' does not apply to {}",
                param.name,
                refs::category_name(category)
            )));
        }
        if param.by_type != by_type {
            return Err(EngineError::invalid(if param.by_type {
                format!("'{}' is a type parameter: set it with type_set", param.name)
            } else {
                format!("'{}' is an instance parameter: set it with element_set", param.name)
            }));
        }
        match value_from_json(param, v)? {
            Some(value) => out.insert(id, value),
            None => out.remove(&id),
        };
    }
    Ok(out)
}

/// The parameters elements (or types, `by_type`) of `category` have, by
/// name, with `values`' value or null.
pub fn values_json(p: &Project, category: Category, by_type: bool, values: &ParamValues) -> Value {
    let map: Map<String, Value> = p
        .parameters_for(category, by_type)
        .map(|x| (x.name.clone(), values.get(&x.id).map_or(Value::Null, value_json)))
        .collect();
    Value::Object(map)
}

fn parameter_json(x: &ProjectParameter) -> Value {
    json!({
        "id": x.id.0,
        "name": x.name,
        "kind": x.kind.name(),
        "categories": x.categories.iter().map(|c| refs::category_name(*c)).collect::<Vec<_>>(),
        "by_type": x.by_type,
        "group": x.group,
        "pset": x.pset_name(),
        "description": x.description,
        "uid": x.uid.to_string(),
    })
}

fn kind_of(name: &str) -> Result<ParamType> {
    ParamType::from_name(name.trim()).ok_or_else(|| {
        EngineError::invalid(format!("unknown kind '{name}' ({})", ParamType::ALL.map(|t| t.name()).join(", ")))
    })
}

fn categories_of(names: &[String]) -> Result<BTreeSet<Category>> {
    names.iter().map(|n| refs::category(n)).collect()
}

/// A parameter that is valid and whose name no other parameter (but `except`) has.
fn checked(p: &Project, x: &ProjectParameter, except: Option<ParameterId>) -> Result<()> {
    if let Some(message) = x.check() {
        return Err(EngineError::invalid(message));
    }
    if p.parameter_named(&x.name).is_some_and(|o| Some(o.id) != except) {
        return Err(EngineError::invalid(format!("a parameter is already named '{}'", x.name.trim())));
    }
    Ok(())
}

/// The project's parameters: id, name, `kind` (`text`, `integer`,
/// `number`, `length`, `area`, `volume`, `angle`, `yes_no`), the
/// categories that have it, whether it is a type parameter, its group, the
/// IFC property set it is exported in and its description.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParametersList {}

impl Command for ParametersList {
    const NAME: &'static str = "parameters_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        Ok(json!(s.project().parameters.iter().map(parameter_json).collect::<Vec<_>>()))
    }
}

/// Add a project parameter: a field every element of the given categories
/// has (or, with `by_type`, every type of them), set with `element_set`,
/// `elements_set` or `type_set` (`parameters`), shown in the properties,
/// schedules and tags, and exported to IFC. Returns the parameter.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParameterCreate {
    /// Its name, unique in the project (case ignored).
    pub name: String,
    /// What it holds: `text` (the default), `integer`, `number`, `length`
    /// (meters), `area` (m²), `volume` (m³), `angle` (degrees) or `yes_no`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The categories that have it (`wall`, `door`, `room`…), at least one.
    pub categories: Vec<String>,
    /// A type parameter: one value per type instead of per element.
    #[serde(default)]
    pub by_type: bool,
    /// The heading the properties show it under (empty: *Other*).
    #[serde(default)]
    pub group: String,
    /// The IFC property set it is exported in (default `CC_ProjectParameters`).
    #[serde(default)]
    pub pset: String,
    /// What it is for.
    #[serde(default)]
    pub description: String,
}

impl Command for ParameterCreate {
    const NAME: &'static str = "parameter_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.parameters.len() >= MAX_PARAMETERS {
            return Err(EngineError::invalid(format!("a project has at most {MAX_PARAMETERS} parameters")));
        }
        let kind = self.kind.as_deref().map(kind_of).transpose()?.unwrap_or_default();
        let mut x = ProjectParameter {
            id: ParameterId(0),
            uid: Uid::generate(),
            name: self.name.trim().to_string(),
            kind,
            categories: categories_of(&self.categories)?,
            by_type: self.by_type,
            group: self.group.trim().to_string(),
            pset: self.pset.trim().to_string(),
            description: self.description,
        };
        checked(p, &x, None)?;
        let id = edit(s, t!("tx-parameter-create"), |e| {
            x.id = ParameterId(e.alloc_id());
            let id = x.id;
            e.parameters_mut().push(x);
            Ok(id)
        })?;
        let p = s.project();
        p.parameter(id).map(parameter_json).ok_or_else(|| EngineError::not_found("parameter"))
    }
}

/// Change a project parameter: its name, categories (values on elements or
/// types of categories taken away are removed, and their schedules stop
/// showing it), group, property set or
/// description. Its kind and whether it is a type parameter stay: delete
/// it and create another to change them. Returns the parameter.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParameterSet {
    /// The parameter (id or name).
    pub parameter: Ref,
    /// New name (unique in the project).
    #[serde(default)]
    pub name: Option<String>,
    /// The categories that have it, replacing the ones it has.
    #[serde(default)]
    pub categories: Option<Vec<String>>,
    /// New group.
    #[serde(default)]
    pub group: Option<String>,
    /// New IFC property set.
    #[serde(default)]
    pub pset: Option<String>,
    /// New description.
    #[serde(default)]
    pub description: Option<String>,
}

impl Command for ParameterSet {
    const NAME: &'static str = "parameter_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = parameter(p, &self.parameter)?;
        let mut x = p.parameter(id).cloned().ok_or_else(|| EngineError::not_found("parameter"))?;
        if let Some(n) = &self.name {
            x.name = n.trim().to_string();
        }
        if let Some(c) = &self.categories {
            x.categories = categories_of(c)?;
        }
        if let Some(g) = &self.group {
            x.group = g.trim().to_string();
        }
        if let Some(ps) = &self.pset {
            x.pset = ps.trim().to_string();
        }
        if let Some(d) = self.description {
            x.description = d;
        }
        checked(p, &x, Some(id))?;
        let dropped = values_of(p, id, |c| !x.categories.contains(&c));
        let schedules = schedules_using(p, id, |c| !x.categories.contains(&c));
        edit(s, t!("tx-parameter-set"), |e| {
            drop_values(e, id, &dropped);
            prune_schedules(e, id, &schedules);
            if let Some(slot) = e.parameters_mut().iter_mut().find(|y| y.id == id) {
                *slot = x;
            }
            Ok(())
        })?;
        s.project().parameter(id).map(parameter_json).ok_or_else(|| EngineError::not_found("parameter"))
    }
}

/// The elements and types holding a value of `id` whose category `which` picks.
struct Holders {
    elements: Vec<cc_core::ElementId>,
    types: Vec<cc_core::ElementTypeId>,
}

fn values_of(p: &Project, id: ParameterId, which: impl Fn(Category) -> bool) -> Holders {
    Holders {
        elements: p
            .elements
            .values()
            .filter(|e| e.params.contains_key(&id) && which(e.category()))
            .map(|e| e.id)
            .collect(),
        types: p
            .types
            .values()
            .filter(|t| t.info.params.contains_key(&id) && which(t.category()))
            .map(|t| t.id)
            .collect(),
    }
}

fn drop_values(e: &mut cc_core::EditCtx, id: ParameterId, holders: &Holders) {
    for x in &holders.elements {
        if let Some(el) = e.element_mut(*x) {
            el.params.remove(&id);
        }
    }
    for x in &holders.types {
        if let Some(t) = e.type_mut(*x) {
            t.info.params.remove(&id);
        }
    }
}

/// The schedules that show, filter, sort or format by parameter `id` and
/// whose category `gone` says loses it.
fn schedules_using(p: &Project, id: ParameterId, gone: impl Fn(Category) -> bool) -> Vec<cc_core::ViewId> {
    p.views
        .values()
        .filter(|v| match &v.kind {
            cc_core::ViewKind::Schedule { category, def } => {
                gone(*category) && def.clone().drop_parameters(|x| x != id) > 0
            }
            _ => false,
        })
        .map(|v| v.id)
        .collect()
}

/// Take parameter `id` out of the schedules `views`.
fn prune_schedules(e: &mut cc_core::EditCtx, id: ParameterId, views: &[cc_core::ViewId]) {
    for v in views {
        if let Some(cc_core::ViewKind::Schedule { def, .. }) = e.view_mut(*v).map(|v| &mut v.kind) {
            def.drop_parameters(|x| x != id);
        }
    }
}

/// Delete a project parameter and every value of it; schedules stop
/// showing, filtering and sorting by it. Returns how many elements and
/// types held one.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParameterDelete {
    /// The parameter (id or name).
    pub parameter: Ref,
}

impl Command for ParameterDelete {
    const NAME: &'static str = "parameter_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = parameter(p, &self.parameter)?;
        let holders = values_of(p, id, |_| true);
        let schedules = schedules_using(p, id, |_| true);
        let counts = json!({"elements": holders.elements.len(), "types": holders.types.len()});
        edit(s, t!("tx-parameter-delete"), |e| {
            drop_values(e, id, &holders);
            prune_schedules(e, id, &schedules);
            e.parameters_mut().retain(|x| x.id != id);
            Ok(())
        })?;
        Ok(counts)
    }
}

/// A parameter as parameter files hold it.
#[derive(Debug, Clone, Deserialize, Serialize)]
struct FileParameter {
    #[serde(default)]
    uid: Uid,
    name: String,
    kind: String,
    categories: Vec<String>,
    #[serde(default)]
    by_type: bool,
    #[serde(default)]
    group: String,
    #[serde(default)]
    pset: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct ParameterFile {
    format: String,
    parameters: Vec<FileParameter>,
}

/// Write the project's parameters (or those named) to a JSON file other
/// projects import with `parameters_import`, so the same parameters (by
/// their unique id) are shared between projects. Returns the path and how
/// many it wrote.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParametersExport {
    /// Path of the file to write (.json).
    pub path: PathBuf,
    /// The parameters to write, by name or id (default: all).
    #[serde(default)]
    pub parameters: Option<Vec<Ref>>,
}

impl Command for ParametersExport {
    const NAME: &'static str = "parameters_export";
    const KIND: CommandKind = CommandKind::File;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_write("path", &self.path)?;
        let p = s.project();
        let chosen: Option<BTreeSet<ParameterId>> =
            self.parameters.as_ref().map(|rs| rs.iter().map(|r| parameter(p, r)).collect()).transpose()?;
        let parameters: Vec<FileParameter> = p
            .parameters
            .iter()
            .filter(|x| chosen.as_ref().is_none_or(|c| c.contains(&x.id)))
            .map(|x| FileParameter {
                uid: x.uid,
                name: x.name.clone(),
                kind: x.kind.name().into(),
                categories: x.categories.iter().map(|c| refs::category_name(*c)).collect(),
                by_type: x.by_type,
                group: x.group.clone(),
                pset: x.pset.clone(),
                description: x.description.clone(),
            })
            .collect();
        let count = parameters.len();
        let file = ParameterFile { format: FILE_FORMAT.into(), parameters };
        let text = serde_json::to_string_pretty(&file).map_err(|e| EngineError::invalid(e.to_string()))?;
        std::fs::write(&self.path, text)?;
        Ok(json!({"path": self.path, "parameters": count}))
    }
}

/// Add the parameters of a file `parameters_export` wrote. A parameter the
/// project already has (the same unique id, or the same name) is skipped,
/// as is one whose kind or categories are not known. One undo step.
/// Returns the names added and skipped.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ParametersImport {
    /// Path of the file to read.
    pub path: PathBuf,
}

impl Command for ParametersImport {
    const NAME: &'static str = "parameters_import";
    const KIND: CommandKind = CommandKind::Edit;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_read("path", &self.path)?;
        if std::fs::metadata(&self.path)?.len() > MAX_FILE_BYTES {
            return Err(EngineError::invalid(format!("the file is larger than {} MB", MAX_FILE_BYTES >> 20)));
        }
        let text = std::fs::read_to_string(&self.path)?;
        let file: ParameterFile =
            serde_json::from_str(&text).map_err(|e| EngineError::invalid(format!("not a parameter file: {e}")))?;
        if file.format != FILE_FORMAT {
            return Err(EngineError::invalid("not a parameter file"));
        }
        let p = s.project();
        let mut added: Vec<ProjectParameter> = Vec::new();
        let mut skipped: Vec<String> = Vec::new();
        for f in file.parameters {
            let uid = Some(f.uid).filter(|u| !u.is_nil());
            let known = uid.is_some_and(|u| p.parameters.iter().any(|x| x.uid == u))
                || p.parameter_named(&f.name).is_some()
                || added.iter().any(|x| x.name.trim().eq_ignore_ascii_case(f.name.trim()));
            let made = (|| -> Result<ProjectParameter> {
                Ok(ProjectParameter {
                    id: ParameterId(0),
                    uid: uid.unwrap_or_else(Uid::generate),
                    name: f.name.trim().to_string(),
                    kind: kind_of(&f.kind)?,
                    categories: categories_of(&f.categories)?,
                    by_type: f.by_type,
                    group: f.group.trim().to_string(),
                    pset: f.pset.trim().to_string(),
                    description: f.description.clone(),
                })
            })();
            match made {
                Ok(x) if !known && x.check().is_none() && p.parameters.len() + added.len() < MAX_PARAMETERS => {
                    added.push(x)
                }
                _ => skipped.push(f.name),
            }
        }
        let names: Vec<String> = added.iter().map(|x| x.name.clone()).collect();
        if !added.is_empty() {
            edit(s, t!("tx-parameters-import"), |e| {
                for mut x in added {
                    x.id = ParameterId(e.alloc_id());
                    e.parameters_mut().push(x);
                }
                Ok(())
            })?;
        }
        Ok(json!({"added": names, "skipped": skipped, "pset_default": DEFAULT_PSET}))
    }
}
