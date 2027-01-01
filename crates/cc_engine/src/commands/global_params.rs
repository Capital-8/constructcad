//! Global parameters: named values of the project that drive element
//! fields, level elevations and locked dimensions (`cc_core::global_param`).
//! Every change of a value, or of a binding, sets what it drives in the
//! same undo step; an edit that would move a driven value away from its
//! parameter is refused (see [`check`]).

use super::{edit, variant};
use crate::refs::{self, Ref};
use crate::{Command, CommandKind, EngineError, Result, Session, t};
use cc_core::global_param::{Binding, GlobalKind, GlobalParam, MAX_BINDINGS, MAX_GLOBALS};
use cc_core::{ElementId, ElementKind, GlobalParamId, LevelId, Project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// How far a driven value may be from its parameter's.
const TOLERANCE: f64 = 1e-6;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOLERANCE * b.abs().max(1.0)
}

/// The global parameter `r` names (id or name).
fn param(p: &Project, r: &Ref) -> Result<GlobalParamId> {
    let found = match r {
        Ref::Id(id) => p.global_param(GlobalParamId(*id)),
        Ref::Name(name) => p.global_param_named(name),
    };
    found.map(|g| g.id).ok_or_else(|| EngineError::not_found(format!("global parameter {r:?}")))
}

/// The elements of `ids`, none for an empty list.
fn elements(p: &Project, ids: &[u64]) -> Result<Vec<ElementId>> {
    if ids.is_empty() { Ok(Vec::new()) } else { refs::elements(p, ids) }
}

fn kind(code: &str) -> Result<GlobalKind> {
    GlobalKind::from_code(code).ok_or_else(|| {
        let all: Vec<_> = GlobalKind::ALL.iter().map(|k| k.code()).collect();
        EngineError::invalid(format!("unknown kind {code:?}: one of {}", all.join(", ")))
    })
}

/// A numeric field of an element's own data, as `element_set` names it.
fn field_value(kind: &ElementKind, field: &str) -> Option<f64> {
    let (_, fields) = variant(serde_json::to_value(kind).ok()?);
    fields.get(field)?.as_f64()
}

/// What `binding` holds now.
fn current(p: &Project, binding: &Binding) -> Option<f64> {
    match binding {
        Binding::Field { element, field } => field_value(&p.element(*element)?.kind, field),
        Binding::Level { level } => p.level(*level).map(|l| l.elevation),
        Binding::Dimension { element } => match &p.element(*element)?.kind {
            ElementKind::Dimension(d) => d.locked,
            _ => None,
        },
    }
}

/// The bindings whose value is not their parameter's, with the value they
/// should have and the parameter's name.
fn drift(p: &Project) -> Vec<(Binding, f64, String)> {
    let Ok(values) = p.global_values() else { return Vec::new() };
    let mut out = Vec::new();
    for g in &p.global_params {
        let Some(v) = values.get(&g.id).copied() else { continue };
        for b in &g.bindings {
            if !current(p, b).is_some_and(|c| close(c, v)) {
                out.push((b.clone(), v, g.name.clone()));
            }
        }
    }
    out
}

/// Refuse an edit that leaves a driven value off its parameter's: the
/// parameter is changed instead. Not while the parameters themselves set
/// what they drive.
pub(crate) fn check(driving: bool, p: &Project) -> Result<()> {
    if driving || p.global_params.iter().all(|g| g.bindings.is_empty()) {
        return Ok(());
    }
    match drift(p).into_iter().next() {
        Some((_, _, name)) => Err(EngineError::rejected(t!("msg-global-driven", "name" => name))),
        None => Ok(()),
    }
}

