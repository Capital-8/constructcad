//! Project parameters: fields the user adds to the elements of chosen
//! categories (each element its own value) or to their types (one value
//! per type), shown in the properties, schedules and tags and exported to
//! IFC in a property set of their own.

use crate::{Category, ParameterId, Project, Uid};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The most parameters a project holds.
pub const MAX_PARAMETERS: usize = 1000;
/// The longest name, group or property set name, in characters.
pub const MAX_NAME: usize = 100;
/// The longest text value, in characters.
pub const MAX_TEXT: usize = 4000;
/// The property set parameters go to when theirs is not named.
pub const DEFAULT_PSET: &str = "CC_ProjectParameters";

/// What kind of value a parameter holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParamType {
    #[default]
    Text,
    Integer,
    /// A plain number with no unit.
    Number,
    /// Meters.
    Length,
    /// Square meters.
    Area,
    /// Cubic meters.
    Volume,
    /// Degrees.
    Angle,
    /// Yes or no.
    YesNo,
}

impl ParamType {
    pub const ALL: [ParamType; 8] = [
        ParamType::Text,
        ParamType::Integer,
        ParamType::Number,
        ParamType::Length,
        ParamType::Area,
        ParamType::Volume,
        ParamType::Angle,
        ParamType::YesNo,
    ];

    /// The name commands use (`text`, `length`, `yes_no`…).
    pub fn name(self) -> &'static str {
        match self {
            ParamType::Text => "text",
            ParamType::Integer => "integer",
            ParamType::Number => "number",
            ParamType::Length => "length",
            ParamType::Area => "area",
            ParamType::Volume => "volume",
            ParamType::Angle => "angle",
            ParamType::YesNo => "yes_no",
        }
    }

    /// The type named `name` (see [`ParamType::name`]).
    pub fn from_name(name: &str) -> Option<ParamType> {
        ParamType::ALL.into_iter().find(|t| t.name() == name)
    }

    /// Translation key of its name.
    pub fn key(self) -> &'static str {
        match self {
            ParamType::Text => "param-type-text",
            ParamType::Integer => "param-type-integer",
            ParamType::Number => "param-type-number",
            ParamType::Length => "param-type-length",
            ParamType::Area => "param-type-area",
            ParamType::Volume => "param-type-volume",
            ParamType::Angle => "param-type-angle",
            ParamType::YesNo => "param-type-yes-no",
        }
    }

    /// Its values are numbers with a fractional part (a measure or a plain number).
    pub fn is_real(self) -> bool {
        matches!(self, ParamType::Number | ParamType::Length | ParamType::Area | ParamType::Volume | ParamType::Angle)
    }

    /// The value it holds when none is given: empty text, zero, no.
    pub fn default_value(self) -> ParamValue {
        match self {
            ParamType::Text => ParamValue::Text(String::new()),
            ParamType::Integer => ParamValue::Integer(0),
            ParamType::YesNo => ParamValue::Bool(false),
            _ => ParamValue::Number(0.0),
        }
    }
}

/// A parameter's value on an element or a type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ParamValue {
    Text(String),
    Integer(i64),
    /// A number in SI units (meters, square and cubic meters, degrees).
    Number(f64),
    Bool(bool),
}

impl ParamValue {
    /// The value fits a parameter of type `t`: of its kind, a finite number,
    /// a text not longer than [`MAX_TEXT`].
    pub fn fits(&self, t: ParamType) -> bool {
        match self {
            ParamValue::Text(s) => t == ParamType::Text && s.chars().count() <= MAX_TEXT,
            ParamValue::Integer(_) => t == ParamType::Integer,
            ParamValue::Number(v) => t.is_real() && v.is_finite(),
            ParamValue::Bool(_) => t == ParamType::YesNo,
        }
    }

    /// Its number, for sorting, totals and filters (yes is 1).
    pub fn number(&self) -> Option<f64> {
        match self {
            ParamValue::Text(_) => None,
            ParamValue::Integer(i) => Some(*i as f64),
            ParamValue::Number(v) => Some(*v),
            ParamValue::Bool(b) => Some(f64::from(u8::from(*b))),
        }
    }
}

/// Values of project parameters, by parameter.
pub type ParamValues = BTreeMap<ParameterId, ParamValue>;

