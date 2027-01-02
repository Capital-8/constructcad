//! Pieces of a component drawn as sketches: an outline on the plan, front
//! or side plane extruded along the plane's normal, revolved about an axis
//! in it, swept along a path or blended into a second outline; solid or
//! void. Coordinates are expressions, so a reference
//! plane's name locks a point (or the start and end) to that plane.

use super::component::{check_expr, edit_def, number, sketch_plane};
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use cc_core::component::ProfilePoint;
use cc_core::component_array::{ArrayPath, PieceArray};
use cc_core::{ComponentDef, ComponentItem, ComponentShape, expr};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Most points of a sketch.
const MAX_SKETCH_POINTS: usize = 1024;

/// A number or an expression of the component.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum ExprArg {
    Number(f64),
    Text(String),
}

impl ExprArg {
    pub(crate) fn text(&self) -> Result<String> {
        match self {
            ExprArg::Number(v) => Ok(number(refs::finite(*v, "value")?)),
            ExprArg::Text(t) => check_expr(t),
        }
    }
}

/// A point of a sketch: `u`, `v` in its plane (numbers or expressions; a
/// plane's name locks the coordinate to it), and `radius` to make the
/// segment to the next point an arc (positive bulging outwards),
/// `ellipse` a part of an ellipse, or `bezier` a cubic Bézier curve (a
/// spline's segment) by its two handles.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SketchPointArg {
    pub u: ExprArg,
    pub v: ExprArg,
    #[serde(default)]
    pub radius: Option<ExprArg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ellipse: Option<EllipseArg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bezier: Option<BezierArg>,
}

/// The two handles of a cubic Bézier segment to the next point.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BezierArg {
    /// The handle leaving the point, along the plane's U.
    pub u1: ExprArg,
    /// The handle leaving the point, along the plane's V.
    pub v1: ExprArg,
    /// The handle arriving at the next point, along U.
    pub u2: ExprArg,
    /// The handle arriving at the next point, along V.
    pub v2: ExprArg,
}

impl SketchPointArg {
    /// A straight or arc point (`radius` empty: straight).
    pub fn new(u: impl Into<String>, v: impl Into<String>, radius: &str) -> Self {
        let radius = (!radius.trim().is_empty()).then(|| ExprArg::Text(radius.to_string()));
        Self { u: ExprArg::Text(u.into()), v: ExprArg::Text(v.into()), radius, ellipse: None, bezier: None }
    }

    /// The argument that writes `p` back.
    pub fn of(p: &ProfilePoint) -> Self {
        let text = |s: &String| ExprArg::Text(s.clone());
        let ellipse = p.ellipse.as_ref().map(|e| EllipseArg {
            u: text(&e.u),
            v: text(&e.v),
            rx: text(&e.rx),
            ry: text(&e.ry),
            rotation: (!e.rotation.trim().is_empty()).then(|| text(&e.rotation)),
            clockwise: e.clockwise,
        });
        let bezier =
            p.bezier.as_ref().map(|b| BezierArg { u1: text(&b.u1), v1: text(&b.v1), u2: text(&b.u2), v2: text(&b.v2) });
        Self { ellipse, bezier, ..Self::new(p.u.clone(), p.v.clone(), &p.radius) }
    }
}

/// The ellipse the segment to the next point runs along.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EllipseArg {
    /// Center, along the plane's U.
    pub u: ExprArg,
    /// Center, along the plane's V.
    pub v: ExprArg,
    /// Semi-axis along the ellipse's own first axis.
    pub rx: ExprArg,
    /// Semi-axis along its second axis.
    pub ry: ExprArg,
    /// Angle of the first axis from U, degrees (default 0).
    #[serde(default)]
    pub rotation: Option<ExprArg>,
    /// Runs clockwise from the point to the next (default counter-clockwise).
    #[serde(default)]
    pub clockwise: bool,
}