/// Set everything the global parameters drive to their values, one edit
/// per binding that is off.
fn drive(s: &mut Session) -> Result<()> {
    let p = s.project();
    if let Err(e) = p.global_values() {
        return Err(EngineError::invalid(e.to_string()));
    }
    for (binding, v, _) in drift(s.project()) {
        match binding {
            Binding::Field { element, field } => {
                let set = super::edit::ElementSet {
                    id: element.0,
                    level: None,
                    type_ref: None,
                    mark: None,
                    comments: None,
                    params: Some(json!({ field: v })),
                    parameters: None,
                };
                set.run(s)?;
            }
            Binding::Level { level } => {
                let set = super::levels::LevelSet {
                    level: Ref::Id(level.0),
                    name: None,
                    elevation: Some(v),
                    height: None,
                    head_type: None,
                };
                set.run(s)?;
            }
            Binding::Dimension { element } => crate::dimensions::set_value(s, element, v)?,
        }
    }
    // What a binding could not take (a field the element keeps in range…).
    match drift(s.project()).into_iter().next() {
        Some((_, _, name)) => Err(EngineError::rejected(t!("msg-global-cannot-drive", "name" => name))),
        None => Ok(()),
    }
}

/// Run `f` (edits of the parameters) and then set what they drive, as one
/// undo step named `name`; nothing changes if any of it fails.
fn change(s: &mut Session, name: String, f: impl FnOnce(&mut Session) -> Result<()>) -> Result<()> {
    let depth = s.doc.undo_depth();
    let was = std::mem::replace(&mut s.driving_globals, true);
    let result = f(s).and_then(|()| drive(s));
    s.driving_globals = was;
    if let Err(e) = result {
        s.undo_to(depth);
        return Err(e);
    }
    s.doc.squash_since(depth, name);
    Ok(())
}

fn binding_json(p: &Project, b: &Binding) -> Value {
    match b {
        Binding::Field { element, field } => json!({
            "kind": "field",
            "element": element.0,
            "category": p.element(*element).map(|e| refs::category_name(e.category())),
            "field": field,
        }),
        Binding::Level { level } => json!({
            "kind": "level",
            "level": level.0,
            "name": p.level(*level).map(|l| l.name.clone()),
        }),
        Binding::Dimension { element } => json!({ "kind": "dimension", "element": element.0 }),
    }
}

fn param_json(p: &Project, g: &GlobalParam, value: Option<f64>) -> Value {
    json!({
        "id": g.id.0,
        "name": g.name,
        "kind": g.kind.code(),
        "value": value.unwrap_or(g.value),
        "formula": g.formula,
        "group": g.group,
        "description": g.description,
        "used_by": p.global_users(g.id).iter().map(|u| u.name.clone()).collect::<Vec<_>>(),
        "bindings": g.bindings.iter().map(|b| binding_json(p, b)).collect::<Vec<_>>(),
    })
}

fn out(s: &Session, id: GlobalParamId) -> Value {
    let p = s.project();
    let values = p.global_values().unwrap_or_default();
    p.global_param(id).map(|g| param_json(p, g, values.get(&id).copied())).unwrap_or(Value::Null)
}

