//! Room finishes catalogue: finish definitions with typed attributes and an
//! optional build-up, schemes, and the per-room surface assignments.
//!
//! Finish definitions and schemes live in the project settings; assignments
//! live on [`Room`](crate::Room) so copies, phases and deletion follow the
//! room. Nothing here creates geometry or changes room boundaries.

use crate::{ElementId, ElementKind, Project, Room, Uid};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use crate::ids::{BuildUpId, FinishId, FinishSchemeId};

/// Most finish definitions in a project.
pub const MAX_FINISHES: usize = 500;
/// Most finish schemes in a project.
pub const MAX_SCHEMES: usize = 200;
/// Most attributes on one finish.
pub const MAX_ATTRIBUTES: usize = 100;
/// Most layers in one build-up.
pub const MAX_LAYERS: usize = 50;
/// Longest surface slug, in characters.
pub const MAX_SURFACE_LEN: usize = 32;
/// Longest name, attribute name or short text, in characters.
pub const MAX_TEXT: usize = 200;
/// Longest description, note or source, in characters.
pub const MAX_DESCRIPTION: usize = 1000;
/// Largest layer thickness, metres.
pub const MAX_LAYER_THICKNESS: f64 = 1.0;

/// An open surface kind slug (`floor`, `wall`, `ceiling`, `base` or a
/// project-defined kind such as `worktop`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SurfaceKind(String);

impl SurfaceKind {
    pub const FLOOR: &'static str = "floor";
    pub const WALL: &'static str = "wall";
    pub const CEILING: &'static str = "ceiling";
    pub const BASE: &'static str = "base";
    /// The built-in surface kinds, in the order the interface lists them.
    pub const BUILTIN: [&'static str; 4] = [Self::FLOOR, Self::WALL, Self::CEILING, Self::BASE];

    /// Parse and validate a surface kind slug.
    pub fn parse(text: &str) -> Option<Self> {
        let slug = text.trim();
        if !valid_surface_slug(slug) {
            return None;
        }
        Some(Self(slug.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn floor() -> Self {
        Self(Self::FLOOR.to_string())
    }

    pub fn wall() -> Self {
        Self(Self::WALL.to_string())
    }

    pub fn ceiling() -> Self {
        Self(Self::CEILING.to_string())
    }

    pub fn base() -> Self {
        Self(Self::BASE.to_string())
    }

    /// Whether this is one of the four built-in surface kinds.
    pub fn is_builtin(&self) -> bool {
        Self::BUILTIN.contains(&self.0.as_str())
    }
}

impl fmt::Display for SurfaceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn valid_surface_slug(slug: &str) -> bool {
    let mut chars = slug.chars();
    let Some(first) = chars.next() else { return false };
    if !first.is_ascii_lowercase() || slug.chars().count() > MAX_SURFACE_LEN {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Unit of a finish's measured quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishUnit {
    SquareMetre,
    Metre,
    Each,
}

impl FinishUnit {
    pub const ALL: [FinishUnit; 3] = [Self::SquareMetre, Self::Metre, Self::Each];

    /// The unit a finish of `surface` is measured in: base finishes are
    /// measured by run length (stored in SI metres and shown in the project's
    /// length unit), area finishes by area.
    pub fn for_surface(surface: &SurfaceKind) -> FinishUnit {
        if surface.as_str() == SurfaceKind::BASE { FinishUnit::Metre } else { FinishUnit::SquareMetre }
    }

    /// Whether this unit measures `surface`: base finishes run by length,
    /// floor/wall/ceiling finishes by area (or each), custom surfaces any way.
    pub fn fits_surface(self, surface: &SurfaceKind) -> bool {
        match surface.as_str() {
            SurfaceKind::BASE => self == FinishUnit::Metre,
            SurfaceKind::FLOOR | SurfaceKind::WALL | SurfaceKind::CEILING => self != FinishUnit::Metre,
            _ => true,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::SquareMetre => "square_metre",
            Self::Metre => "metre",
            Self::Each => "each",
        }
    }
}

/// A typed attribute value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FinishValue {
    Text {
        value: String,
    },
    Number {
        value: f64,
        #[serde(default)]
        unit: String,
    },
    Bool {
        value: bool,
    },
    Choice {
        value: String,
    },
}

/// One typed attribute of a finish definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishAttribute {
    pub name: String,
    pub definition: String,
    pub source: String,
    pub value: FinishValue,
    pub allowed: Vec<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Default for FinishAttribute {
    fn default() -> Self {
        Self {
            name: String::new(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Text { value: String::new() },
            allowed: Vec::new(),
            min: None,
            max: None,
        }
    }
}

impl FinishAttribute {
    /// Check the attribute's fields and its value against its declared type,
    /// allowed values and bounds.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("the attribute name is empty".into());
        }
        if self.name.chars().count() > MAX_TEXT {
            return Err(format!("the attribute name is longer than {MAX_TEXT} characters"));
        }
        if self.definition.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the attribute definition is longer than {MAX_DESCRIPTION} characters"));
        }
        if self.source.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the attribute source is longer than {MAX_DESCRIPTION} characters"));
        }
        match &self.value {
            FinishValue::Text { value } => {
                if value.chars().count() > MAX_DESCRIPTION {
                    return Err(format!("the attribute value is longer than {MAX_DESCRIPTION} characters"));
                }
                if !self.allowed.is_empty() || self.min.is_some() || self.max.is_some() {
                    return Err("text attributes take no allowed values or range".into());
                }
            }
            FinishValue::Bool { .. } => {
                if !self.allowed.is_empty() || self.min.is_some() || self.max.is_some() {
                    return Err("boolean attributes take no allowed values or range".into());
                }
            }
            FinishValue::Number { value, unit } => {
                if !value.is_finite() {
                    return Err("the attribute number is not finite".into());
                }
                if unit.chars().count() > 32 {
                    return Err("the attribute unit is too long".into());
                }
                if !self.allowed.is_empty() {
                    return Err("number attributes take no allowed values".into());
                }
                if self.min.is_some_and(|v| !v.is_finite()) || self.max.is_some_and(|v| !v.is_finite()) {
                    return Err("the attribute range is not finite".into());
                }
                if let (Some(min), Some(max)) = (self.min, self.max)
                    && min > max
                {
                    return Err("the attribute minimum is greater than its maximum".into());
                }
                if self.min.is_some_and(|min| *value < min) || self.max.is_some_and(|max| *value > max) {
                    return Err("the attribute value is outside its range".into());
                }
            }
            FinishValue::Choice { value } => {
                if self.allowed.is_empty() {
                    return Err("choice attributes need allowed values".into());
                }
                if self.allowed.len() > MAX_ATTRIBUTES {
                    return Err(format!("a choice attribute has at most {MAX_ATTRIBUTES} allowed values"));
                }
                if self.allowed.iter().any(|a| a.trim().is_empty() || a.chars().count() > MAX_TEXT) {
                    return Err("a choice allowed value is empty or too long".into());
                }
                if self.min.is_some() || self.max.is_some() {
                    return Err("choice attributes take no range".into());
                }
                if !self.allowed.iter().any(|a| a == value) {
                    return Err(format!("the value '{value}' is not one of the allowed choices"));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn repair(&mut self) -> usize {
        let mut repairs = 0;
        let trimmed = self.name.trim().to_string();
        let changed = trimmed != self.name;
        self.name = trimmed;
        repairs += usize::from(changed);
        repairs += truncate_text(&mut self.name, MAX_TEXT);
        repairs += truncate_text(&mut self.definition, MAX_DESCRIPTION);
        repairs += truncate_text(&mut self.source, MAX_DESCRIPTION);
        let before = self.allowed.len();
        self.allowed.retain(|a| !a.trim().is_empty() && a.chars().count() <= MAX_TEXT);
        repairs += before - self.allowed.len();
        let before = self.allowed.len();
        self.allowed.truncate(MAX_ATTRIBUTES);
        repairs += before - self.allowed.len();
        let clear_allowed = |allowed: &mut Vec<String>, repairs: &mut usize| {
            if !allowed.is_empty() {
                allowed.clear();
                *repairs += 1;
            }
        };
        match &mut self.value {
            FinishValue::Text { value } => {
                repairs += truncate_text(value, MAX_DESCRIPTION);
                clear_allowed(&mut self.allowed, &mut repairs);
                if self.min.take().is_some() {
                    repairs += 1;
                }
                if self.max.take().is_some() {
                    repairs += 1;
                }
            }
            FinishValue::Bool { .. } => {
                clear_allowed(&mut self.allowed, &mut repairs);
                if self.min.take().is_some() {
                    repairs += 1;
                }
                if self.max.take().is_some() {
                    repairs += 1;
                }
            }
            FinishValue::Number { value, unit } => {
                repairs += truncate_text(unit, 32);
                clear_allowed(&mut self.allowed, &mut repairs);
                if self.min.is_some_and(|v| !v.is_finite()) {
                    self.min = None;
                    repairs += 1;
                }
                if self.max.is_some_and(|v| !v.is_finite()) {
                    self.max = None;
                    repairs += 1;
                }
                if !value.is_finite() {
                    *value = 0.0;
                    repairs += 1;
                }
                if let (Some(a), Some(b)) = (self.min, self.max)
                    && a > b
                {
                    self.max = Some(a);
                    repairs += 1;
                }
                if let Some(lo) = self.min
                    && *value < lo
                {
                    *value = lo;
                    repairs += 1;
                }
                if let Some(hi) = self.max
                    && *value > hi
                {
                    *value = hi;
                    repairs += 1;
                }
            }
            FinishValue::Choice { value } => {
                if self.min.take().is_some() {
                    repairs += 1;
                }
                if self.max.take().is_some() {
                    repairs += 1;
                }
                if !self.allowed.is_empty()
                    && !self.allowed.iter().any(|a| a == value)
                    && let Some(first) = self.allowed.first()
                {
                    *value = first.clone();
                    repairs += 1;
                }
            }
        }
        repairs
    }
}

/// Role of a layer in a finish build-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishLayerRole {
    Substrate,
    Levelling,
    Screed,
    Waterproofing,
    Insulation,
    Adhesive,
    Board,
    Plaster,
    Finish,
    Paint,
    Sealant,
    Frame,
    #[default]
    Other,
}

impl FinishLayerRole {
    pub const ALL: [FinishLayerRole; 13] = [
        Self::Substrate,
        Self::Levelling,
        Self::Screed,
        Self::Waterproofing,
        Self::Insulation,
        Self::Adhesive,
        Self::Board,
        Self::Plaster,
        Self::Finish,
        Self::Paint,
        Self::Sealant,
        Self::Frame,
        Self::Other,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Substrate => "substrate",
            Self::Levelling => "levelling",
            Self::Screed => "screed",
            Self::Waterproofing => "waterproofing",
            Self::Insulation => "insulation",
            Self::Adhesive => "adhesive",
            Self::Board => "board",
            Self::Plaster => "plaster",
            Self::Finish => "finish",
            Self::Paint => "paint",
            Self::Sealant => "sealant",
            Self::Frame => "frame",
            Self::Other => "other",
        }
    }
}

/// One material layer of a finish build-up, substrate first.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishLayer {
    pub name: String,
    pub role: FinishLayerRole,
    pub thickness: Option<f64>,
    /// Name of a project material, like a compound type's `Layer.material`;
    /// empty for a layer that has no material of its own.
    #[serde(default)]
    pub material: String,
    #[serde(default)]
    pub note: String,
}

impl FinishLayer {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("the layer name is empty".into());
        }
        if self.name.chars().count() > MAX_TEXT {
            return Err(format!("the layer name is longer than {MAX_TEXT} characters"));
        }
        if self.material.chars().count() > MAX_TEXT {
            return Err(format!("the layer material is longer than {MAX_TEXT} characters"));
        }
        if self.note.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the layer note is longer than {MAX_DESCRIPTION} characters"));
        }
        if let Some(t) = self.thickness
            && !(t.is_finite() && t > 0.0 && t <= MAX_LAYER_THICKNESS)
        {
            return Err(format!("the layer thickness must be greater than 0 and at most {MAX_LAYER_THICKNESS} m"));
        }
        Ok(())
    }

    pub(crate) fn repair(&mut self) -> usize {
        let mut repairs = 0;
        repairs += trim_text(&mut self.name);
        repairs += trim_text(&mut self.material);
        repairs += truncate_text(&mut self.name, MAX_TEXT);
        repairs += truncate_text(&mut self.material, MAX_TEXT);
        repairs += truncate_text(&mut self.note, MAX_DESCRIPTION);
        if let Some(t) = self.thickness
            && !(t.is_finite() && t > 0.0 && t <= MAX_LAYER_THICKNESS)
        {
            self.thickness = if t.is_finite() && t > MAX_LAYER_THICKNESS { Some(MAX_LAYER_THICKNESS) } else { None };
            repairs += 1;
        }
        repairs
    }
}