pub(crate) fn profile_points(points: &[SketchPointArg]) -> Result<Vec<ProfilePoint>> {
    if points.len() < 2 || points.len() > MAX_SKETCH_POINTS {
        return Err(EngineError::invalid(format!("a sketch needs 2 to {MAX_SKETCH_POINTS} points")));
    }
    points
        .iter()
        .map(|p| {
            let radius = p.radius.as_ref().map(ExprArg::text).transpose()?.unwrap_or_default();
            let ellipse = match &p.ellipse {
                Some(e) => Some(cc_core::profile::ProfileEllipse {
                    u: e.u.text()?,
                    v: e.v.text()?,
                    rx: e.rx.text()?,
                    ry: e.ry.text()?,
                    rotation: e.rotation.as_ref().map(ExprArg::text).transpose()?.unwrap_or_default(),
                    clockwise: e.clockwise,
                }),
                None => None,
            };
            let bezier = match &p.bezier {
                Some(b) => Some(cc_core::profile::ProfileBezier {
                    u1: b.u1.text()?,
                    v1: b.v1.text()?,
                    u2: b.u2.text()?,
                    v2: b.v2.text()?,
                }),
                None => None,
            };
            Ok(ProfilePoint { u: p.u.text()?, v: p.v.text()?, radius, ellipse, bezier })
        })
        .collect()
}

/// One name or one number.
pub(crate) fn is_simple(e: &str) -> bool {
    e.chars().all(|c| expr::is_ident_char(c) || c == '.')
}

/// The depth from `start` to `end`, written plainly when both are simple.
pub(crate) fn depth_expr(start: &str, end: &str) -> String {
    let wrap = |e: &str| if is_simple(e) { e.to_string() } else { format!("({e})") };
    if start.trim() == "0" { end.to_string() } else { format!("{} - {}", wrap(end), wrap(start)) }
}

/// Add a piece drawn as a sketch on the `plan`, `front` or `side` plane: an
/// `extrusion` of the closed outline from `start` to `end` along the plane's
/// normal (Z for the plan, Y for the front, X for the side); a
/// `revolution` about the line u = `axis` of the plane, `angle` degrees
/// (default 360); a `sweep` of the closed outline (`points`: u to the left
/// of the path, v along the normal) along the open `path` drawn on the
/// plane at `start`, mitered at its corners; or a `blend` from the outline
/// at `start` to the `top` outline at `end`. Coordinates are numbers or expressions; a reference
/// plane's name locks a coordinate (or `start`, `end`, `axis`) to that
/// plane, so the piece follows it. With `void`, the piece is cut out of the
/// solid pieces it overlaps. With `visible`, the piece is part of the
/// component only while that condition is not zero.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceAdd {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// `extrusion` (default), `revolution`, `sweep` or `blend`.
    #[serde(default)]
    pub kind: Option<String>,
    /// `plan`, `front` or `side`.
    pub plane: String,
    /// The closed outline, in order (a sweep's section, a blend's bottom).
    pub points: Vec<SketchPointArg>,
    /// Sweeps: the open path the section follows.
    #[serde(default)]
    pub path: Option<Vec<SketchPointArg>>,
    /// Blends: the closed outline at `end`.
    #[serde(default)]
    pub top: Option<Vec<SketchPointArg>>,
    /// Where the sketch plane stands along its normal (default 0).
    #[serde(default)]
    pub start: Option<ExprArg>,
    /// Extrusions and blends: where they end along the normal (default 0.1 past `start`).
    #[serde(default)]
    pub end: Option<ExprArg>,
    /// Revolutions: the axis, u = `axis` in the sketch plane.
    #[serde(default)]
    pub axis: Option<ExprArg>,
    /// Revolutions: degrees turned (default 360).
    #[serde(default)]
    pub angle: Option<ExprArg>,
    /// Cut out of the solid pieces it overlaps.
    #[serde(default)]
    pub void: bool,
    /// Name (default `Piece1`, `Piece2`…).
    #[serde(default)]
    pub name: Option<String>,
    /// Project material name.
    #[serde(default)]
    pub material: Option<String>,
    /// A condition over the parameters (an expression, such as `Open` or
    /// `Width > 1.2`): the piece is part of the component only while it is
    /// not zero (default: always).
    #[serde(default)]
    pub visible: Option<String>,
}