/// Rewrite the names `old` in a formula as `new`, case ignored (numbers
/// like `2e3` are left alone).
fn rename_in(formula: &str, old: &str, new: &str) -> String {
    let mut out = String::with_capacity(formula.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        let starts_digit = word.chars().next().is_some_and(|c| c.is_ascii_digit());
        if !starts_digit && word.eq_ignore_ascii_case(old) {
            out.push_str(new);
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in formula.chars() {
        if cc_core::expr::is_ident_char(c) || (c == '.' && word.chars().next().is_some_and(|c| c.is_ascii_digit())) {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// A name a new or renamed parameter can take.
fn check_name(p: &Project, name: &str, own: Option<GlobalParamId>) -> Result<String> {
    let name = name.trim().to_string();
    if p.global_param_named(&name).is_some_and(|g| Some(g.id) != own) {
        return Err(EngineError::invalid(format!("a global parameter named {name:?} exists")));
    }
    Ok(name)
}

/// The values worked out after a change, or why they cannot be.
fn check_values(p: &Project) -> Result<()> {
    p.global_values().map(|_| ()).map_err(|e| EngineError::invalid(e.to_string()))
}

/// Create a global parameter: a named value of the project (`length`,
/// `area`, `volume`, `angle`, `number`, `integer` or `yes_no`), set by
/// hand or worked out by a formula of other global parameters.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamCreate {
    /// Its name, as formulas use it: letters, digits and `_`, not starting with a digit.
    pub name: String,
    /// `length` (the default), `area`, `volume`, `angle`, `number`, `integer` or `yes_no`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The value: meters, square or cubic meters, degrees, or a plain number (default 0).
    #[serde(default)]
    pub value: Option<f64>,
    /// A formula of other global parameters that gives the value (`ceiling + slab`).
    #[serde(default)]
    pub formula: Option<String>,
    /// The group it is listed in.
    #[serde(default)]
    pub group: Option<String>,
    /// What it is for.
    #[serde(default)]
    pub description: Option<String>,
}

impl Command for GlobalParamCreate {
    const NAME: &'static str = "global_param_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.global_params.len() >= MAX_GLOBALS {
            return Err(EngineError::invalid(format!("a project keeps at most {MAX_GLOBALS} global parameters")));
        }
        let name = check_name(p, &self.name, None)?;
        let g = GlobalParam {
            id: GlobalParamId(0),
            name,
            kind: self.kind.as_deref().map(kind).transpose()?.unwrap_or_default(),
            value: self.value.unwrap_or(0.0),
            formula: self.formula.unwrap_or_default().trim().to_string(),
            group: self.group.unwrap_or_default().trim().to_string(),
            description: self.description.unwrap_or_default().trim().to_string(),
            bindings: Vec::new(),
        };
        if let Some(why) = g.check() {
            return Err(EngineError::invalid(why));
        }
        let id = edit(s, t!("tx-global-create"), |e| {
            let id = GlobalParamId(e.alloc_id());
            e.global_params_mut().push(GlobalParam { id, ..g });
            check_values(e.project())?;
            Ok(id)
        })?;
        Ok(out(s, id))
    }
}

/// Change a global parameter: its name (formulas that use it follow), kind,
/// value, formula (`""` to set it by hand), group or description. What it
/// drives, and what the parameters worked out from it drive, follow in the
/// same undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamSet {
    /// The parameter, id or name.
    pub param: Ref,
    /// New name.
    #[serde(default)]
    pub name: Option<String>,
    /// New kind.
    #[serde(default)]
    pub kind: Option<String>,
    /// New value (a parameter with a formula takes the formula's).
    #[serde(default)]
    pub value: Option<f64>,
    /// New formula (`""`: none).
    #[serde(default)]
    pub formula: Option<String>,
    /// New group.
    #[serde(default)]
    pub group: Option<String>,
    /// New description.
    #[serde(default)]
    pub description: Option<String>,
}

impl Command for GlobalParamSet {
    const NAME: &'static str = "global_param_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = param(p, &self.param)?;
        let Some(old) = p.global_param(id).cloned() else { return Err(EngineError::not_found("global parameter")) };
        let mut g = old.clone();
        if let Some(n) = &self.name {
            g.name = check_name(p, n, Some(id))?;
        }
        if let Some(k) = &self.kind {
            g.kind = kind(k)?;
        }
        if let Some(v) = self.value {
            g.value = v;
        }
        if let Some(f) = &self.formula {
            g.formula = f.trim().to_string();
        }
        if let Some(t) = &self.group {
            g.group = t.trim().to_string();
        }
        if let Some(t) = &self.description {
            g.description = t.trim().to_string();
        }
        if let Some(why) = g.check() {
            return Err(EngineError::invalid(why));
        }
        if g.kind != GlobalKind::Length && g.bindings.iter().any(|b| !matches!(b, Binding::Field { .. })) {
            return Err(EngineError::invalid("levels and dimensions are driven by length parameters only"));
        }
        let renamed = (g.name != old.name).then(|| (old.name.clone(), g.name.clone()));
        change(s, t!("tx-global-set"), |s| {
            edit(s, t!("tx-global-set"), |e| {
                let globals = e.global_params_mut();
                if let Some((from, to)) = &renamed {
                    for other in globals.iter_mut().filter(|x| x.id != id) {
                        other.formula = rename_in(&other.formula, from, to);
                    }
                }
                if let Some(slot) = globals.iter_mut().find(|x| x.id == id) {
                    *slot = g;
                }
                check_values(e.project())
            })
        })?;
        Ok(out(s, id))
    }
}