/// A parameter the project adds to the elements of some categories, or to their types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectParameter {
    pub id: ParameterId,
    /// Persistent id: what files exchanged between projects match on.
    #[serde(default)]
    pub uid: Uid,
    /// Unique in the project (case ignored), not empty.
    pub name: String,
    #[serde(default)]
    pub kind: ParamType,
    /// The categories whose elements (or types) have it.
    #[serde(default)]
    pub categories: BTreeSet<Category>,
    /// One value per type (on the type) rather than per element.
    #[serde(default)]
    pub by_type: bool,
    /// The heading the properties show it under (empty: *Other*).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// The IFC property set it is exported in (empty: [`DEFAULT_PSET`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pset: String,
    /// What it is for, shown as a tooltip.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

impl ProjectParameter {
    /// Elements (or types, when `by_type`) of `category` have it.
    pub fn applies_to(&self, category: Category) -> bool {
        self.categories.contains(&category)
    }

    /// The IFC property set it goes to.
    pub fn pset_name(&self) -> &str {
        if self.pset.trim().is_empty() { DEFAULT_PSET } else { self.pset.trim() }
    }

    /// What is wrong with it on its own, if anything (the name's
    /// uniqueness is the project's to check).
    pub fn check(&self) -> Option<String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Some("the name is empty".into());
        }
        let long = |s: &str| s.chars().count() > MAX_NAME;
        if long(name) || long(&self.group) || long(&self.pset) {
            return Some(format!("names are at most {MAX_NAME} characters"));
        }
        if self.description.chars().count() > MAX_TEXT {
            return Some(format!("the description is at most {MAX_TEXT} characters"));
        }
        if self.categories.is_empty() {
            return Some("a parameter applies to at least one category".into());
        }
        None
    }
}

impl Project {
    /// The parameter with id `id`.
    pub fn parameter(&self, id: ParameterId) -> Option<&ProjectParameter> {
        self.parameters.iter().find(|p| p.id == id)
    }

    /// The parameter named `name` (case ignored, surrounding spaces too).
    pub fn parameter_named(&self, name: &str) -> Option<&ProjectParameter> {
        let name = name.trim();
        self.parameters.iter().find(|p| p.name.trim().eq_ignore_ascii_case(name))
    }

    /// The parameters elements (`by_type` false) or types (true) of `category` have.
    pub fn parameters_for(&self, category: Category, by_type: bool) -> impl Iterator<Item = &ProjectParameter> {
        self.parameters.iter().filter(move |p| p.by_type == by_type && p.applies_to(category))
    }

    /// The value of parameter `id` for element `e`: its own, or its type's
    /// for a type parameter; `None` when it has none (or the parameter
    /// does not apply to it).
    pub fn param_value<'a>(&'a self, e: &'a crate::Element, id: ParameterId) -> Option<&'a ParamValue> {
        let p = self.parameter(id)?;
        if !p.applies_to(e.category()) {
            return None;
        }
        if p.by_type { self.types.get(&e.type_id)?.info.params.get(&id) } else { e.params.get(&id) }
    }