impl Command for ComponentPieceAdd {
    const NAME: &'static str = "component_piece_add";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let plane = sketch_plane(&self.plane)?;
        let points = profile_points(&self.points)?;
        let start = self.start.as_ref().map(ExprArg::text).transpose()?.unwrap_or_else(|| "0".into());
        let shape = match self.kind.as_deref().unwrap_or("extrusion") {
            "extrusion" => {
                let depth = match &self.end {
                    Some(end) => depth_expr(&start, &end.text()?),
                    None => "0.1".into(),
                };
                ComponentShape::Profile { plane, points, offset: start, depth }
            }
            "revolution" => {
                let axis = self.axis.as_ref().ok_or_else(|| EngineError::invalid("a revolution needs an axis"))?;
                let angle = self.angle.as_ref().map(ExprArg::text).transpose()?.unwrap_or_else(|| "360".into());
                ComponentShape::Revolution { plane, points, offset: start, axis: axis.text()?, angle }
            }
            "sweep" => {
                let path = self.path.as_deref().ok_or_else(|| EngineError::invalid("a sweep needs a path"))?;
                ComponentShape::Sweep { plane, path: profile_points(path)?, offset: start, profile: points }
            }
            "blend" => {
                let top = self.top.as_deref().ok_or_else(|| EngineError::invalid("a blend needs a top outline"))?;
                let depth = match &self.end {
                    Some(end) => depth_expr(&start, &end.text()?),
                    None => "0.1".into(),
                };
                ComponentShape::Blend { plane, bottom: points, top: profile_points(top)?, offset: start, depth }
            }
            other => {
                return Err(EngineError::invalid(format!(
                    "unknown piece kind '{other}' (extrusion, revolution, sweep or blend)"
                )));
            }
        };
        let index = edit_def(s, &self.type_ref, &[], |def| {
            let name = match self.name.as_deref().map(str::trim) {
                Some(n) if !n.is_empty() => n.to_string(),
                _ => (1..)
                    .map(|i| format!("Piece{i}"))
                    .find(|n| !def.items.iter().any(|it| it.name == *n))
                    .unwrap_or_default(),
            };
            def.items.push(ComponentItem {
                name,
                shape,
                material: self.material.clone().unwrap_or_default(),
                in_plan: true,
                void: self.void,
                plan_only: false,
                detail: Default::default(),
                visible: self.visible.as_deref().map(str::trim).unwrap_or_default().to_string(),
                array: None,
            });
            Ok(def.items.len() - 1)
        })?;
        Ok(json!({ "index": index }))
    }
}

/// Change a piece of a component: its name, material, whether it is a void
/// or drawn in plans, and for sketched pieces their outline, `start`, `end`
/// (extrusions), `axis` and `angle` (revolutions).
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceSet {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The piece's index (from `component_get`).
    pub index: usize,
    /// New name.
    #[serde(default)]
    pub name: Option<String>,
    /// Project material name (empty for the default color).
    #[serde(default)]
    pub material: Option<String>,
    /// Cut out of the solid pieces it overlaps.
    #[serde(default)]
    pub void: Option<bool>,
    /// Drawn in plans.
    #[serde(default)]
    pub in_plan: Option<bool>,
    /// The detail levels of the views that show the piece: any of
    /// `coarse`, `medium` and `fine` (all three by default).
    #[serde(default)]
    pub detail: Option<Vec<String>>,
    /// New outline (a sweep's section, a blend's bottom).
    #[serde(default)]
    pub points: Option<Vec<SketchPointArg>>,
    /// Sweeps: new path.
    #[serde(default)]
    pub path: Option<Vec<SketchPointArg>>,
    /// Blends: new top outline.
    #[serde(default)]
    pub top: Option<Vec<SketchPointArg>>,
    /// Where the sketch plane stands along its normal.
    #[serde(default)]
    pub start: Option<ExprArg>,
    /// Extrusions: where they end along the normal.
    #[serde(default)]
    pub end: Option<ExprArg>,
    /// Revolutions: the axis, u = `axis` in the sketch plane.
    #[serde(default)]
    pub axis: Option<ExprArg>,
    /// Revolutions: degrees turned.
    #[serde(default)]
    pub angle: Option<ExprArg>,
    /// A condition over the parameters (an expression): the piece is part
    /// of the component only while it is not zero; empty for always.
    #[serde(default)]
    pub visible: Option<String>,
    /// Values of a piece that is not a sketch, by field, each a number or an
    /// expression: a box's `x`, `y`, `z`, `width`, `depth` and `height`, a
    /// cylinder's `x`, `y`, `z`, `radius` and `height`, a plan outline's `z`
    /// and `height`, a nested component's `x`, `y`, `z` and `rotation`.
    #[serde(default)]
    pub values: std::collections::BTreeMap<String, ExprArg>,
}

