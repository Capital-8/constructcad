//! Components inside components (issue #635): a piece that is another
//! component, set in place and given values for its parameters by
//! expressions of the component that holds it: a handle on a door, chairs
//! around a table.
//!
//! The piece holds a copy of the other definition, so files need nothing
//! else and a component cannot hold itself; `component_piece_nest` takes
//! the copy again when the other component has changed.

use crate::component::{ComponentPart, PartError, ResolveCtx, replace_name};
use crate::component_array::Placement;
use crate::{ComponentDef, ComponentItem, ComponentShape, expr};
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Most levels of components inside components.
pub const MAX_NESTING: usize = 4;

/// Most pieces a component makes, its arrays and nested components counted.
pub const MAX_PARTS: usize = 20_000;

/// Another component as a piece (see the module).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NestedComponent {
    /// The name of the component copied.
    pub component: String,
    /// The copy, with the values of the type it was taken from.
    pub def: Box<ComponentDef>,
    /// Where its origin stands, meters (expressions).
    pub x: String,
    pub y: String,
    pub z: String,
    /// Degrees it is turned counter-clockwise about its origin (an expression).
    pub rotation: String,
    /// Expressions of the holding component for its parameters, by name; the
    /// others keep the copy's values.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
}

impl NestedComponent {
    pub fn expressions(&self) -> Vec<(&'static str, &String)> {
        let mut out = vec![("x", &self.x), ("y", &self.y), ("z", &self.z), ("rotation", &self.rotation)];
        out.extend(self.params.values().map(|e| ("parameter", e)));
        out
    }

    pub fn expressions_mut(&mut self) -> Vec<&mut String> {
        let mut out = vec![&mut self.x, &mut self.y, &mut self.z, &mut self.rotation];
        out.extend(self.params.values_mut());
        out
    }

    /// Rename a parameter of the holding component in its expressions.
    pub fn rename(&mut self, old: &str, new: &str) {
        for e in self.expressions_mut() {
            *e = replace_name(e, old, new);
        }
    }

    /// Its pieces in the frame of the component holding it, as those of the
    /// item `item` (index `index`): the item's material goes to the pieces
    /// without one, and its flags hold for all. With them, the error of a
    /// script in it that failed (its last pieces that worked are kept).
    pub(crate) fn parts(
        &self,
        (index, item): (usize, &ComponentItem),
        lookup: &dyn Fn(&str) -> Option<f64>,
        ctx: &ResolveCtx,
    ) -> Result<(Vec<ComponentPart>, Option<PartError>), PartError> {
        if ctx.depth >= MAX_NESTING {
            return Err(PartError::TooMany);
        }
        let value = |field: &'static str, text: &str| match expr::eval(text, lookup) {
            Ok(v) if v.is_finite() => Ok(v),
            Ok(_) => Err(PartError::Degenerate),
            Err(error) => Err(PartError::Expr { field, error }),
        };
        let at = Placement {
            shift: DVec3::new(value("x", &self.x)?, value("y", &self.y)?, value("z", &self.z)?),
            center: DVec2::ZERO,
            turn: value("rotation", &self.rotation)?.to_radians(),
        };
        let mut overrides = BTreeMap::new();
        for (name, text) in &self.params {
            overrides.insert(name.clone(), value("parameter", text)?);
        }
        let inner = ResolveCtx {
            overrides: &overrides,
            extra: ctx.extra,
            scripts: ctx.scripts,
            // Its scripts are told apart from the holder's (their last results that worked).
            owner: crate::component_script::ScriptOwner { piece: ctx.piece(index).saturating_add(1), ..ctx.owner },
            depth: ctx.depth + 1,
            ..ResolveCtx::default()
        };
        let (parts, errors) = self.def.resolve_with(&inner);
        let (scripts, mut others): (Vec<_>, Vec<_>) =
            errors.into_iter().map(|(_, e)| e).partition(|e| matches!(e, PartError::Script(_)));
        if let Some(e) = others.pop() {
            return Err(e);
        }
        let parts = parts
            .into_iter()
            .map(|p| ComponentPart {
                item: index,
                material: if p.material.is_empty() { item.material.clone() } else { p.material.clone() },
                in_plan: p.in_plan && item.in_plan,
                void: (p.void || item.void) && !item.plan_only,
                plan_only: p.plan_only || item.plan_only,
                detail: if p.detail.is_all() { item.detail } else { p.detail },
                ..at.part(&p)
            })
            .collect();
        Ok((parts, scripts.into_iter().next()))
    }
}

impl ComponentDef {
    /// The components inside this one, by piece.
    pub fn nested(&self) -> impl Iterator<Item = &NestedComponent> {
        self.items.iter().filter_map(|i| match &i.shape {
            ComponentShape::Nested(n) => Some(&**n),
            _ => None,
        })
    }

    /// Levels of components inside this one (0: none).
    pub fn nesting(&self) -> usize {
        self.nested().map(|n| 1 + n.def.nesting()).max().unwrap_or(0)
    }

    /// Runs `f` on every piece, those of the components inside this one too.
    pub fn each_item_mut(&mut self, f: &mut dyn FnMut(&mut ComponentItem)) {
        for item in &mut self.items {
            f(item);
            if let ComponentShape::Nested(n) = &mut item.shape {
                n.def.each_item_mut(f);
            }
        }
    }

    /// Every material its pieces name, those of the components inside this one too.
    pub fn piece_materials(&self) -> Vec<&str> {
        let own = self.items.iter().map(|i| i.material.as_str()).filter(|m| !m.is_empty());
        own.chain(self.nested().flat_map(|n| n.def.piece_materials())).collect()
    }
}