/// Delete a global parameter: what it drove keeps its value. Refused while
/// another parameter's formula uses it.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamDelete {
    /// The parameter, id or name.
    pub param: Ref,
}

impl Command for GlobalParamDelete {
    const NAME: &'static str = "global_param_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = param(p, &self.param)?;
        let users: Vec<String> = p.global_users(id).iter().map(|g| g.name.clone()).collect();
        if !users.is_empty() {
            return Err(EngineError::rejected(t!("msg-global-in-use", "names" => users.join(", "))));
        }
        edit(s, t!("tx-global-delete"), |e| {
            e.global_params_mut().retain(|g| g.id != id);
            Ok(())
        })?;
        Ok(json!({ "deleted": id.0 }))
    }
}

/// The project's global parameters: values (formulas worked out), what
/// they drive and which formulas use them.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamList {}

impl Command for GlobalParamList {
    const NAME: &'static str = "global_param_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let (values, error) = match p.global_values() {
            Ok(v) => (v, None),
            Err(e) => (Default::default(), Some(e.to_string())),
        };
        let list: Vec<Value> = p.global_params.iter().map(|g| param_json(p, g, values.get(&g.id).copied())).collect();
        Ok(json!({ "params": list, "error": error }))
    }
}

/// Make a global parameter drive: a numeric field of elements (`field` of
/// `ids`, as `element_set` names it in `params`: `height`, `top_offset`…;
/// in the field's own unit), the elevation of `levels` and the value of
/// `dimensions` (locked, so their elements hold it). Each takes the
/// parameter's value now; a binding to another parameter moves here.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamBind {
    /// The parameter, id or name.
    pub param: Ref,
    /// Elements whose `field` it drives.
    #[serde(default)]
    pub ids: Vec<u64>,
    /// The field of `ids` it drives.
    #[serde(default)]
    pub field: Option<String>,
    /// Levels (id or name) whose elevation it drives (length parameters).
    #[serde(default)]
    pub levels: Vec<Ref>,
    /// Dimensions whose value it drives (length parameters; linear or
    /// aligned dimensions of plans with both ends on elements).
    #[serde(default)]
    pub dimensions: Vec<u64>,
}