/// Whether `field` is one of the values of `shape` that
/// `component_piece_set` changes by name (`values`).
pub fn own_field(shape: &ComponentShape, field: &str) -> bool {
    match shape {
        ComponentShape::Box { .. } => ["x", "y", "z", "width", "depth", "height"].contains(&field),
        ComponentShape::Cylinder { .. } => ["x", "y", "z", "radius", "height"].contains(&field),
        ComponentShape::Extrusion { .. } => ["z", "height"].contains(&field),
        ComponentShape::Nested(_) => ["x", "y", "z", "rotation"].contains(&field),
        _ => false,
    }
}

/// The value named `field` of `shape` (see [`own_field`]).
fn own_value<'a>(shape: &'a mut ComponentShape, field: &str) -> Option<&'a mut String> {
    if !own_field(shape, field) {
        return None;
    }
    match shape {
        ComponentShape::Box { x, y, z, width, depth, height } => match field {
            "x" => Some(x),
            "y" => Some(y),
            "z" => Some(z),
            "width" => Some(width),
            "depth" => Some(depth),
            _ => Some(height),
        },
        ComponentShape::Cylinder { x, y, z, radius, height } => match field {
            "x" => Some(x),
            "y" => Some(y),
            "z" => Some(z),
            "radius" => Some(radius),
            _ => Some(height),
        },
        ComponentShape::Extrusion { z, height, .. } => Some(if field == "z" { z } else { height }),
        ComponentShape::Nested(n) => match field {
            "x" => Some(&mut n.x),
            "y" => Some(&mut n.y),
            "z" => Some(&mut n.z),
            _ => Some(&mut n.rotation),
        },
        _ => None,
    }
}

