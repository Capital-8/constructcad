//! Global parameters: named values of the project (`ceiling_height =
//! 2.80`, `slab = 0.12`), set by hand or worked out by a formula of the
//! others (`floor_to_floor = ceiling_height + slab`), that drive what they
//! are bound to: a numeric field of elements (a wall's height, a room's
//! height…), the elevation of levels and the value of locked dimensions.
//! The engine applies a parameter's value to its bindings whenever it
//! changes (see `cc_engine::commands::global_params`).

use crate::{ElementId, GlobalParamId, LevelId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The most global parameters a project keeps.
pub const MAX_GLOBALS: usize = 500;
/// The most bindings one parameter keeps.
pub const MAX_BINDINGS: usize = 10_000;
/// The longest name, group and description.
pub const MAX_NAME: usize = 64;
pub const MAX_TEXT: usize = 500;
/// The largest value kept (in its unit).
pub const MAX_VALUE: f64 = 1.0e9;

/// The kind of a global parameter's value: what unit it shows in (values
/// are kept in meters, square and cubic meters and degrees).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlobalKind {
    #[default]
    Length,
    Area,
    Volume,
    Angle,
    Number,
    Integer,
    /// 1 for yes, 0 for no.
    YesNo,
}

impl GlobalKind {
    pub const ALL: [GlobalKind; 7] = [
        GlobalKind::Length,
        GlobalKind::Area,
        GlobalKind::Volume,
        GlobalKind::Angle,
        GlobalKind::Number,
        GlobalKind::Integer,
        GlobalKind::YesNo,
    ];

    pub fn code(self) -> &'static str {
        match self {
            GlobalKind::Length => "length",
            GlobalKind::Area => "area",
            GlobalKind::Volume => "volume",
            GlobalKind::Angle => "angle",
            GlobalKind::Number => "number",
            GlobalKind::Integer => "integer",
            GlobalKind::YesNo => "yes_no",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code().eq_ignore_ascii_case(code.trim()))
    }

    /// The translation key of its name.
    pub fn key(self) -> &'static str {
        match self {
            GlobalKind::Length => "gp-kind-length",
            GlobalKind::Area => "gp-kind-area",
            GlobalKind::Volume => "gp-kind-volume",
            GlobalKind::Angle => "gp-kind-angle",
            GlobalKind::Number => "gp-kind-number",
            GlobalKind::Integer => "gp-kind-integer",
            GlobalKind::YesNo => "gp-kind-yes-no",
        }
    }

    /// `value` as this kind keeps it: integers rounded, yes/no as 0 or 1.
    pub fn normalized(self, value: f64) -> f64 {
        match self {
            GlobalKind::Integer => value.round(),
            GlobalKind::YesNo => {
                if value.abs() > crate::expr::EQUAL {
                    1.0
                } else {
                    0.0
                }
            }
            _ => value,
        }
    }
}

/// What a global parameter drives.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Binding {
    /// A numeric field of an element's own data (`height`, `top_offset`…),
    /// as `element_set` names it in `params`.
    Field { element: ElementId, field: String },
    /// A level's elevation.
    Level { level: LevelId },
    /// A dimension's value (locked when bound, so the elements hold it).
    Dimension { element: ElementId },
}

impl Binding {
    /// The element it drives, if any.
    pub fn element(&self) -> Option<ElementId> {
        match self {
            Binding::Field { element, .. } | Binding::Dimension { element } => Some(*element),
            Binding::Level { .. } => None,
        }
    }
}

/// A global parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlobalParam {
    pub id: GlobalParamId,
    /// Its name, usable in formulas: letters, digits and `_`, not starting
    /// with a digit (see [`crate::expr::is_valid_name`]); unique, case ignored.
    pub name: String,
    #[serde(default)]
    pub kind: GlobalKind,
    /// The value, in meters, square or cubic meters, degrees or plain.
    pub value: f64,
    /// A formula of other global parameters that gives the value (empty: set by hand).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub formula: String,
    /// Where it is listed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// What it drives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bindings: Vec<Binding>,
}