/// A finish's embedded build-up: ordered layers, substrate first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishBuildUp {
    pub id: BuildUpId,
    #[serde(default)]
    pub uid: Uid,
    #[serde(default)]
    pub layers: Vec<FinishLayer>,
}

impl FinishBuildUp {
    pub fn validate(&self) -> Result<(), String> {
        if self.layers.is_empty() {
            return Err("a build-up needs at least one layer".into());
        }
        if self.layers.len() > MAX_LAYERS {
            return Err(format!("a build-up has at most {MAX_LAYERS} layers"));
        }
        for layer in &self.layers {
            layer.validate()?;
        }
        Ok(())
    }
}

/// How floor and ceiling finish areas are measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaBasis {
    /// The room's boundary polygon (inner faces of the bounding walls).
    #[default]
    Net,
    /// The boundary expanded half the bounding wall's thickness along each
    /// wall-backed edge (separator edges unchanged): a gross-facing basis.
    Gross,
}

impl AreaBasis {
    pub const ALL: [AreaBasis; 2] = [AreaBasis::Net, AreaBasis::Gross];

    pub fn code(self) -> &'static str {
        match self {
            Self::Net => "net",
            Self::Gross => "gross",
        }
    }
}

/// The project's room-finish measurement convention: how derived quantities
/// are measured. Stored as project settings; assignments never store
/// quantities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishMeasurement {
    /// Floor and ceiling plan area basis.
    pub area_basis: AreaBasis,
    /// Openings with an area at or below this many square metres are not
    /// deducted from wall areas (`0`: deduct every opening). Floor-level
    /// doors interrupt the base whatever their size.
    pub opening_threshold: f64,
    /// Deduct qualifying openings hosted on bounding walls from wall areas.
    pub deduct_openings_from_walls: bool,
    /// Deduct qualifying floor-level door openings from base/skirting runs.
    pub deduct_doors_from_base: bool,
}

impl Default for FinishMeasurement {
    fn default() -> Self {
        Self {
            area_basis: AreaBasis::Net,
            opening_threshold: 0.0,
            deduct_openings_from_walls: true,
            deduct_doors_from_base: true,
        }
    }
}

impl FinishMeasurement {
    /// Whether every field is at its default value.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Check the convention's numbers and limits.
    pub fn validate(&self) -> Result<(), String> {
        if !(self.opening_threshold.is_finite() && (0.0..=100.0).contains(&self.opening_threshold)) {
            return Err("the opening threshold is out of range".into());
        }
        Ok(())
    }

    pub(crate) fn repair(&mut self) -> usize {
        let mut repairs = 0;
        let default = Self::default();
        if !(self.opening_threshold.is_finite() && (0.0..=100.0).contains(&self.opening_threshold)) {
            self.opening_threshold = if self.opening_threshold.is_finite() {
                self.opening_threshold.clamp(0.0, 100.0)
            } else {
                default.opening_threshold
            };
            repairs += 1;
        }
        repairs
    }
}