impl Command for ComponentPieceSet {
    const NAME: &'static str = "component_piece_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let points = self.points.as_deref().map(profile_points).transpose()?;
        let path = self.path.as_deref().map(profile_points).transpose()?;
        let top = self.top.as_deref().map(profile_points).transpose()?;
        let text = |e: &Option<ExprArg>| e.as_ref().map(ExprArg::text).transpose();
        let (start, end, axis, angle) = (text(&self.start)?, text(&self.end)?, text(&self.axis)?, text(&self.angle)?);
        let sketched = points.is_some() || start.is_some() || end.is_some() || axis.is_some() || angle.is_some();
        let wrong = |what: &str| Err(EngineError::invalid(format!("this piece has no {what}")));
        if path.is_some() && !matches!(self.kind_hint(s), Some("sweep")) {
            return wrong("path");
        }
        if top.is_some() && !matches!(self.kind_hint(s), Some("blend")) {
            return wrong("top outline");
        }
        let detail = match &self.detail {
            Some(names) => {
                let mut levels = cc_core::component::DetailLevels { coarse: false, medium: false, fine: false };
                for name in names {
                    levels.set(refs::detail_level(name)?, true);
                }
                Some(levels)
            }
            None => None,
        };
        edit_def(s, &self.type_ref, &[], |def| {
            let Some(item) = def.items.get_mut(self.index) else {
                return Err(EngineError::not_found(format!("no piece {}", self.index)));
            };
            if let Some(d) = detail {
                item.detail = d;
            }
            for (field, value) in &self.values {
                let value = value.text()?;
                let Some(own) = own_value(&mut item.shape, field) else {
                    return Err(EngineError::invalid(format!("this piece has no value '{field}'")));
                };
                *own = value;
            }
            let renamed = self.name.as_deref().map(str::trim).filter(|n| !n.is_empty() && *n != item.name);
            let old = renamed.map(|n| std::mem::replace(&mut item.name, n.to_string()));
            if let Some(m) = &self.material {
                item.material = m.clone();
            }
            if let Some(v) = self.void {
                item.void = v;
            }
            if let Some(p) = self.in_plan {
                item.in_plan = p;
            }
            if let Some(v) = &self.visible {
                item.visible = v.trim().to_string();
            }
            match &mut item.shape {
                ComponentShape::Profile { points: pts, offset, depth, .. } => {
                    if axis.is_some() || angle.is_some() {
                        return Err(EngineError::invalid("an extrusion has no axis or angle"));
                    }
                    if let Some(p) = points {
                        *pts = p;
                    }
                    if start.is_some() || end.is_some() {
                        // The other end stays where it was.
                        let old_end = depth_end(offset, depth);
                        let new_start = start.unwrap_or_else(|| offset.clone());
                        *depth = depth_expr(&new_start, &end.unwrap_or(old_end));
                        *offset = new_start;
                    }
                }
                ComponentShape::Revolution { points: pts, offset, axis: ax, angle: an, .. } => {
                    if end.is_some() {
                        return Err(EngineError::invalid("a revolution has no end"));
                    }
                    if let Some(p) = points {
                        *pts = p;
                    }
                    for (field, value) in [(offset, start), (ax, axis), (an, angle)] {
                        if let Some(v) = value {
                            *field = v;
                        }
                    }
                }
                ComponentShape::Sweep { path: pa, offset, profile, .. } => {
                    if end.is_some() || axis.is_some() || angle.is_some() {
                        return Err(EngineError::invalid("a sweep has no end, axis or angle"));
                    }
                    if let Some(p) = points {
                        *profile = p;
                    }
                    if let Some(p) = path {
                        *pa = p;
                    }
                    if let Some(v) = start {
                        *offset = v;
                    }
                }
                ComponentShape::Blend { bottom, top: tp, offset, depth, .. } => {
                    if axis.is_some() || angle.is_some() {
                        return Err(EngineError::invalid("a blend has no axis or angle"));
                    }
                    if let Some(p) = points {
                        *bottom = p;
                    }
                    if let Some(p) = top {
                        *tp = p;
                    }
                    if start.is_some() || end.is_some() {
                        let old_end = depth_end(offset, depth);
                        let new_start = start.unwrap_or_else(|| offset.clone());
                        *depth = depth_expr(&new_start, &end.unwrap_or(old_end));
                        *offset = new_start;
                    }
                }
                _ if sketched => return Err(EngineError::invalid("this piece is not a sketch")),
                _ => {}
            }
            if let Some(old) = old {
                def.piece_renamed(&old, renamed);
            }
            Ok(())
        })?;
        Ok(json!({ "index": self.index }))
    }
}

impl ComponentPieceSet {
    /// The kind of the piece named, if it is a sweep or a blend.
    fn kind_hint(&self, s: &Session) -> Option<&'static str> {
        let p = s.project();
        let id = refs::element_type(p, &self.type_ref).ok()?;
        let cc_core::TypeData::Component { def, .. } = &p.element_type(id)?.data else { return None };
        match def.items.get(self.index).map(|i| &i.shape) {
            Some(ComponentShape::Sweep { .. }) => Some("sweep"),
            Some(ComponentShape::Blend { .. }) => Some("blend"),
            _ => None,
        }
    }
}