impl Command for GlobalParamBind {
    const NAME: &'static str = "global_param_bind";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = param(p, &self.param)?;
        let Some(g) = p.global_param(id) else { return Err(EngineError::not_found("global parameter")) };
        let mut new: Vec<Binding> = Vec::new();
        let ids = elements(p, &self.ids)?;
        if !ids.is_empty() {
            let field = self.field.as_deref().map(str::trim).filter(|f| !f.is_empty());
            let Some(field) = field else { return Err(EngineError::invalid("give the `field` of `ids` to drive")) };
            for e in &ids {
                let Some(element) = p.element(*e) else { continue };
                if field_value(&element.kind, field).is_none() {
                    return Err(EngineError::invalid(format!("element {} has no number field `{field}`", e.0)));
                }
                new.push(Binding::Field { element: *e, field: field.to_string() });
            }
        }
        let length = g.kind == GlobalKind::Length;
        for l in &self.levels {
            new.push(Binding::Level { level: refs::level(p, l)? });
        }
        for e in elements(p, &self.dimensions)? {
            let Some(ElementKind::Dimension(d)) = p.element(e).map(|x| &x.kind) else {
                return Err(EngineError::invalid(format!("element {} is not a dimension", e.0)));
            };
            if !(d.can_lock() && p.view(d.view).is_some_and(|v| v.is_plan())) {
                return Err(EngineError::rejected(t!("msg-dim-cannot-lock")));
            }
            new.push(Binding::Dimension { element: e });
        }
        if new.is_empty() {
            return Err(EngineError::invalid("nothing to bind: give `ids` and `field`, `levels` or `dimensions`"));
        }
        if !length && new.iter().any(|b| !matches!(b, Binding::Field { .. })) {
            return Err(EngineError::invalid("levels and dimensions are driven by length parameters only"));
        }
        if g.bindings.len() + new.len() > MAX_BINDINGS {
            return Err(EngineError::invalid(format!("a parameter drives at most {MAX_BINDINGS} values")));
        }
        let count = new.len();
        change(s, t!("tx-global-bind"), |s| {
            edit(s, t!("tx-global-bind"), |e| {
                for g in e.global_params_mut().iter_mut() {
                    g.bindings.retain(|b| !new.contains(b));
                }
                if let Some(g) = e.global_params_mut().iter_mut().find(|g| g.id == id) {
                    g.bindings.extend(new.iter().cloned());
                }
                // Driven dimensions are locked, at their value for now.
                for b in &new {
                    if let Binding::Dimension { element } = b
                        && let Some(ElementKind::Dimension(d)) = e.element_mut(*element).map(|x| &mut x.kind)
                        && d.locked.is_none()
                    {
                        d.locked = Some(d.value());
                    }
                }
                Ok(())
            })
        })?;
        let mut o = out(s, id);
        o["bound"] = json!(count);
        Ok(o)
    }
}

/// Stop global parameters from driving: every field of `ids` (or only
/// `field`), `levels` and `dimensions` (which stay locked). Values stay.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlobalParamUnbind {
    /// Elements whose driven fields are freed.
    #[serde(default)]
    pub ids: Vec<u64>,
    /// Only this field of `ids`.
    #[serde(default)]
    pub field: Option<String>,
    /// Levels (id or name) whose elevation is freed.
    #[serde(default)]
    pub levels: Vec<Ref>,
    /// Dimensions whose value is freed.
    #[serde(default)]
    pub dimensions: Vec<u64>,
}

impl Command for GlobalParamUnbind {
    const NAME: &'static str = "global_param_unbind";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let ids: Vec<ElementId> = elements(p, &self.ids)?;
        let dims: Vec<ElementId> = elements(p, &self.dimensions)?;
        let levels: Vec<LevelId> = self.levels.iter().map(|l| refs::level(p, l)).collect::<Result<_>>()?;
        let field = self.field.as_deref().map(str::trim).filter(|f| !f.is_empty()).map(str::to_string);
        let freed = |b: &Binding| match b {
            Binding::Field { element, field: f } => ids.contains(element) && field.as_ref().is_none_or(|x| x == f),
            Binding::Level { level } => levels.contains(level),
            Binding::Dimension { element } => dims.contains(element),
        };
        let count: usize = p.global_params.iter().map(|g| g.bindings.iter().filter(|b| freed(b)).count()).sum();
        if count > 0 {
            edit(s, t!("tx-global-unbind"), |e| {
                for g in e.global_params_mut().iter_mut() {
                    g.bindings.retain(|b| !freed(b));
                }
                Ok(())
            })?;
        }
        Ok(json!({ "unbound": count }))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn renames_in_formulas_leave_numbers_and_other_names() {
        assert_eq!(super::rename_in("Slab*2 + slabs + 2e3 - slab", "slab", "deck"), "deck*2 + slabs + 2e3 - deck");
        assert_eq!(super::rename_in("1.5e2*e", "e", "k"), "1.5e2*k");
    }
}