/// A finish definition of the project catalogue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishDef {
    pub id: FinishId,
    #[serde(default)]
    pub uid: Uid,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub surface: SurfaceKind,
    pub unit: FinishUnit,
    /// The project material that represents the finish product, by name;
    /// its class, appearance finish and identity fields are the finish's
    /// material data. `None` for a finish designated by its build-up alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[serde(default)]
    pub attributes: Vec<FinishAttribute>,
    #[serde(default)]
    pub build_up: Option<FinishBuildUp>,
}

impl FinishDef {
    /// Validate the definition's own fields (not uniqueness or references).
    pub fn validate(&self) -> Result<(), String> {
        if surface_slug_invalid(&self.surface) {
            return Err(format!("the surface kind '{}' is not a valid slug", self.surface));
        }
        if !self.unit.fits_surface(&self.surface) {
            return Err("the unit does not fit the finish surface".into());
        }
        if self.name.trim().is_empty() {
            return Err("the finish name is empty".into());
        }
        if self.name.chars().count() > MAX_TEXT {
            return Err(format!("the finish name is longer than {MAX_TEXT} characters"));
        }
        if self.description.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the finish description is longer than {MAX_DESCRIPTION} characters"));
        }
        if let Some(name) = &self.material {
            if name.trim().is_empty() {
                return Err("the finish material name is empty".into());
            }
            if name.chars().count() > MAX_TEXT {
                return Err(format!("the finish material name is longer than {MAX_TEXT} characters"));
            }
        }
        if self.attributes.len() > MAX_ATTRIBUTES {
            return Err(format!("a finish has at most {MAX_ATTRIBUTES} attributes"));
        }
        let mut names = BTreeSet::new();
        for a in &self.attributes {
            a.validate()?;
            let key = a.name.trim().to_lowercase();
            if !names.insert(key) {
                return Err(format!("the attribute name '{}' is repeated", a.name.trim()));
            }
        }
        if let Some(b) = &self.build_up {
            b.validate()?;
        }
        Ok(())
    }

    /// Validate the definition and its material references against `project`.
    pub fn validate_against(&self, project: &Project) -> Result<(), String> {
        self.validate()?;
        if let Some(name) = &self.material
            && project.material(name.trim()).is_none()
        {
            return Err(format!("the project has no material '{name}'"));
        }
        if let Some(b) = &self.build_up {
            for layer in &b.layers {
                let name = layer.material.trim();
                if !name.is_empty() && project.material(name).is_none() {
                    return Err(format!("the project has no material '{name}' for the layer '{}'", layer.name));
                }
            }
        }
        Ok(())
    }

    /// Point every reference to the project material `old` at `new`.
    pub(crate) fn rename_material(&mut self, old: &str, new: &str) {
        let layers = self.build_up.iter_mut().flat_map(|b| &mut b.layers).map(|l| &mut l.material);
        for name in self.material.iter_mut().chain(layers).filter(|n| *n == old) {
            *name = new.to_string();
        }
    }

    /// Clear material references that no longer name a project material;
    /// returns how many were cleared.
    pub(crate) fn repair_material_refs(&mut self, materials: &BTreeSet<String>) -> usize {
        let mut repairs = 0;
        if let Some(name) = &self.material {
            let name = name.trim();
            if name.is_empty() || !materials.contains(name) {
                self.material = None;
                repairs += 1;
            }
        }
        if let Some(b) = &mut self.build_up {
            for layer in &mut b.layers {
                let name = layer.material.trim();
                if !name.is_empty() && !materials.contains(name) {
                    layer.material.clear();
                    repairs += 1;
                }
            }
        }
        repairs
    }

    pub(crate) fn repair(&mut self) -> usize {
        let mut repairs = 0;
        if self.uid.is_nil() {
            self.uid = Uid::generate();
            repairs += 1;
        }
        if !self.unit.fits_surface(&self.surface) {
            self.unit = FinishUnit::for_surface(&self.surface);
            repairs += 1;
        }
        repairs += trim_text(&mut self.name);
        repairs += truncate_text(&mut self.name, MAX_TEXT);
        repairs += truncate_text(&mut self.description, MAX_DESCRIPTION);
        if let Some(name) = &mut self.material {
            repairs += trim_text(name);
            repairs += truncate_text(name, MAX_TEXT);
            if name.is_empty() {
                self.material = None;
                repairs += 1;
            }
        }
        let before = self.attributes.len();
        self.attributes.truncate(MAX_ATTRIBUTES);
        repairs += before - self.attributes.len();
        for a in &mut self.attributes {
            repairs += a.repair();
        }
        let mut seen = BTreeSet::new();
        let before = self.attributes.len();
        self.attributes.retain(|a| {
            if a.name.trim().is_empty() || a.validate().is_err() {
                return false;
            }
            seen.insert(a.name.trim().to_lowercase())
        });
        repairs += before - self.attributes.len();
        if let Some(b) = &mut self.build_up {
            let before = b.layers.len();
            b.layers.truncate(MAX_LAYERS);
            repairs += before - b.layers.len();
            for layer in &mut b.layers {
                repairs += layer.repair();
            }
            let before = b.layers.len();
            b.layers.retain(|l| !l.name.trim().is_empty());
            repairs += before - b.layers.len();
            if b.layers.is_empty() {
                self.build_up = None;
                repairs += 1;
            }
        }
        repairs
    }
}

/// A finish scheme: named finishes per surface kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishScheme {
    pub id: FinishSchemeId,
    #[serde(default)]
    pub uid: Uid,
    pub name: String,
    #[serde(default)]
    pub surfaces: BTreeMap<SurfaceKind, FinishId>,
}

impl FinishScheme {
    /// Validate own fields and entries against the project's finishes.
    pub fn validate(&self, project: &Project) -> Result<(), String> {
        self.validate_against(&project.finish_types)
    }

    fn validate_against(&self, finishes: &BTreeMap<FinishId, FinishDef>) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("the scheme name is empty".into());
        }
        if self.name.chars().count() > MAX_TEXT {
            return Err(format!("the scheme name is longer than {MAX_TEXT} characters"));
        }
        if self.surfaces.is_empty() {
            return Err("a scheme needs at least one surface".into());
        }
        for (surface, finish) in &self.surfaces {
            if surface_slug_invalid(surface) {
                return Err(format!("the surface kind '{surface}' is not a valid slug"));
            }
            let Some(def) = finishes.get(finish) else {
                return Err(format!("the scheme refers to the missing finish {}", finish.0));
            };
            if def.surface != *surface {
                return Err(format!("the finish '{}' is for surface '{}', not '{}'", def.name, def.surface, surface));
            }
        }
        Ok(())
    }

    pub(crate) fn repair(&mut self, finishes: &BTreeMap<FinishId, FinishDef>) -> usize {
        let mut repairs = 0;
        if self.uid.is_nil() {
            self.uid = Uid::generate();
            repairs += 1;
        }
        repairs += trim_text(&mut self.name);
        repairs += truncate_text(&mut self.name, MAX_TEXT);
        let before = self.surfaces.len();
        self.surfaces.retain(|surface, finish| {
            surface_slug_ok(surface) && finishes.get(finish).is_some_and(|d| d.surface == *surface)
        });
        repairs += before - self.surfaces.len();
        repairs
    }
}

/// One room's finish assignments: an optional scheme the room follows and
/// per-surface overrides (or direct assignments when no scheme is set).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RoomFinishes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<FinishSchemeId>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub surfaces: BTreeMap<SurfaceKind, FinishId>,
}

impl RoomFinishes {
    pub fn is_empty(&self) -> bool {
        self.scheme.is_none() && self.surfaces.is_empty()
    }

    /// The finish resolved for `surface`, and where it comes from.
    pub fn resolved(&self, project: &Project, surface: &SurfaceKind) -> Option<(FinishId, FinishSource)> {
        if let Some(f) = self.surfaces.get(surface) {
            let source = if self.scheme.is_some() { FinishSource::Override } else { FinishSource::Assigned };
            if project.finish_by_id(*f).is_some() {
                return Some((*f, source));
            }
        }
        let scheme = self.scheme.and_then(|p| project.finish_scheme_by_id(p))?;
        let finish = *scheme.surfaces.get(surface)?;
        project.finish_by_id(finish).is_some().then_some((finish, FinishSource::Scheme))
    }