/// Repeat a piece of a component: along a line by the move `x`, `y`, `z`, or,
/// with an `angle`, about the vertical axis through (`x`, `y`). `count` is
/// how many there are, the piece itself included, and the move (or angle)
/// goes from each to the next, or, with `extent`, from the first to the
/// last. Each value is a number or an expression over the parameters and
/// reference planes, so the array follows the component's size: `count`
/// `Width / 0.15 + 1`, or `x` `Right - Left` with `extent` to keep its ends
/// on two planes. The count is rounded down and kept from 1 to 500.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceArray {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The piece's index (from `component_get`).
    pub index: usize,
    /// How many, the piece itself included; left out, the piece is no
    /// longer an array.
    #[serde(default)]
    pub count: Option<ExprArg>,
    /// The move along the component's X, meters, or the axis's X (default 0).
    #[serde(default)]
    pub x: Option<ExprArg>,
    /// The move along the component's Y, meters, or the axis's Y (default 0).
    #[serde(default)]
    pub y: Option<ExprArg>,
    /// The move up, meters (default 0; not with an `angle`).
    #[serde(default)]
    pub z: Option<ExprArg>,
    /// Degrees counter-clockwise about the axis: makes the array radial.
    #[serde(default)]
    pub angle: Option<ExprArg>,
    /// The move or angle goes from the first to the last, not from each to
    /// the next.
    #[serde(default)]
    pub extent: bool,
}

impl ComponentPieceArray {
    /// The command that makes piece `index` the array `array` (none: a single piece).
    pub fn of(type_ref: Ref, index: usize, array: Option<&PieceArray>) -> Self {
        let text = |t: &String| (!t.trim().is_empty()).then(|| ExprArg::Text(t.clone()));
        let mut set = Self { type_ref, index, count: None, x: None, y: None, z: None, angle: None, extent: false };
        if let Some(a) = array {
            set.count = text(&a.count);
            set.extent = a.extent;
            match &a.path {
                ArrayPath::Linear { x, y, z } => (set.x, set.y, set.z) = (text(x), text(y), text(z)),
                ArrayPath::Radial { x, y, angle } => (set.x, set.y, set.angle) = (text(x), text(y), text(angle)),
            }
        }
        set
    }

    fn array(&self) -> Result<Option<PieceArray>> {
        let text = |e: &Option<ExprArg>| e.as_ref().map(ExprArg::text).transpose().map(Option::unwrap_or_default);
        let (x, y, z, angle) = (text(&self.x)?, text(&self.y)?, text(&self.z)?, text(&self.angle)?);
        let Some(count) = self.count.as_ref().map(ExprArg::text).transpose()? else {
            if [&x, &y, &z, &angle].iter().any(|e| !e.is_empty()) || self.extent {
                return Err(EngineError::invalid("an array needs a count"));
            }
            return Ok(None);
        };
        let path = match (angle.is_empty(), z.is_empty()) {
            (true, _) if x.is_empty() && y.is_empty() && z.is_empty() => {
                return Err(EngineError::invalid("an array needs a move (x, y, z) or an angle"));
            }
            (true, _) => ArrayPath::Linear { x, y, z },
            (false, true) => ArrayPath::Radial { x, y, angle },
            (false, false) => return Err(EngineError::invalid("a radial array does not move up (z)")),
        };
        Ok(Some(PieceArray { path, count, extent: self.extent }))
    }
}

impl Command for ComponentPieceArray {
    const NAME: &'static str = "component_piece_array";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let array = self.array()?.map(Box::new);
        edit_def(s, &self.type_ref, &[], |def| {
            let Some(item) = def.items.get_mut(self.index) else {
                return Err(EngineError::not_found(format!("no piece {}", self.index)));
            };
            item.array = array;
            Ok(())
        })?;
        Ok(json!({ "index": self.index }))
    }
}