impl GlobalParam {
    /// Why it is not valid as it stands (its bindings and formula aside).
    pub fn check(&self) -> Option<String> {
        let name = self.name.trim();
        if !crate::expr::is_valid_name(name) {
            return Some(format!(
                "{name:?} is not a name formulas can use: letters, digits and _, not starting with a digit"
            ));
        }
        if name.chars().count() > MAX_NAME {
            return Some(format!("names are at most {MAX_NAME} characters"));
        }
        if self.group.chars().count() > MAX_NAME || self.description.chars().count() > MAX_TEXT {
            return Some(format!("groups are at most {MAX_NAME} characters, descriptions {MAX_TEXT}"));
        }
        if self.formula.len() > crate::expr::MAX_LEN {
            return Some("the formula is too long".into());
        }
        if !self.value.is_finite() || self.value.abs() > MAX_VALUE {
            return Some("the value is not a finite number in range".into());
        }
        None
    }
}

/// Why the values of the project's global parameters cannot be worked out.
#[derive(Debug, Clone, PartialEq)]
pub enum GlobalError {
    /// A formula refers back to its own parameter, through others or not.
    Cycle(String),
    /// A formula that cannot be read or worked out.
    Formula { name: String, error: crate::expr::ExprError },
}

impl std::fmt::Display for GlobalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GlobalError::Cycle(name) => write!(f, "the formula of {name} refers back to it"),
            GlobalError::Formula { name, error } => write!(f, "the formula of {name}: {error}"),
        }
    }
}

impl crate::Project {
    pub fn global_param(&self, id: GlobalParamId) -> Option<&GlobalParam> {
        self.global_params.iter().find(|g| g.id == id)
    }

    /// The global parameter named `name` (case ignored, spaces around too).
    pub fn global_param_named(&self, name: &str) -> Option<&GlobalParam> {
        let name = name.trim();
        self.global_params.iter().find(|g| g.name.eq_ignore_ascii_case(name))
    }

    /// The values of every global parameter, formulas worked out (in
    /// order of what they use); the first problem otherwise.
    pub fn global_values(&self) -> Result<BTreeMap<GlobalParamId, f64>, GlobalError> {
        let mut done: BTreeMap<GlobalParamId, f64> = BTreeMap::new();
        for g in &self.global_params {
            let mut path = BTreeSet::new();
            self.global_value(g, &mut done, &mut path)?;
        }
        Ok(done)
    }

    fn global_value(
        &self,
        g: &GlobalParam,
        done: &mut BTreeMap<GlobalParamId, f64>,
        path: &mut BTreeSet<GlobalParamId>,
    ) -> Result<f64, GlobalError> {
        if let Some(v) = done.get(&g.id) {
            return Ok(*v);
        }
        if g.formula.trim().is_empty() {
            let v = g.kind.normalized(g.value);
            done.insert(g.id, v);
            return Ok(v);
        }
        if !path.insert(g.id) || path.len() > MAX_GLOBALS {
            return Err(GlobalError::Cycle(g.name.clone()));
        }
        // Names first: an unknown name is reported as the formula's problem.
        let mut values = BTreeMap::new();
        for name in crate::expr::names(&g.formula) {
            if let Some(other) = self.global_param_named(&name) {
                let v = self.global_value(other, done, path)?;
                values.insert(name.to_lowercase(), v);
            }
        }
        path.remove(&g.id);
        let lookup = |n: &str| values.get(&n.to_lowercase()).copied();
        let v = crate::expr::eval(&g.formula, &lookup)
            .map_err(|error| GlobalError::Formula { name: g.name.clone(), error })?;
        let v = g.kind.normalized(v);
        done.insert(g.id, v);
        Ok(v)
    }