    /// Every surface kind this room has an answer for: scheme surfaces plus
    /// direct assignments/overrides.
    pub fn surfaces_used(&self, project: &Project) -> BTreeSet<SurfaceKind> {
        let mut out: BTreeSet<SurfaceKind> = self.surfaces.keys().cloned().collect();
        if let Some(scheme) = self.scheme.and_then(|p| project.finish_scheme_by_id(p)) {
            out.extend(scheme.surfaces.keys().cloned());
        }
        out
    }

    pub(crate) fn repair(
        &mut self,
        finishes: &BTreeMap<FinishId, FinishDef>,
        schemes: &BTreeMap<FinishSchemeId, FinishScheme>,
    ) -> usize {
        let mut repairs = 0;
        if let Some(p) = self.scheme
            && !schemes.contains_key(&p)
        {
            self.scheme = None;
            repairs += 1;
        }
        let before = self.surfaces.len();
        self.surfaces.retain(|surface, finish| {
            surface_slug_ok(surface) && finishes.get(finish).is_some_and(|d| d.surface == *surface)
        });
        repairs += before - self.surfaces.len();
        repairs
    }
}

/// Where a room surface's resolved finish comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishSource {
    Scheme,
    Override,
    Assigned,
}

impl FinishSource {
    pub fn code(self) -> &'static str {
        match self {
            Self::Scheme => "scheme",
            Self::Override => "override",
            Self::Assigned => "assigned",
        }
    }
}

/// Which rooms, schemes, columns and beams directly refer to a finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishUsers {
    pub rooms: Vec<ElementId>,
    pub schemes: Vec<FinishSchemeId>,
    /// Columns and beams with it on a side (see [`crate::member_finish`]).
    pub members: Vec<ElementId>,
}

impl FinishUsers {
    pub fn is_empty(&self) -> bool {
        self.rooms.is_empty() && self.schemes.is_empty() && self.members.is_empty()
    }
}

fn surface_slug_ok(kind: &SurfaceKind) -> bool {
    valid_surface_slug(kind.as_str())
}

fn surface_slug_invalid(kind: &SurfaceKind) -> bool {
    !surface_slug_ok(kind)
}

/// A name not yet in `taken` (case-insensitive), adding ` 2`, ` 3`… and
/// keeping within [`MAX_TEXT`] when it repeats.
fn unique_name(base: &str, taken: &mut BTreeSet<String>) -> String {
    let base = base.trim();
    if taken.insert(base.to_lowercase()) {
        return base.to_string();
    }
    // With `taken.len()` names in the set, one of the next `taken.len() + 1`
    // numeric suffixes is free (all candidates differ in their suffix).
    let candidates = u64::try_from(taken.len()).unwrap_or(u64::MAX).saturating_add(1);
    let mut candidate = base.to_string();
    for n in 2..=candidates.saturating_add(1) {
        let suffix = format!(" {n}");
        let keep = MAX_TEXT.saturating_sub(suffix.chars().count());
        let stem: String = base.chars().take(keep).collect();
        candidate = format!("{stem}{suffix}");
        if taken.insert(candidate.to_lowercase()) {
            return candidate;
        }
    }
    candidate
}

/// Name a record whose name is blank by its id, so it is kept with
/// everything that refers to it; returns the repairs made.
fn name_blank(name: &mut String, id: u64) -> usize {
    if !name.trim().is_empty() {
        return 0;
    }
    *name = id.to_string();
    1
}

fn trim_text(text: &mut String) -> usize {
    let trimmed = text.trim();
    if trimmed.len() == text.len() {
        return 0;
    }
    *text = trimmed.to_string();
    1
}

fn truncate_text(text: &mut String, max: usize) -> usize {
    match text.char_indices().nth(max) {
        Some((end, _)) => {
            text.truncate(end);
            1
        }
        None => 0,
    }
}

impl Project {
    pub fn finish_by_id(&self, id: FinishId) -> Option<&FinishDef> {
        self.finish_types.get(&id)
    }

    pub fn finish_scheme_by_id(&self, id: FinishSchemeId) -> Option<&FinishScheme> {
        self.finish_schemes.get(&id)
    }

    /// Rooms, schemes, columns and beams that directly use finish `id`.
    pub fn finish_users(&self, id: FinishId) -> FinishUsers {
        let mut rooms: Vec<ElementId> = self
            .elements
            .values()
            .filter(|e| matches!(&e.kind, ElementKind::Room(r) if r.finishes.surfaces.values().any(|f| *f == id)))
            .map(|e| e.id)
            .collect();
        rooms.sort();
        let mut schemes: Vec<FinishSchemeId> =
            self.finish_schemes.values().filter(|p| p.surfaces.values().any(|f| *f == id)).map(|p| p.id).collect();
        schemes.sort();
        FinishUsers { rooms, schemes, members: self.finish_members(id) }
    }

    /// Rooms that follow scheme `id`.
    pub fn finish_scheme_rooms(&self, id: FinishSchemeId) -> Vec<ElementId> {
        let mut rooms: Vec<ElementId> = self
            .elements
            .values()
            .filter(|e| matches!(&e.kind, ElementKind::Room(r) if r.finishes.scheme == Some(id)))
            .map(|e| e.id)
            .collect();
        rooms.sort();
        rooms
    }

    /// Resolve a room's finish for `surface`.
    pub fn room_finish(&self, room: &Room, surface: &SurfaceKind) -> Option<(FinishId, FinishSource)> {
        room.finishes.resolved(self, surface)
    }

    /// Finishes whose main material or a build-up layer uses project material `name`.
    pub fn finish_material_users(&self, name: &str) -> Vec<FinishId> {
        self.finish_types
            .values()
            .filter(|d| {
                d.material.as_deref() == Some(name)
                    || d.build_up.as_ref().is_some_and(|b| b.layers.iter().any(|l| l.material == name))
            })
            .map(|d| d.id)
            .collect()
    }

    /// A finish name not yet used in the project (case-insensitive): `base`,
    /// else `base 2`, `base 3`… within [`MAX_TEXT`].
    pub fn free_finish_name(&self, base: &str) -> String {
        let mut taken: BTreeSet<String> = self.finish_types.values().map(|f| f.name.to_lowercase()).collect();
        unique_name(base, &mut taken)
    }

    /// A finish scheme name not yet used in the project (case-insensitive).
    pub fn free_finish_scheme_name(&self, base: &str) -> String {
        let mut taken: BTreeSet<String> = self.finish_schemes.values().map(|f| f.name.to_lowercase()).collect();
        unique_name(base, &mut taken)
    }
}