/// Put a component inside another as a piece (a handle on a door, chairs
/// around a table), or change one put in before (`index`). The piece keeps a
/// copy of the other component with the values of the type given; name that
/// type again in `component` to take a new copy after it changed. Its place,
/// rotation and the values of its parameters are numbers or expressions over
/// the parameters and reference planes of the component holding it. Repeat
/// it with `component_piece_array`; `component_piece_set` names it, gives it
/// a condition or a material for its pieces without one, and
/// `component_piece_delete` removes it.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceNest {
    /// A type of the component that holds the piece: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The type of the component put in: id or name (needed for a new piece).
    #[serde(default)]
    pub component: Option<Ref>,
    /// The piece to change (default: a new one).
    #[serde(default)]
    pub index: Option<usize>,
    /// Name (default: the component's).
    #[serde(default)]
    pub name: Option<String>,
    /// Where its origin stands along X, meters (default 0).
    #[serde(default)]
    pub x: Option<ExprArg>,
    /// Where its origin stands along Y, meters (default 0).
    #[serde(default)]
    pub y: Option<ExprArg>,
    /// Where its origin stands up, meters (default 0).
    #[serde(default)]
    pub z: Option<ExprArg>,
    /// Degrees turned counter-clockwise about its origin (default 0).
    #[serde(default)]
    pub rotation: Option<ExprArg>,
    /// Values for its number, length, angle and yes/no parameters, by name:
    /// numbers or expressions; null puts back the copy's own value.
    #[serde(default)]
    pub params: std::collections::BTreeMap<String, Option<ExprArg>>,
}

/// A copy of the component of type `r` to put inside the component `holder`.
fn nested_copy(s: &Session, r: &Ref, holder: &str) -> Result<(String, ComponentDef)> {
    let p = s.project();
    let id = refs::element_type(p, r)?;
    let Some(cc_core::TypeData::Component { component, def }) = p.element_type(id).map(|t| &t.data) else {
        return Err(EngineError::invalid("not a component type"));
    };
    if component == holder {
        return Err(EngineError::invalid("a component cannot hold itself"));
    }
    if def.kind.is_2d() {
        return Err(EngineError::invalid("title blocks and detail components do not go inside a component"));
    }
    let mut def = def.clone();
    // Every value may be given by the holder; what a click, a service or a wall does is the holder's.
    def.params.iter_mut().for_each(|p| p.instance = true);
    def.actions.clear();
    def.connectors.clear();
    Ok((component.clone(), def))
}