    /// Bring the parameters and their values into a valid state: parameters
    /// with a bad or repeated name, no category or a repeated id dropped
    /// (keeping the first), the list bounded; values of parameters that are
    /// gone, that do not apply to the element or type, or that do not fit
    /// the parameter's type removed. Returns how many things it changed.
    pub(crate) fn repair_parameters(&mut self) -> usize {
        let mut repairs = 0;
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let before = self.parameters.len();
        self.parameters
            .retain(|p| p.check().is_none() && ids.insert(p.id) && names.insert(p.name.trim().to_lowercase()));
        self.parameters.truncate(MAX_PARAMETERS);
        repairs += before - self.parameters.len();
        for p in &mut self.parameters {
            if p.uid == Uid::default() {
                p.uid = Uid::generate();
                repairs += 1;
            }
        }
        let params: BTreeMap<ParameterId, ProjectParameter> =
            self.parameters.iter().map(|p| (p.id, p.clone())).collect();
        let keep = |values: &mut ParamValues, category: Category, by_type: bool| {
            let before = values.len();
            values.retain(|id, v| {
                params.get(id).is_some_and(|p| p.by_type == by_type && p.applies_to(category) && v.fits(p.kind))
            });
            before - values.len()
        };
        for e in self.elements.values_mut() {
            if !e.params.is_empty() {
                let category = e.category();
                repairs += keep(&mut e.params, category, false);
            }
        }
        for t in self.types.values_mut() {
            if !t.info.params.is_empty() {
                let category = t.category();
                repairs += keep(&mut t.info.params, category, true);
            }
        }
        // Schedules lose the fields of parameters that are gone or no longer apply to them.
        for v in self.views.values_mut() {
            if let crate::ViewKind::Schedule { category, def } = &mut v.kind {
                let category = *category;
                repairs += def.drop_parameters(|id| params.get(&id).is_some_and(|p| p.applies_to(category)));
            }
        }
        repairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crafted file: a parameter with no name, one repeated, and values
    /// of a parameter that is gone, of the wrong type, on a category the
    /// parameter does not apply to, and on the element for a type parameter.
    #[test]
    fn parameters_and_values_are_repaired() {
        let mut p = Project::from_template();
        let wall_param = ProjectParameter {
            id: ParameterId(9001),
            uid: Uid::default(),
            name: "Fire zone".into(),
            kind: ParamType::Text,
            categories: BTreeSet::from([Category::Wall]),
            by_type: false,
            group: String::new(),
            pset: String::new(),
            description: String::new(),
        };
        let type_param =
            ProjectParameter { id: ParameterId(9002), name: "Supplier".into(), by_type: true, ..wall_param.clone() };
        let nameless = ProjectParameter { id: ParameterId(9003), name: " ".into(), ..wall_param.clone() };
        let repeated = ProjectParameter { id: ParameterId(9004), name: "FIRE ZONE".into(), ..wall_param.clone() };
        p.parameters = vec![wall_param, type_param, nameless, repeated];
        let level = p.levels[0].id;
        let add = |p: &mut Project, category: Category, kind: crate::ElementKind| {
            let id = crate::ElementId(p.alloc_id());
            let type_id = p.default_type(category).unwrap();
            let e = crate::Element {
                id,
                level,
                type_id,
                mark: String::new(),
                comments: String::new(),
                kind,
                uid: Default::default(),
                phase_created: Default::default(),
                phase_demolished: None,
                design_option: None,
                paints: Vec::new(),
                side_finishes: Default::default(),
                plugin_data: Default::default(),
                params: Default::default(),
            };
            p.elements.insert(id, e);
            id
        };
        let wall = add(&mut p, Category::Wall, crate::ElementKind::Wall(crate::Wall::default()));
        let room = crate::Room {
            position: glam::DVec2::ZERO,
            number: "1".into(),
            name: "R".into(),
            height: 2.5,
            finishes: Default::default(),
            zone: None,
        };
        let door = add(&mut p, Category::Room, crate::ElementKind::Room(room));
        let e = p.elements.get_mut(&wall).unwrap();
        e.params.insert(ParameterId(9001), ParamValue::Text("A".into()));
        e.params.insert(ParameterId(9002), ParamValue::Text("on the element".into()));
        e.params.insert(ParameterId(7777), ParamValue::Text("gone".into()));
        p.elements.get_mut(&door).unwrap().params.insert(ParameterId(9001), ParamValue::Text("not a wall".into()));
        let wall_type = p.elements[&wall].type_id;
        p.types.get_mut(&wall_type).unwrap().info.params.insert(ParameterId(9002), ParamValue::Number(1.0));
        assert!(p.repair() > 0);
        assert_eq!(p.parameters.iter().map(|x| x.id.0).collect::<Vec<_>>(), vec![9001, 9002]);
        assert!(p.parameters.iter().all(|x| x.uid != Uid::default()));
        assert_eq!(p.elements[&wall].params, ParamValues::from([(ParameterId(9001), ParamValue::Text("A".into()))]));
        assert!(p.elements[&door].params.is_empty());
        assert!(p.types[&wall_type].info.params.is_empty());
        assert_eq!(p.param_value(&p.elements[&wall], ParameterId(9001)), Some(&ParamValue::Text("A".into())));
        assert_eq!(p.repair(), 0);
    }

    #[test]
    fn values_fit_their_type() {
        assert!(ParamValue::Number(2.5).fits(ParamType::Length));
        assert!(!ParamValue::Number(f64::NAN).fits(ParamType::Length));
        assert!(!ParamValue::Number(1.0).fits(ParamType::Integer));
        assert!(ParamValue::Bool(true).fits(ParamType::YesNo));
        assert!(!ParamValue::Text("x".repeat(MAX_TEXT + 1)).fits(ParamType::Text));
        for t in ParamType::ALL {
            assert!(t.default_value().fits(t));
            assert_eq!(ParamType::from_name(t.name()), Some(t));
        }
    }
}