/// Repair finish catalogue, schemes, room assignments and surface list of a
/// loaded project (see [`Project::repair`]). Returns the repairs made.
pub(crate) fn repair_finishes(project: &mut Project) -> usize {
    let mut repairs = project.finish_measurement.repair();
    // Surface kinds: keep valid slugs only.
    let before = project.finish_surfaces.len();
    project.finish_surfaces.retain(surface_slug_ok);
    repairs += before - project.finish_surfaces.len();

    // Definitions: valid fields and limits; material references must name
    // project materials. Names are made unique below instead of dropping
    // records, so old rooms and schemes keep their finishes.
    let material_names: BTreeSet<String> = project.materials.iter().map(|m| m.name.clone()).collect();
    let mut material_fixes = 0usize;
    let before = project.finish_types.len();
    project.finish_types.retain(|id, def| {
        def.id = *id;
        repairs += def.repair();
        repairs += name_blank(&mut def.name, id.0);
        material_fixes += def.repair_material_refs(&material_names);
        def.validate().is_ok()
    });
    repairs += before - project.finish_types.len() + material_fixes;
    if project.finish_types.len() > MAX_FINISHES {
        let excess: Vec<FinishId> = project.finish_types.keys().skip(MAX_FINISHES).copied().collect();
        for id in excess {
            project.finish_types.remove(&id);
            repairs += 1;
        }
    }
    let ids: Vec<FinishId> = project.finish_types.keys().copied().collect();
    for id in ids {
        if let Some(def) = project.finish_types.get_mut(&id) {
            repairs += def.repair();
        }
    }
    let mut seen_names = BTreeSet::new();
    for id in project.finish_types.keys().copied().collect::<Vec<_>>() {
        if let Some(def) = project.finish_types.get_mut(&id) {
            let unique = unique_name(&def.name, &mut seen_names);
            if unique != def.name {
                def.name = unique;
                repairs += 1;
            }
        }
    }
    // Ensure build-up identities exist and are unique after repair.
    let mut seen_builds = BTreeSet::new();
    let mut fix_builds: Vec<(FinishId, Option<BuildUpId>)> = Vec::new();
    for (id, def) in &project.finish_types {
        if let Some(b) = &def.build_up
            && (b.id.0 == 0 || !seen_builds.insert(b.id))
        {
            fix_builds.push((*id, Some(b.id)));
        } else if let Some(b) = &def.build_up {
            seen_builds.insert(b.id);
        }
    }
    for (id, _) in fix_builds {
        let fresh = BuildUpId(project.alloc_id());
        if let Some(def) = project.finish_types.get_mut(&id)
            && let Some(b) = &mut def.build_up
        {
            b.id = fresh;
            if b.uid.is_nil() {
                b.uid = Uid::generate();
            }
            repairs += 1;
        }
    }
    for def in project.finish_types.values_mut() {
        if let Some(b) = &mut def.build_up
            && b.uid.is_nil()
        {
            b.uid = Uid::generate();
            repairs += 1;
        }
    }
    // Schemes: repair fixable fields and drop dangling entries first; only
    // schemes that remain invalid/empty are removed. Duplicate names are made
    // unique below.
    let finishes = project.finish_types.clone();
    let schemes = &mut project.finish_schemes;
    let mut invalid = Vec::new();
    for (id, scheme) in schemes.iter_mut() {
        scheme.id = *id;
        repairs += scheme.repair(&finishes);
        repairs += name_blank(&mut scheme.name, id.0);
        if scheme.validate_against(&finishes).is_err() {
            invalid.push(*id);
        }
    }
    for id in invalid {
        schemes.remove(&id);
        repairs += 1;
    }
    if schemes.len() > MAX_SCHEMES {
        let excess: Vec<FinishSchemeId> = schemes.keys().skip(MAX_SCHEMES).copied().collect();
        for id in excess {
            schemes.remove(&id);
            repairs += 1;
        }
    }
    let mut seen_scheme_names = BTreeSet::new();
    for id in schemes.keys().copied().collect::<Vec<_>>() {
        if let Some(scheme) = schemes.get_mut(&id) {
            let unique = unique_name(&scheme.name, &mut seen_scheme_names);
            if unique != scheme.name {
                scheme.name = unique;
                repairs += 1;
            }
        }
    }
    let schemes = project.finish_schemes.clone();
    // Room assignments and custom surface registry.
    let mut custom_used: Vec<SurfaceKind> = Vec::new();
    let finished_rooms: Vec<ElementId> = project
        .elements
        .values()
        .filter(|e| matches!(&e.kind, ElementKind::Room(r) if !r.finishes.is_empty()))
        .map(|e| e.id)
        .collect();
    for id in finished_rooms {
        let Some(ElementKind::Room(room)) = project.elements.get_mut(&id).map(|e| &mut e.kind) else { continue };
        repairs += room.finishes.repair(&finishes, &schemes);
        custom_used.extend(room.finishes.surfaces.keys().filter(|s| !s.is_builtin()).cloned());
        if let Some(scheme) = room.finishes.scheme.and_then(|p| schemes.get(&p)) {
            custom_used.extend(scheme.surfaces.keys().filter(|s| !s.is_builtin()).cloned());
        }
    }
    for s in custom_used {
        if project.finish_surfaces.insert(s) {
            repairs += 1;
        }
    }
    // Custom surface kinds used by finishes.
    let surfaces: Vec<SurfaceKind> = project
        .finish_types
        .values()
        .filter(|d| !d.surface.is_builtin())
        .map(|d| d.surface.clone())
        .chain(project.finish_schemes.values().flat_map(|p| p.surfaces.keys().cloned()))
        .filter(|s| !s.is_builtin())
        .collect();
    for s in surfaces {
        if project.finish_surfaces.insert(s) {
            repairs += 1;
        }
    }
    repairs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(name: &str, surface: &str) -> FinishDef {
        FinishDef {
            id: FinishId(1),
            uid: Uid::generate(),
            name: name.into(),
            description: String::new(),
            surface: SurfaceKind::parse(surface).unwrap_or_else(SurfaceKind::floor),
            unit: FinishUnit::SquareMetre,
            material: None,
            attributes: Vec::new(),
            build_up: None,
        }
    }

    #[test]
    fn surface_kinds_validate_slugs() {
        assert_eq!(SurfaceKind::parse(" floor ").map(|s| s.as_str().to_string()), Some("floor".into()));
        assert!(SurfaceKind::parse("Worktop").is_none());
        assert!(SurfaceKind::parse("2nd").is_none());
        assert!(SurfaceKind::parse("").is_none());
        assert!(SurfaceKind::parse("wet-area").is_some());
        assert!(SurfaceKind::floor().is_builtin());
        assert!(!SurfaceKind::parse("worktop").unwrap_or_else(SurfaceKind::floor).is_builtin());
    }

    #[test]
    fn attributes_validate_types_allowed_and_range() {
        let mut a = FinishAttribute {
            name: "slip".into(),
            definition: "slip rating".into(),
            source: "catalogue".into(),
            value: FinishValue::Choice { value: "R9".into() },
            allowed: vec!["R9".into(), "R10".into()],
            min: None,
            max: None,
        };
        assert!(a.validate().is_ok());
        a.value = FinishValue::Choice { value: "R11".into() };
        assert!(a.validate().is_err());
        let mut b = FinishAttribute {
            name: "thickness".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Number { value: 8.0, unit: "mm".into() },
            allowed: Vec::new(),
            min: Some(1.0),
            max: Some(10.0),
        };
        assert!(b.validate().is_ok());
        b.value = FinishValue::Number { value: 12.0, unit: "mm".into() };
        assert!(b.validate().is_err());
        b.min = Some(20.0);
        b.value = FinishValue::Number { value: 25.0, unit: "mm".into() };
        assert!(b.validate().is_err());
        let text = FinishAttribute {
            name: "colour".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Text { value: "white".into() },
            allowed: vec!["white".into()],
            min: None,
            max: None,
        };
        assert!(text.validate().is_err());
    }

    #[test]
    fn choice_allowed_values_respect_the_cap_and_repair_counts_truncation() {
        let choice = |allowed_len: usize, value: String| FinishAttribute {
            name: "finish".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Choice { value },
            allowed: (0..allowed_len).map(|i| format!("v{i}")).collect(),
            min: None,
            max: None,
        };
        let mut at_cap = choice(MAX_ATTRIBUTES, format!("v{}", MAX_ATTRIBUTES - 1));
        assert!(at_cap.validate().is_ok());
        assert_eq!(at_cap.repair(), 0);

        let mut too_many = choice(MAX_ATTRIBUTES + 1, format!("v{}", MAX_ATTRIBUTES - 1));
        let err = too_many.validate().unwrap_err();
        assert!(err.contains("at most"), "{err}");
        assert_eq!(too_many.repair(), 1);
        assert_eq!(too_many.allowed.len(), MAX_ATTRIBUTES);
        assert!(too_many.validate().is_ok());
        assert_eq!(too_many.value, FinishValue::Choice { value: format!("v{}", MAX_ATTRIBUTES - 1) });
        assert_eq!(too_many.repair(), 0);

        let mut dropped_value = choice(MAX_ATTRIBUTES + 1, format!("v{}", MAX_ATTRIBUTES));
        assert_eq!(dropped_value.repair(), 2);
        assert_eq!(dropped_value.allowed.len(), MAX_ATTRIBUTES);
        assert_eq!(dropped_value.value, FinishValue::Choice { value: "v0".into() });
        assert!(dropped_value.validate().is_ok());
        assert_eq!(dropped_value.repair(), 0);
    }

    #[test]
    fn attribute_repair_clears_fields_outside_the_value_type() {
        let mut text = FinishAttribute {
            name: "colour".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Text { value: "white".into() },
            allowed: vec!["white".into()],
            min: Some(0.0),
            max: Some(1.0),
        };
        assert!(text.validate().is_err());
        assert_eq!(text.repair(), 3);
        assert!(text.allowed.is_empty());
        assert_eq!(text.min, None);
        assert_eq!(text.max, None);
        assert!(text.validate().is_ok());
        assert_eq!(text.repair(), 0);

        let mut flag = FinishAttribute {
            name: "sealed".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Bool { value: true },
            allowed: vec!["yes".into()],
            min: Some(0.0),
            max: Some(1.0),
        };
        assert!(flag.validate().is_err());
        assert_eq!(flag.repair(), 3);
        assert!(flag.allowed.is_empty());
        assert_eq!(flag.min, None);
        assert_eq!(flag.max, None);
        assert!(flag.validate().is_ok());
        assert_eq!(flag.repair(), 0);

        let mut number = FinishAttribute {
            name: "size".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Number { value: f64::NAN, unit: "mm".into() },
            allowed: vec!["x".into()],
            min: Some(f64::NEG_INFINITY),
            max: Some(f64::INFINITY),
        };
        assert!(number.validate().is_err());
        assert_eq!(number.repair(), 4);
        assert!(number.allowed.is_empty());
        assert_eq!(number.min, None);
        assert_eq!(number.max, None);
        assert_eq!(number.value, FinishValue::Number { value: 0.0, unit: "mm".into() });
        assert!(number.validate().is_ok());
        assert_eq!(number.repair(), 0);
        number.value = FinishValue::Number { value: 20.0, unit: "mm".into() };
        number.min = Some(10.0);
        number.max = Some(5.0);
        assert!(number.validate().is_err());
        assert_eq!(number.repair(), 2);
        assert_eq!(number.min, Some(10.0));
        assert_eq!(number.max, Some(10.0));
        assert_eq!(number.value, FinishValue::Number { value: 10.0, unit: "mm".into() });
        assert!(number.validate().is_ok());
        assert_eq!(number.repair(), 0);

        let mut grade = FinishAttribute {
            name: "grade".into(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Choice { value: "B".into() },
            allowed: vec!["A".into(), "B".into()],
            min: Some(0.0),
            max: Some(2.0),
        };
        assert!(grade.validate().is_err());
        assert_eq!(grade.repair(), 2);
        assert_eq!(grade.min, None);
        assert_eq!(grade.max, None);
        assert_eq!(grade.allowed, ["A", "B"]);
        assert_eq!(grade.value, FinishValue::Choice { value: "B".into() });
        assert!(grade.validate().is_ok());
        assert_eq!(grade.repair(), 0);

        let mut long_name = FinishAttribute {
            name: "n".repeat(MAX_TEXT + 1),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Text { value: "white".into() },
            allowed: Vec::new(),
            min: None,
            max: None,
        };
        assert_eq!(long_name.repair(), 1);
        assert_eq!(long_name.name.chars().count(), MAX_TEXT);
        assert!(long_name.validate().is_ok());
        assert_eq!(long_name.repair(), 0);
    }

    #[test]
    fn project_repair_keeps_finishes_with_unfixable_attributes() {
        let mut p = Project::empty();
        let finish_id = FinishId(1);
        let mut tile = def("Tile", "floor");
        tile.id = finish_id;
        let attr =
            |name: &str, value: FinishValue, allowed: &[&str], min: Option<f64>, max: Option<f64>| FinishAttribute {
                name: name.into(),
                definition: String::new(),
                source: String::new(),
                value,
                allowed: allowed.iter().map(|s| (*s).to_string()).collect(),
                min,
                max,
            };
        tile.attributes = vec![
            attr("colour", FinishValue::Text { value: "white".into() }, &["white"], Some(0.0), Some(1.0)),
            attr("sealed", FinishValue::Bool { value: true }, &["yes"], Some(0.0), Some(1.0)),
            attr(
                "size",
                FinishValue::Number { value: f64::NAN, unit: "mm".into() },
                &["x"],
                Some(f64::NEG_INFINITY),
                Some(f64::INFINITY),
            ),
            attr("grade", FinishValue::Choice { value: "B".into() }, &["A", "B"], Some(0.0), Some(2.0)),
            attr("empty choice", FinishValue::Choice { value: "A".into() }, &[], None, None),
        ];
        p.finish_types.insert(finish_id, tile);
        let scheme_id = FinishSchemeId(1);
        p.finish_schemes.insert(
            scheme_id,
            FinishScheme {
                id: scheme_id,
                uid: Uid::generate(),
                name: "Standard".into(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), finish_id)]),
            },
        );
        let level_id = crate::LevelId(1);
        p.levels.push(crate::Level { id: level_id, name: "Level 1".into(), elevation: 0.0, head_type: None });
        let type_id = crate::ElementTypeId(1);
        p.types.insert(
            type_id,
            crate::ElementType {
                id: type_id,
                name: "Room".into(),
                data: crate::TypeData::Room {},
                info: Default::default(),
                uid: Uid::generate(),
            },
        );
        let room_id = ElementId(1);
        p.elements.insert(
            room_id,
            crate::Element {
                id: room_id,
                level: level_id,
                type_id,
                mark: String::new(),
                comments: String::new(),
                kind: ElementKind::Room(Room {
                    position: glam::DVec2::new(1.0, 1.0),
                    number: "1".into(),
                    name: "Living".into(),
                    height: 2.8,
                    finishes: RoomFinishes {
                        scheme: Some(scheme_id),
                        surfaces: BTreeMap::from([(SurfaceKind::floor(), finish_id)]),
                    },
                    zone: None,
                }),
                uid: Uid::generate(),
                phase_created: Default::default(),
                phase_demolished: None,
                design_option: None,
                paints: Vec::new(),
                side_finishes: Default::default(),
                plugin_data: Default::default(),
                params: Default::default(),
            },
        );

        let repairs = p.repair();
        assert!(repairs > 0);
        let tile = p.finish_types.get(&finish_id).expect("finish stays");
        let names: Vec<&str> = tile.attributes.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["colour", "sealed", "size", "grade"]);
        assert!(tile.attributes.iter().all(|a| a.validate().is_ok()));
        assert!(tile.attributes[0].allowed.is_empty());
        assert_eq!(tile.attributes[0].min, None);
        assert_eq!(tile.attributes[0].max, None);
        assert!(tile.attributes[1].allowed.is_empty());
        assert_eq!(tile.attributes[1].min, None);
        assert_eq!(tile.attributes[1].max, None);
        assert!(tile.attributes[2].allowed.is_empty());
        assert_eq!(tile.attributes[2].min, None);
        assert_eq!(tile.attributes[2].max, None);
        assert_eq!(tile.attributes[2].value, FinishValue::Number { value: 0.0, unit: "mm".into() });
        assert_eq!(tile.attributes[3].min, None);
        assert_eq!(tile.attributes[3].max, None);
        assert_eq!(tile.attributes[3].value, FinishValue::Choice { value: "B".into() });
        assert_eq!(p.finish_schemes[&scheme_id].surfaces[&SurfaceKind::floor()], finish_id);
        let ElementKind::Room(room) = &p.elements[&room_id].kind else { panic!("room") };
        assert_eq!(room.finishes.scheme, Some(scheme_id));
        assert_eq!(room.finishes.surfaces[&SurfaceKind::floor()], finish_id);
        assert_eq!(p.room_finish(room, &SurfaceKind::floor()).map(|(id, _)| id), Some(finish_id));
        assert_eq!(p.repairs_needed(), 0);
        assert_eq!(p.repair(), 0);
    }

    #[test]
    fn project_repair_names_blank_finishes_and_schemes() {
        let mut p = Project::empty();
        let (finish_id, scheme_id) = (FinishId(7), FinishSchemeId(8));
        p.finish_types.insert(finish_id, def("  ", "floor"));
        p.finish_schemes.insert(
            scheme_id,
            FinishScheme {
                id: scheme_id,
                uid: Uid::generate(),
                name: String::new(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), finish_id)]),
            },
        );
        assert!(p.repair() > 0);
        assert_eq!(p.finish_types.get(&finish_id).map(|d| d.name.as_str()), Some("7"));
        let scheme = p.finish_schemes.get(&scheme_id).expect("a scheme with valid surfaces stays");
        assert_eq!(scheme.name, "8");
        assert_eq!(scheme.surfaces[&SurfaceKind::floor()], finish_id);
        assert_eq!(p.repairs_needed(), 0);
    }

    #[test]
    fn repair_moves_the_id_counter_past_finishes_schemes_and_build_ups() {
        let build_up = |id| FinishBuildUp {
            id: BuildUpId(id),
            uid: Uid::generate(),
            layers: vec![FinishLayer {
                name: "Adhesive".into(),
                role: Default::default(),
                thickness: Default::default(),
                material: String::new(),
                note: String::new(),
            }],
        };
        let mut p = Project::empty();
        p.finish_types.insert(FinishId(900), def("Tile", "floor"));
        p.repair();
        assert_eq!(p.alloc_id(), 901);

        p.finish_types.insert(FinishId(900), FinishDef { build_up: Some(build_up(950)), ..def("Tile", "floor") });
        p.repair();
        assert_eq!(p.alloc_id(), 951);

        p.finish_schemes.insert(
            FinishSchemeId(1000),
            FinishScheme {
                id: FinishSchemeId(1000),
                uid: Uid::generate(),
                name: "Standard".into(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), FinishId(900))]),
            },
        );
        p.repair();
        assert_eq!(p.alloc_id(), 1001);
    }

    #[test]
    fn project_repair_repairs_schemes_before_dropping_them() {
        let mut p = Project::empty();
        let finish_id = FinishId(1);
        p.finish_types.insert(finish_id, def("Tile", "floor"));
        let scheme_id = FinishSchemeId(1);
        p.finish_schemes.insert(
            scheme_id,
            FinishScheme {
                id: scheme_id,
                uid: Uid::default(),
                name: "x".repeat(MAX_TEXT + 1),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), finish_id)]),
            },
        );
        let dangling_id = FinishSchemeId(2);
        p.finish_schemes.insert(
            dangling_id,
            FinishScheme {
                id: dangling_id,
                uid: Uid::generate(),
                name: "Dangling".into(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), FinishId(999))]),
            },
        );
        let level_id = crate::LevelId(1);
        p.levels.push(crate::Level { id: level_id, name: "Level 1".into(), elevation: 0.0, head_type: None });
        let type_id = crate::ElementTypeId(1);
        p.types.insert(
            type_id,
            crate::ElementType {
                id: type_id,
                name: "Room".into(),
                data: crate::TypeData::Room {},
                info: Default::default(),
                uid: Uid::generate(),
            },
        );
        let add_room = |p: &mut Project, id: ElementId, name: &str, scheme: FinishSchemeId| {
            p.elements.insert(
                id,
                crate::Element {
                    id,
                    level: level_id,
                    type_id,
                    mark: String::new(),
                    comments: String::new(),
                    kind: ElementKind::Room(Room {
                        position: glam::DVec2::new(1.0, 1.0),
                        number: id.0.to_string(),
                        name: name.into(),
                        height: 2.8,
                        finishes: RoomFinishes { scheme: Some(scheme), surfaces: BTreeMap::new() },
                        zone: None,
                    }),
                    uid: Uid::generate(),
                    phase_created: Default::default(),
                    phase_demolished: None,
                    design_option: None,
                    paints: Vec::new(),
                    side_finishes: Default::default(),
                    plugin_data: Default::default(),
                    params: Default::default(),
                },
            );
        };
        let room_id = ElementId(1);
        let dangling_room_id = ElementId(2);
        add_room(&mut p, room_id, "Living", scheme_id);
        add_room(&mut p, dangling_room_id, "Store", dangling_id);

        let repairs = p.repair();
        assert!(repairs > 0);
        let scheme = p.finish_schemes.get(&scheme_id).expect("scheme with a long name stays");
        assert_eq!(scheme.name.chars().count(), MAX_TEXT);
        assert!(scheme.name.chars().all(|c| c == 'x'));
        assert!(!scheme.uid.is_nil());
        assert_eq!(scheme.surfaces[&SurfaceKind::floor()], finish_id);
        let ElementKind::Room(room) = &p.elements[&room_id].kind else { panic!("room") };
        assert_eq!(room.finishes.scheme, Some(scheme_id));
        assert_eq!(p.room_finish(room, &SurfaceKind::floor()).map(|(id, _)| id), Some(finish_id));
        assert!(!p.finish_schemes.contains_key(&dangling_id));
        let ElementKind::Room(store) = &p.elements[&dangling_room_id].kind else { panic!("room") };
        assert_eq!(store.finishes.scheme, None);
        assert_eq!(p.repairs_needed(), 0);
        assert_eq!(p.repair(), 0);
    }

    #[test]
    fn layers_and_build_ups_validate() {
        let layer = FinishLayer {
            name: "Tile".into(),
            role: FinishLayerRole::Finish,
            thickness: Some(0.008),
            material: "Ceramic".into(),
            note: String::new(),
        };
        assert!(layer.validate().is_ok());
        let mut bad = layer.clone();
        bad.thickness = Some(0.0);
        assert!(bad.validate().is_err());
        let build = FinishBuildUp { id: BuildUpId(1), uid: Uid::generate(), layers: vec![layer] };
        assert!(build.validate().is_ok());
        let empty = FinishBuildUp { id: BuildUpId(1), uid: Uid::generate(), layers: Vec::new() };
        assert!(empty.validate().is_err());
    }

    #[test]
    fn finish_validation_rejects_bad_fields() {
        let mut d = def("T1", "floor");
        assert!(d.validate().is_ok());
        d.name = String::new();
        assert!(d.validate().is_err());
        d.name = " ".into();
        assert!(d.validate().is_err());
        let mut base = def("Skirting", "base");
        base.unit = FinishUnit::SquareMetre;
        assert!(base.validate().is_err(), "a base finish is measured in length");
        assert_eq!(base.repair(), 1);
        assert_eq!(base.unit, FinishUnit::Metre);
        assert!(base.validate().is_ok());
        let mut other = def("T2", "floor");
        other.attributes = vec![
            FinishAttribute {
                name: "colour".into(),
                definition: String::new(),
                source: String::new(),
                value: FinishValue::Text { value: "white".into() },
                allowed: Vec::new(),
                min: None,
                max: None,
            },
            FinishAttribute {
                name: "Colour".into(),
                definition: String::new(),
                source: String::new(),
                value: FinishValue::Text { value: "grey".into() },
                allowed: Vec::new(),
                min: None,
                max: None,
            },
        ];
        assert!(other.validate().is_err());
    }

    #[test]
    fn repair_drops_duplicates_dangling_and_fixes_build_up_ids() {
        let mut p = Project::empty();
        let mut a = def(" T1 ", "floor");
        a.id = FinishId(10);
        a.material = Some("Gone".into());
        a.build_up = Some(FinishBuildUp {
            id: BuildUpId(0),
            uid: Uid::default(),
            layers: vec![FinishLayer {
                name: " Tile ".into(),
                role: FinishLayerRole::Finish,
                thickness: Some(2.0),
                material: "Tile material".into(),
                note: String::new(),
            }],
        });
        let mut b = def("t1", "floor");
        b.id = FinishId(11);
        p.finish_types.insert(a.id, a);
        p.finish_types.insert(b.id, b);
        p.finish_schemes.insert(
            FinishSchemeId(1),
            FinishScheme {
                id: FinishSchemeId(1),
                uid: Uid::default(),
                name: "Good".into(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), FinishId(10))]),
            },
        );
        p.finish_schemes.insert(
            FinishSchemeId(2),
            FinishScheme {
                id: FinishSchemeId(2),
                uid: Uid::default(),
                name: "Dangling".into(),
                surfaces: BTreeMap::from([(SurfaceKind::floor(), FinishId(999))]),
            },
        );
        p.finish_surfaces.insert(SurfaceKind("Bad Slug".into()));
        let repairs = p.repair();
        assert!(repairs > 0);
        assert_eq!(p.finish_types.len(), 2, "duplicate names are made unique, not dropped");
        let kept = p.finish_types.get(&FinishId(10)).unwrap();
        assert_eq!(kept.name, "T1");
        let renamed = p.finish_types.get(&FinishId(11)).unwrap();
        assert_eq!(renamed.name, "t1 2");
        let build = kept.build_up.as_ref().unwrap();
        assert!(build.id.0 > 0);
        assert!(!build.uid.is_nil());
        assert_eq!(build.layers[0].name, "Tile");
        assert_eq!(build.layers[0].thickness, Some(1.0));
        assert!(kept.material.is_none(), "the missing main material is cleared");
        assert!(build.layers[0].material.is_empty(), "the missing layer material is cleared");
        assert!(p.finish_schemes.contains_key(&FinishSchemeId(1)));
        assert!(!p.finish_schemes.contains_key(&FinishSchemeId(2)));
        assert!(p.finish_surfaces.is_empty());
        assert!(!p.finish_schemes[&FinishSchemeId(1)].uid.is_nil());
        assert_eq!(p.repairs_needed(), 0);
    }

    #[test]
    fn room_finishes_resolution_and_repair() {
        let mut p = Project::empty();
        let tile = def("T1", "floor");
        let wall = def("P1", "wall");
        let mut scheme = FinishScheme {
            id: FinishSchemeId(1),
            uid: Uid::generate(),
            name: "Standard".into(),
            surfaces: BTreeMap::from([(SurfaceKind::floor(), FinishId(1)), (SurfaceKind::wall(), FinishId(2))]),
        };
        p.finish_types.insert(FinishId(1), FinishDef { id: FinishId(1), ..tile });
        p.finish_types.insert(FinishId(2), FinishDef { id: FinishId(2), ..wall });
        p.finish_schemes.insert(scheme.id, scheme.clone());
        let mut r = RoomFinishes { scheme: Some(scheme.id), surfaces: BTreeMap::new() };
        assert_eq!(r.resolved(&p, &SurfaceKind::floor()).map(|(_, s)| s), Some(FinishSource::Scheme));
        r.surfaces.insert(SurfaceKind::wall(), FinishId(99));
        assert_eq!(r.repair(&p.finish_types, &p.finish_schemes), 1);
        assert_eq!(r.resolved(&p, &SurfaceKind::wall()).map(|(_, s)| s), Some(FinishSource::Scheme));
        r.surfaces.insert(SurfaceKind::floor(), FinishId(2));
        assert_eq!(r.repair(&p.finish_types, &p.finish_schemes), 1);
        r.scheme = Some(FinishSchemeId(88));
        let _ = r.repair(&p.finish_types, &p.finish_schemes);
        assert!(r.scheme.is_none());
        scheme.surfaces.clear();
        assert!(scheme.validate(&p).is_err(), "a scheme needs at least one surface");
    }

    #[test]
    fn finish_material_references_validate_and_list_users() {
        let mut p = Project::empty();
        let mut tile = def("T1", "floor");
        p.materials.push(crate::Material::new("Porcelain", [200, 200, 200]));
        tile.material = Some("Porcelain".into());
        tile.build_up = Some(FinishBuildUp {
            id: BuildUpId(1),
            uid: Uid::generate(),
            layers: vec![FinishLayer {
                name: "Adhesive".into(),
                role: FinishLayerRole::Adhesive,
                thickness: Some(0.005),
                material: "Porcelain".into(),
                note: String::new(),
            }],
        });
        assert!(tile.validate_against(&p).is_ok());
        assert_eq!(p.finish_material_users("Porcelain").len(), 0);
        p.finish_types.insert(FinishId(1), tile.clone());
        assert_eq!(p.finish_material_users("Porcelain"), vec![FinishId(1)]);
        let mut missing = tile.clone();
        missing.material = Some("Gone".into());
        assert!(missing.validate_against(&p).is_err());
        let mut missing_layer = tile;
        if let Some(b) = &mut missing_layer.build_up {
            b.layers[0].material = "Gone".into();
        }
        assert!(missing_layer.validate_against(&p).is_err());
        missing_layer.repair_material_refs(&BTreeSet::from(["Porcelain".to_string()]));
        assert!(missing_layer.build_up.as_ref().is_some_and(|b| b.layers[0].material.is_empty()));
    }

    #[test]
    fn free_names_use_numeric_suffixes_without_english_fallback() {
        let mut taken = BTreeSet::new();
        assert_eq!(unique_name("Tile", &mut taken), "Tile");
        assert_eq!(unique_name("tile", &mut taken), "tile 2");
        let mut taken = BTreeSet::from(["t1".to_string()]);
        for n in 2..=1000 {
            taken.insert(format!("t1 {n}"));
        }
        let next = unique_name("T1", &mut taken);
        assert_eq!(next, "T1 1001");
        assert!(!next.contains("copy"));
        let long = "x".repeat(MAX_TEXT);
        let mut taken = BTreeSet::from([long.to_lowercase()]);
        let next = unique_name(&long, &mut taken);
        assert_eq!(next.chars().count(), MAX_TEXT);
        assert!(next.ends_with(" 2"));
        let mut taken = BTreeSet::new();
        let base = "Y".repeat(MAX_TEXT);
        let first = unique_name(&base, &mut taken);
        let second = unique_name(&base, &mut taken);
        assert_eq!(first.chars().count(), MAX_TEXT);
        assert!(second.chars().count() <= MAX_TEXT);
        assert!(second.ends_with(" 2"));
        assert!(!second.contains("copy"));
    }

    #[test]
    fn measurement_validates_and_repairs() {
        let mut m = FinishMeasurement::default();
        assert!(m.is_default());
        assert!(m.validate().is_ok());
        m.opening_threshold = -1.0;
        assert!(m.validate().is_err());
        m.opening_threshold = 0.5;
        assert!(m.validate().is_ok());
        assert!(!m.is_default());
        m.opening_threshold = f64::NAN;
        assert!(m.repair() > 0);
        assert!(m.validate().is_ok());
        assert_eq!(m.opening_threshold, 0.0);
    }

    #[test]
    fn serialization_round_trips() {
        let mut d = def("T1", "floor");
        d.attributes.push(FinishAttribute {
            name: "size".into(),
            definition: "tile size".into(),
            source: String::new(),
            value: FinishValue::Number { value: 300.0, unit: "mm".into() },
            allowed: Vec::new(),
            min: Some(0.0),
            max: None,
        });
        d.build_up = Some(FinishBuildUp {
            id: BuildUpId(4),
            uid: Uid::generate(),
            layers: vec![FinishLayer {
                name: "Tile".into(),
                role: FinishLayerRole::Finish,
                thickness: Some(0.008),
                material: "Ceramic".into(),
                note: String::new(),
            }],
        });
        let text = serde_json::to_string(&d).unwrap_or_default();
        let back: FinishDef = serde_json::from_str(&text).unwrap_or_else(|_| def("X", "floor"));
        assert_eq!(back, d);
        let attr = serde_json::to_string(&d.attributes[0]).unwrap_or_default();
        assert!(attr.contains("\"type\":\"number\""));
        assert!(attr.contains("\"unit\":\"mm\""));
        // Files written before the code field was dropped still read.
        let mut old = serde_json::to_value(&d).unwrap_or_default();
        if let Some(obj) = old.as_object_mut() {
            obj.insert("code".into(), serde_json::json!("T1"));
        }
        let back: FinishDef = serde_json::from_value(old).unwrap_or_else(|_| def("X", "floor"));
        assert_eq!(back, d);
    }
}