impl Command for ComponentPieceNest {
    const NAME: &'static str = "component_piece_nest";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let holder = {
            let p = s.project();
            let id = refs::element_type(p, &self.type_ref)?;
            match p.element_type(id).map(|t| &t.data) {
                Some(cc_core::TypeData::Component { component, .. }) => component.clone(),
                _ => return Err(EngineError::invalid("not a component type")),
            }
        };
        let copy = self.component.as_ref().map(|r| nested_copy(s, r, &holder)).transpose()?;
        let text = |e: &Option<ExprArg>| e.as_ref().map(ExprArg::text).transpose();
        let place = [text(&self.x)?, text(&self.y)?, text(&self.z)?, text(&self.rotation)?];
        let mut params = Vec::new();
        for (name, value) in &self.params {
            params.push((name.clone(), text(value)?));
        }
        let index = edit_def(s, &self.type_ref, &[], |def| {
            let index = match (self.index, &copy) {
                (Some(i), _) => i,
                (None, None) => return Err(EngineError::invalid("give the `component` to put in")),
                (None, Some((component, copied))) => {
                    let taken = |n: &str| def.items.iter().any(|i| i.name == n);
                    let name = match taken(component) {
                        false => component.clone(),
                        true => (2..).map(|i| format!("{component} {i}")).find(|n| !taken(n)).unwrap_or_default(),
                    };
                    let zero = || "0".to_string();
                    def.items.push(ComponentItem {
                        name,
                        shape: ComponentShape::Nested(Box::new(cc_core::NestedComponent {
                            component: component.clone(),
                            def: Box::new(copied.clone()),
                            x: zero(),
                            y: zero(),
                            z: zero(),
                            rotation: zero(),
                            params: Default::default(),
                        })),
                        material: String::new(),
                        in_plan: true,
                        void: false,
                        plan_only: false,
                        detail: Default::default(),
                        visible: String::new(),
                        array: None,
                    });
                    def.items.len() - 1
                }
            };
            let Some(item) = def.items.get_mut(index) else {
                return Err(EngineError::not_found(format!("no piece {index}")));
            };
            if let Some(n) = self.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                item.name = n.to_string();
            }
            let ComponentShape::Nested(nested) = &mut item.shape else {
                return Err(EngineError::invalid("this piece is not a component"));
            };
            if let (Some(_), Some((component, copied))) = (self.index, copy) {
                nested.component = component;
                *nested.def = copied;
                // Values for parameters the new copy does not have go.
                let kept = &nested.def;
                nested.params.retain(|n, _| kept.param(n).is_some_and(|p| !p.kind.is_text()));
            }
            let [x, y, z, rotation] = place;
            let slots = [&mut nested.x, &mut nested.y, &mut nested.z, &mut nested.rotation];
            for (slot, value) in slots.into_iter().zip([x, y, z, rotation]) {
                if let Some(v) = value {
                    *slot = v;
                }
            }
            for (name, value) in params {
                match nested.def.param(&name) {
                    None => {
                        return Err(EngineError::not_found(format!(
                            "'{}' has no parameter '{name}'",
                            nested.component
                        )));
                    }
                    Some(p) if p.kind.is_text() => {
                        return Err(EngineError::invalid(format!(
                            "'{name}' is not a number: the copy keeps its value"
                        )));
                    }
                    Some(_) => {}
                }
                match value {
                    Some(v) => nested.params.insert(name, v),
                    None => nested.params.remove(&name),
                };
            }
            Ok(index)
        })?;
        Ok(json!({ "index": index }))
    }
}

/// Where an extrusion ends, as an expression: `start + depth`, read back
/// plainly when the depth was written as `end - start`.
pub fn depth_end(start: &str, depth: &str) -> String {
    if start.trim() == "0" {
        return depth.to_string();
    }
    let suffix = format!(" - {start}");
    let wrapped = format!(" - ({start})");
    if let Some(end) = depth.strip_suffix(&suffix).or_else(|| depth.strip_suffix(&wrapped)) {
        let end = end.trim();
        return end.strip_prefix('(').and_then(|e| e.strip_suffix(')')).unwrap_or(end).to_string();
    }
    format!("({start}) + ({depth})")
}

/// Remove a piece of a component (it may be left with none while it is shaped).
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceDelete {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The piece's index.
    pub index: usize,
}

impl Command for ComponentPieceDelete {
    const NAME: &'static str = "component_piece_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        edit_def(s, &self.type_ref, &[], |def| {
            if self.index >= def.items.len() {
                return Err(EngineError::not_found(format!("no piece {}", self.index)));
            }
            let gone = def.items.remove(self.index);
            def.piece_renamed(&gone.name, None);
            Ok(())
        })?;
        Ok(json!({ "deleted": self.index }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depths_read_back_their_end() {
        assert_eq!(depth_expr("0", "Top"), "Top");
        assert_eq!(depth_expr("Base", "Top"), "Top - Base");
        assert_eq!(depth_expr("Base + 0.1", "Top"), "Top - (Base + 0.1)");
        assert_eq!(depth_end("Base", "Top - Base"), "Top");
        assert_eq!(depth_end("Base + 0.1", "Top - (Base + 0.1)"), "Top");
        assert_eq!(depth_end("0", "0.5"), "0.5");
        assert_eq!(depth_end("0.2", "0.5"), "(0.2) + (0.5)");
    }
}