    /// The global parameters whose formulas use `id` (directly).
    pub fn global_users(&self, id: GlobalParamId) -> Vec<&GlobalParam> {
        let Some(name) = self.global_param(id).map(|g| g.name.to_lowercase()) else { return Vec::new() };
        self.global_params
            .iter()
            .filter(|g| g.id != id && crate::expr::names(&g.formula).iter().any(|n| n.to_lowercase() == name))
            .collect()
    }

    /// The global parameter bound to `binding`, if one is.
    pub fn global_bound(&self, binding: &Binding) -> Option<&GlobalParam> {
        self.global_params.iter().find(|g| g.bindings.contains(binding))
    }

    /// Drop invalid or repeated global parameters and bindings to what is
    /// gone (or bound twice); returns how many things were removed or reset.
    pub(crate) fn repair_global_params(&mut self) -> usize {
        let mut repairs = 0;
        let mut names = BTreeSet::new();
        let before = self.global_params.len();
        self.global_params.retain(|g| g.check().is_none() && names.insert(g.name.trim().to_lowercase()));
        self.global_params.truncate(MAX_GLOBALS);
        repairs += before - self.global_params.len();
        let elements: BTreeSet<ElementId> = self.elements.keys().copied().collect();
        let levels: BTreeSet<LevelId> = self.levels.iter().map(|l| l.id).collect();
        let dimensions: BTreeSet<ElementId> = self
            .elements
            .values()
            .filter(|e| matches!(e.kind, crate::ElementKind::Dimension(_)))
            .map(|e| e.id)
            .collect();
        let mut seen: BTreeSet<Binding> = BTreeSet::new();
        for g in &mut self.global_params {
            let kept = g.bindings.len();
            g.bindings.retain(|b| {
                let there = match b {
                    Binding::Field { element, field } => {
                        elements.contains(element) && !field.trim().is_empty() && field.len() <= MAX_NAME
                    }
                    Binding::Level { level } => levels.contains(level),
                    Binding::Dimension { element } => dimensions.contains(element),
                };
                there && seen.insert(b.clone())
            });
            g.bindings.truncate(MAX_BINDINGS);
            repairs += kept - g.bindings.len();
        }
        repairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn param(id: u64, name: &str, value: f64, formula: &str) -> GlobalParam {
        GlobalParam {
            id: GlobalParamId(id),
            name: name.into(),
            kind: GlobalKind::Length,
            value,
            formula: formula.into(),
            group: String::new(),
            description: String::new(),
            bindings: Vec::new(),
        }
    }

    #[test]
    fn formulas_use_other_parameters_and_cycles_are_found() {
        let mut p = crate::Project::empty();
        p.global_params =
            vec![param(1, "total", 0.0, "Ceiling + slab"), param(2, "ceiling", 2.8, ""), param(3, "slab", 0.12, "")];
        let v = p.global_values().unwrap();
        assert!((v[&GlobalParamId(1)] - 2.92).abs() < 1e-12);
        assert_eq!(p.global_users(GlobalParamId(2)).len(), 1);
        p.global_params[1].formula = "total - slab".into();
        assert!(matches!(p.global_values(), Err(GlobalError::Cycle(_))));
        p.global_params[1].formula = "nothing * 2".into();
        assert!(matches!(p.global_values(), Err(GlobalError::Formula { .. })));
        assert_eq!(GlobalKind::Integer.normalized(2.6), 3.0);
        assert_eq!(GlobalKind::YesNo.normalized(-4.0), 1.0);
    }

    #[test]
    fn repair_drops_bad_names_repeats_and_dangling_bindings() {
        let mut p = crate::Project::empty();
        let mut a = param(1, "a", 1.0, "");
        a.bindings = vec![
            Binding::Level { level: LevelId(999) },
            Binding::Field { element: ElementId(999), field: "height".into() },
        ];
        p.global_params = vec![a, param(2, "A", 1.0, ""), param(3, "two words", 1.0, ""), param(4, "b", f64::NAN, "")];
        assert_eq!(p.repair_global_params(), 5);
        assert_eq!(p.global_params.len(), 1);
        assert!(p.global_params[0].bindings.is_empty());
    }
}
