//! Finished pieces of a component moved, copied, mirrored and stretched
//! (issue #716). The values of a piece are expressions, so each one is
//! rewritten: a number becomes another number, and a plane's name keeps
//! following it (`Left` moved 0.1 is `Left + 0.1`).

use super::component::{edit_def, number};
use super::component_piece::{ExprArg, depth_end, depth_expr, is_simple};
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use cc_core::component::{ProfilePoint, SketchPlane, WALL_THICKNESS};
use cc_core::component_array::ArrayPath;
use cc_core::{ComponentDef, ComponentItem, ComponentShape, PlaneAxis, expr};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Faces closer than this are one, meters.
const SAME: f64 = 1e-6;
/// The thickness of the host wall while a component is shaped.
const PREVIEW_WALL: f64 = 0.15;

/// `v` rounded to the micrometer, as an expression.
fn um(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    number(if r == 0.0 { 0.0 } else { r })
}

fn parsed(e: &str) -> Option<f64> {
    e.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// `e` in parentheses, unless it is one name or number.
fn wrapped(e: &str) -> String {
    if is_simple(e.trim()) { e.trim().to_string() } else { format!("({})", e.trim()) }
}

/// `e + d`, folded into the number `e` is or ends with.
fn sum(e: &str, d: f64) -> String {
    let e = e.trim();
    if d.abs() < 1e-12 {
        return e.to_string();
    }
    if let Some(v) = parsed(e) {
        return um(v + d);
    }
    // Comparisons bind looser than a sum.
    if e.contains(['<', '>', '=', '!']) {
        return sum_of(&wrapped(e), d);
    }
    for (mark, sign) in [(" + ", 1.0), (" - ", -1.0)] {
        if let Some((head, tail)) = e.rsplit_once(mark)
            && head.ends_with(|c: char| expr::is_ident_char(c) || c == ')')
            && tail.chars().all(|c| c.is_ascii_digit() || c == '.')
            && let Some(v) = parsed(tail)
        {
            return sum_of(head.trim(), sign * v + d);
        }
    }
    sum_of(e, d)
}

fn sum_of(e: &str, d: f64) -> String {
    let n = um(d.abs());
    if n == "0" {
        e.to_string()
    } else if d > 0.0 {
        format!("{e} + {n}")
    } else {
        format!("{e} - {n}")
    }
}

/// `-e`, written plainly when `e` is a number, a product or the opposite of one.
fn opposite(e: &str) -> String {
    let e = e.trim();
    if let Some(v) = parsed(e) {
        return um(-v);
    }
    let product = |e: &str| !e.is_empty() && e.chars().all(|c| expr::is_ident_char(c) || ". */".contains(c));
    match e.strip_prefix('-').map(str::trim) {
        Some(rest) if product(rest) => rest.to_string(),
        _ if product(e) => format!("-{e}"),
        _ => format!("-({e})"),
    }
}

/// Where the coordinate `e` lands mirrored about `at`.
fn mirrored(e: &str, at: &str) -> String {
    let (e, at) = (e.trim(), at.trim());
    match parsed(at) {
        _ if e == at => e.to_string(),
        Some(m) => match parsed(e) {
            Some(v) => um(2.0 * m - v),
            None => sum(&opposite(e), 2.0 * m),
        },
        None => format!("2 * {} - {}", wrapped(at), wrapped(e)),
    }
}

/// Where a piece from `offset` ends, when its `depth` is written from it
/// (`Top - Base`); a depth of its own (`Height`) stays as it is.
fn written_end(offset: &str, depth: &str) -> Option<String> {
    let start = offset.trim();
    let linked = [format!(" - {start}"), format!(" - ({start})")].iter().any(|s| depth.trim().ends_with(s.as_str()));
    (linked && parsed(start).is_none()).then(|| depth_end(offset, depth))
}

/// The sketch coordinate `axis` is on `plane`: U, V or the plane's normal.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Along {
    U,
    V,
    Normal,
}

fn along(plane: SketchPlane, axis: PlaneAxis) -> Along {
    match axis.in_view(plane) {
        Some(true) => Along::U,
        Some(false) => Along::V,
        None => Along::Normal,
    }
}

/// Change every coordinate of `points` along U (`along_u`) or V.
fn each(points: &mut [ProfilePoint], along_u: bool, f: &dyn Fn(&str) -> String) {
    for p in points {
        let c = if along_u { &mut p.u } else { &mut p.v };
        *c = f(c);
        if let Some(e) = &mut p.ellipse {
            let c = if along_u { &mut e.u } else { &mut e.v };
            *c = f(c);
        }
        if let Some(b) = &mut p.bezier {
            for c in if along_u { [&mut b.u1, &mut b.u2] } else { [&mut b.v1, &mut b.v2] } {
                *c = f(c);
            }
        }
    }
}

/// Mirror `points` about the line u = `at` (`along_u`) or v = `at`: arcs
/// bulge to the other side of their direction of travel.
fn mirror_points(points: &mut [ProfilePoint], along_u: bool, at: &str) {
    each(points, along_u, &|e| mirrored(e, at));
    for p in points {
        if !p.radius.trim().is_empty() {
            p.radius = opposite(&p.radius);
        }
        if let Some(e) = &mut p.ellipse {
            e.clockwise = !e.clockwise;
            if !e.rotation.trim().is_empty() {
                e.rotation = opposite(&e.rotation);
            }
        }
    }
}

/// Move `item` by `d` along the axis.
fn shift(item: &mut ComponentItem, axis: PlaneAxis, d: f64) -> Result<()> {
    if d == 0.0 {
        return Ok(());
    }
    let add = |e: &mut String| *e = sum(e, d);
    let points = |list: &mut Vec<ProfilePoint>, u: bool| each(list, u, &|e| sum(e, d));
    // The far end moves with the near one, whatever planes they follow.
    let ends = |offset: &mut String, depth: &mut String| {
        let end = written_end(offset, depth);
        add(offset);
        if let Some(end) = end {
            *depth = depth_expr(offset, &sum(&end, d));
        }
    };
    match &mut item.shape {
        ComponentShape::Box { x, y, z, .. } | ComponentShape::Cylinder { x, y, z, .. } => {
            add(pick(axis, x, y, z));
        }
        ComponentShape::Extrusion { points, z, .. } => match axis {
            PlaneAxis::X => points.iter_mut().for_each(|p| add(&mut p.0)),
            PlaneAxis::Y => points.iter_mut().for_each(|p| add(&mut p.1)),
            PlaneAxis::Z => add(z),
        },
        ComponentShape::Profile { plane, points: pts, offset, depth } => match along(*plane, axis) {
            Along::Normal => ends(offset, depth),
            a => points(pts, a == Along::U),
        },
        ComponentShape::Revolution { plane, points: pts, offset, axis: line, .. } => match along(*plane, axis) {
            Along::Normal => add(offset),
            a => {
                points(pts, a == Along::U);
                if a == Along::U {
                    add(line);
                }
            }
        },
        ComponentShape::Sweep { plane, path, offset, .. } => match along(*plane, axis) {
            Along::Normal => add(offset),
            a => points(path, a == Along::U),
        },
        ComponentShape::Blend { plane, bottom, top, offset, depth } => match along(*plane, axis) {
            Along::Normal => ends(offset, depth),
            a => {
                points(bottom, a == Along::U);
                points(top, a == Along::U);
            }
        },
        ComponentShape::Mesh { vertices, .. } => {
            let k = index(axis);
            for v in std::sync::Arc::make_mut(vertices) {
                v[k] += d;
            }
        }
        ComponentShape::Nested(n) => add(pick(axis, &mut n.x, &mut n.y, &mut n.z)),
        ComponentShape::Script { .. } => return Err(scripted()),
    }
    if let Some(array) = &mut item.array
        && let ArrayPath::Radial { x, y, .. } = &mut array.path
    {
        match axis {
            PlaneAxis::X => add(x),
            PlaneAxis::Y => add(y),
            PlaneAxis::Z => {}
        }
    }
    Ok(())
}

fn scripted() -> EngineError {
    EngineError::invalid("a script places its own pieces: change its source")
}

fn index(axis: PlaneAxis) -> usize {
    match axis {
        PlaneAxis::X => 0,
        PlaneAxis::Y => 1,
        PlaneAxis::Z => 2,
    }
}

fn pick<'a>(axis: PlaneAxis, x: &'a mut String, y: &'a mut String, z: &'a mut String) -> &'a mut String {
    match axis {
        PlaneAxis::X => x,
        PlaneAxis::Y => y,
        PlaneAxis::Z => z,
    }
}

/// Mirror `item` about the plane `axis` = `at`, which is at `value` now.
fn mirror(item: &mut ComponentItem, axis: PlaneAxis, at: &str, value: f64) -> Result<()> {
    // A start and a size: the mirrored far end is the new start.
    let ends = |offset: &mut String, depth: &mut String| {
        if let Some(end) = written_end(offset, depth) {
            let (start, end) = (mirrored(&end, at), mirrored(offset, at));
            *depth = depth_expr(&start, &end);
            *offset = start;
        } else {
            let end = match (parsed(offset), parsed(depth)) {
                (Some(o), Some(d)) => um(o + d),
                _ => depth_end(offset, depth),
            };
            *offset = mirrored(&end, at);
        }
    };
    let turned_back = |angle: &mut String| {
        if parsed(angle).is_none_or(|a| a.abs() < 360.0) {
            *angle = opposite(angle);
        }
    };
    match &mut item.shape {
        ComponentShape::Box { x, y, z, width, depth, height } => {
            ends(pick(axis, x, y, z), pick(axis, width, depth, height));
        }
        ComponentShape::Cylinder { x, y, z, height, .. } => match axis {
            PlaneAxis::X => *x = mirrored(x, at),
            PlaneAxis::Y => *y = mirrored(y, at),
            PlaneAxis::Z => ends(z, height),
        },
        ComponentShape::Extrusion { points, z, height } => match axis {
            PlaneAxis::X => points.iter_mut().for_each(|p| p.0 = mirrored(&p.0, at)),
            PlaneAxis::Y => points.iter_mut().for_each(|p| p.1 = mirrored(&p.1, at)),
            PlaneAxis::Z => ends(z, height),
        },
        ComponentShape::Profile { plane, points, offset, depth } => match along(*plane, axis) {
            Along::Normal => ends(offset, depth),
            a => mirror_points(points, a == Along::U, at),
        },
        ComponentShape::Revolution { plane, points, offset, axis: line, angle } => match along(*plane, axis) {
            Along::Normal => {
                *offset = mirrored(offset, at);
                turned_back(angle);
            }
            Along::U => {
                mirror_points(points, true, at);
                *line = mirrored(line, at);
                turned_back(angle);
            }
            Along::V => mirror_points(points, false, at),
        },
        ComponentShape::Sweep { plane, path, offset, profile } => match along(*plane, axis) {
            // The section's V is the plane's normal, its U the left of the path.
            Along::Normal => {
                *offset = mirrored(offset, at);
                mirror_points(profile, false, "0");
            }
            a => {
                mirror_points(path, a == Along::U, at);
                mirror_points(profile, true, "0");
            }
        },
        ComponentShape::Blend { plane, bottom, top, offset, depth } => match along(*plane, axis) {
            Along::Normal => {
                ends(offset, depth);
                std::mem::swap(bottom, top);
            }
            a => {
                mirror_points(bottom, a == Along::U, at);
                mirror_points(top, a == Along::U, at);
            }
        },
        ComponentShape::Mesh { vertices, faces } => {
            let k = index(axis);
            for v in std::sync::Arc::make_mut(vertices) {
                v[k] = 2.0 * value - v[k];
            }
            std::sync::Arc::make_mut(faces).iter_mut().for_each(|f| f.reverse());
        }
        ComponentShape::Nested(_) => {
            return Err(EngineError::invalid("a component inside this one cannot be mirrored: mirror its own pieces"));
        }
        ComponentShape::Script { .. } => return Err(scripted()),
    }
    if let Some(array) = &mut item.array {
        match (&mut array.path, axis) {
            (ArrayPath::Linear { x, y, z }, _) => {
                let step = pick(axis, x, y, z);
                if !step.trim().is_empty() {
                    *step = opposite(step);
                }
            }
            (ArrayPath::Radial { .. }, PlaneAxis::Z) => {}
            (ArrayPath::Radial { x, y, angle }, _) => {
                let center = if axis == PlaneAxis::X { x } else { y };
                *center = mirrored(if center.trim().is_empty() { "0" } else { center }, at);
                *angle = opposite(angle);
            }
        }
    }
    Ok(())
}

/// The value of `e` with the type's own parameters.
fn value_in(def: &ComponentDef, e: &str) -> Option<f64> {
    let scope = def.scope(&Default::default(), &[(WALL_THICKNESS, PREVIEW_WALL)]);
    expr::eval(e, &|n: &str| scope.get(n)).ok().filter(|v| v.is_finite())
}

/// The start and the size of a piece along `axis`, if it has them as two values.
fn extent(shape: &mut ComponentShape, axis: PlaneAxis) -> Option<(&mut String, &mut String)> {
    match shape {
        ComponentShape::Box { x, y, z, width, depth, height } => {
            Some((pick(axis, x, y, z), pick(axis, width, depth, height)))
        }
        ComponentShape::Cylinder { z, height, .. } | ComponentShape::Extrusion { z, height, .. }
            if axis == PlaneAxis::Z =>
        {
            Some((z, height))
        }
        ComponentShape::Profile { plane, offset, depth, .. } | ComponentShape::Blend { plane, offset, depth, .. }
            if along(*plane, axis) == Along::Normal =>
        {
            Some((offset, depth))
        }
        _ => None,
    }
}

/// The straight sides of an extrusion's outline square to a sketch axis:
/// each with its value along that axis and its two points.
fn sides(def: &ComponentDef, points: &[ProfilePoint], along_u: bool) -> Vec<(f64, [usize; 2])> {
    let n = points.len();
    let curved = |i: usize| points.get(i).is_some_and(|p| p.ellipse.is_some() || p.bezier.is_some());
    let at = |i: usize| points.get(i).and_then(|p| value_in(def, if along_u { &p.u } else { &p.v }));
    (0..n)
        .filter_map(|i| {
            let j = (i + 1) % n;
            // The curves beside it would not follow it.
            if curved(i) || curved(j) || curved((i + n - 1) % n) || !points[i].radius.trim().is_empty() {
                return None;
            }
            let (a, b) = (at(i)?, at(j)?);
            ((a - b).abs() < SAME).then_some((a, [i, j]))
        })
        .collect()
}

/// The flat faces of piece `index` that `component_piece_stretch` moves:
/// the axis each is square to and where it stands on it, meters.
pub fn piece_faces(def: &ComponentDef, index: usize) -> Vec<(PlaneAxis, f64)> {
    let Some(item) = def.items.get(index) else { return Vec::new() };
    let mut shape = item.shape.clone();
    let mut out: Vec<(PlaneAxis, f64)> = Vec::new();
    for axis in PlaneAxis::ALL {
        let mut found = Vec::new();
        if let Some((start, size)) = extent(&mut shape, axis) {
            if let (Some(s), Some(d)) = (value_in(def, start), value_in(def, size)) {
                found.extend([s, s + d]);
            }
        } else if let ComponentShape::Profile { plane, points, .. } = &item.shape {
            found.extend(sides(def, points, along(*plane, axis) == Along::U).into_iter().map(|(at, _)| at));
        }
        for at in found {
            if !out.iter().any(|(a, v)| *a == axis && (v - at).abs() < SAME) {
                out.push((axis, at));
            }
        }
    }
    out
}

fn axis_named(name: &str) -> Result<PlaneAxis> {
    match name.trim().to_ascii_lowercase().as_str() {
        "x" => Ok(PlaneAxis::X),
        "y" => Ok(PlaneAxis::Y),
        "z" => Ok(PlaneAxis::Z),
        other => Err(EngineError::invalid(format!("'{other}' is not an axis: x, y or z"))),
    }
}

pub fn axis_name(axis: PlaneAxis) -> &'static str {
    match axis {
        PlaneAxis::X => "x",
        PlaneAxis::Y => "y",
        PlaneAxis::Z => "z",
    }
}

/// Run `change` on each of `pieces`, or on copies of them added after the
/// others; gives the indices of the pieces changed.
fn on_pieces(
    def: &mut ComponentDef,
    pieces: &[usize],
    copy: bool,
    change: impl Fn(&mut ComponentItem) -> Result<()>,
) -> Result<Vec<usize>> {
    let mut wanted: Vec<usize> = pieces.to_vec();
    wanted.sort_unstable();
    wanted.dedup();
    if wanted.is_empty() {
        return Err(EngineError::invalid("no pieces given"));
    }
    let mut out = Vec::new();
    for i in wanted {
        let Some(item) = def.items.get_mut(i) else {
            return Err(EngineError::not_found(format!("no piece {i}")));
        };
        if copy {
            let mut made = item.clone();
            change(&mut made)?;
            out.push(def.items.len());
            def.items.push(made);
        } else {
            change(item)?;
            out.push(i);
        }
    }
    Ok(out)
}

/// Move pieces of a component by `dx`, `dy`, `dz`, or, with `copy`, leave
/// them and add copies there. A value that is an expression keeps following
/// it (`Left` becomes `Left + 0.1`).
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceMove {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The pieces' indices (from `component_get`).
    pub pieces: Vec<usize>,
    /// Along X, meters.
    #[serde(default)]
    pub dx: f64,
    /// Along Y, meters.
    #[serde(default)]
    pub dy: f64,
    /// Along Z, meters.
    #[serde(default)]
    pub dz: f64,
    /// Add moved copies and keep the pieces where they are.
    #[serde(default)]
    pub copy: bool,
}

impl Command for ComponentPieceMove {
    const NAME: &'static str = "component_piece_move";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let by = [
            (PlaneAxis::X, refs::finite(self.dx, "dx")?),
            (PlaneAxis::Y, refs::finite(self.dy, "dy")?),
            (PlaneAxis::Z, refs::finite(self.dz, "dz")?),
        ];
        let pieces = edit_def(s, &self.type_ref, &[], |def| {
            on_pieces(def, &self.pieces, self.copy, |item| by.iter().try_for_each(|(axis, d)| shift(item, *axis, *d)))
        })?;
        Ok(json!({ "pieces": pieces }))
    }
}

/// Mirror pieces of a component about a reference `plane`, or about the
/// plane at `at` on an `axis`; with `copy`, leave them and add mirrored
/// copies. Mirrored about a plane, the pieces follow it as it moves.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceMirror {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The pieces' indices (from `component_get`).
    pub pieces: Vec<usize>,
    /// A reference plane by name (`CenterX`, `CenterY` and `Base` are always there).
    #[serde(default)]
    pub plane: Option<String>,
    /// Without `plane`: the axis the mirror is square to, `x`, `y` or `z`.
    #[serde(default)]
    pub axis: Option<String>,
    /// With `axis`: where the mirror stands on it, a number or an expression (default 0).
    #[serde(default)]
    pub at: Option<ExprArg>,
    /// Add mirrored copies and keep the pieces where they are.
    #[serde(default)]
    pub copy: bool,
}

impl Command for ComponentPieceMirror {
    const NAME: &'static str = "component_piece_mirror";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let given = self.at.as_ref().map(ExprArg::text).transpose()?;
        let pieces = edit_def(s, &self.type_ref, &[], |def| {
            let (axis, at) = match (&self.plane, &self.axis) {
                (Some(name), None) if given.is_none() => {
                    let plane =
                        def.ref_plane(name).ok_or_else(|| EngineError::not_found(format!("no plane '{name}'")))?;
                    let origin = cc_core::component_ref::ORIGIN_PLANES.iter().any(|(n, _)| *n == plane.name);
                    (plane.axis, if origin { "0".to_string() } else { plane.name.clone() })
                }
                (None, Some(axis)) => (axis_named(axis)?, given.clone().unwrap_or_else(|| "0".into())),
                _ => return Err(EngineError::invalid("give a plane, or an axis and where the mirror stands on it")),
            };
            let value =
                value_in(def, &at).ok_or_else(|| EngineError::invalid(format!("'{at}' does not give a number")))?;
            on_pieces(def, &self.pieces, self.copy, |item| mirror(item, axis, &at, value))
        })?;
        Ok(json!({ "pieces": pieces }))
    }
}

/// Move one flat face of a piece, as dragging its handle does: an end of an
/// extrusion, a blend, a box or a cylinder, or the straight sides of an
/// extrusion's outline that stand at `from` on `axis`. The rest of the
/// piece stays, and the face cannot pass the next one.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComponentPieceStretch {
    /// A type of the component: id or name.
    #[serde(rename = "type")]
    pub type_ref: Ref,
    /// The piece's index (from `component_get`).
    pub index: usize,
    /// The axis the face is square to: `x`, `y` or `z`.
    pub axis: String,
    /// Where the face stands on the axis now, meters.
    pub from: f64,
    /// Where it goes: a number, or an expression (a plane's name locks it there).
    pub to: ExprArg,
}

impl Command for ComponentPieceStretch {
    const NAME: &'static str = "component_piece_stretch";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let axis = axis_named(&self.axis)?;
        let from = refs::finite(self.from, "from")?;
        let to = self.to.text()?;
        edit_def(s, &self.type_ref, &[], |def| {
            let Some(item) = def.items.get(self.index) else {
                return Err(EngineError::not_found(format!("no piece {}", self.index)));
            };
            let goal =
                value_in(def, &to).ok_or_else(|| EngineError::invalid(format!("'{to}' does not give a number")))?;
            let passed = || EngineError::invalid("the face would reach or pass another one of the piece");
            let missing = || {
                let faces: Vec<String> = piece_faces(def, self.index)
                    .iter()
                    .map(|(a, v)| format!("{} = {}", axis_name(*a), um(*v)))
                    .collect();
                EngineError::invalid(match faces.is_empty() {
                    true => "this piece has no faces to stretch".to_string(),
                    false => format!("no face at {} = {from}; it has {}", axis_name(axis), faces.join(", ")),
                })
            };
            let mut shape = item.shape.clone();
            if let Some((start, size)) = extent(&mut shape, axis) {
                let (Some(a), Some(d)) = (value_in(def, start), value_in(def, size)) else { return Err(missing()) };
                let b = a + d;
                let end = match (parsed(start), parsed(size)) {
                    (Some(a), Some(d)) => um(a + d),
                    _ => depth_end(start, size),
                };
                let (near, far, low, high) = if (a - from).abs() < SAME {
                    (to.clone(), end, goal, b)
                } else if (b - from).abs() < SAME {
                    (start.clone(), to.clone(), a, goal)
                } else {
                    return Err(missing());
                };
                if (high - low) * d.signum() < SAME {
                    return Err(passed());
                }
                *size = match (parsed(&near), parsed(&far)) {
                    (Some(a), Some(b)) => um(b - a),
                    _ => depth_expr(&near, &far),
                };
                *start = near;
            } else if let ComponentShape::Profile { plane, points, .. } = &mut shape {
                let along_u = along(*plane, axis) == Along::U;
                let mut moved: Vec<usize> = sides(def, points, along_u)
                    .into_iter()
                    .filter(|(at, _)| (at - from).abs() < SAME)
                    .flat_map(|(_, ends)| ends)
                    .collect();
                moved.sort_unstable();
                moved.dedup();
                if moved.is_empty() {
                    return Err(missing());
                }
                for (i, p) in points.iter().enumerate().filter(|(i, _)| !moved.contains(i)) {
                    let Some(other) = value_in(def, if along_u { &p.u } else { &p.v }) else {
                        return Err(EngineError::invalid(format!("point {i} has no value")));
                    };
                    // One at the same place, not on the side, stays there.
                    let before = other - from;
                    if before.abs() > SAME && before * (other - goal) < SAME * before.abs() {
                        return Err(passed());
                    }
                }
                for i in moved {
                    if let Some(p) = points.get_mut(i) {
                        *(if along_u { &mut p.u } else { &mut p.v }) = to.clone();
                    }
                }
            } else {
                return Err(missing());
            }
            if let Some(item) = def.items.get_mut(self.index) {
                item.shape = shape;
            }
            Ok(())
        })?;
        Ok(json!({ "index": self.index }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_are_rewritten_plainly() {
        assert_eq!(sum("0.1", 0.2), "0.3");
        assert_eq!(sum("Left", 0.1), "Left + 0.1");
        assert_eq!(sum("Left + 0.1", 0.05), "Left + 0.15");
        assert_eq!(sum("Left + 0.1", -0.1), "Left");
        assert_eq!(sum("Left - 0.1", -0.1), "Left - 0.2");
        assert_eq!(sum("A * (B + 0.1)", 0.1), "A * (B + 0.1) + 0.1");
        assert_eq!(sum("A < 1", 0.1), "(A < 1) + 0.1");
        assert_eq!(opposite("Width/2"), "-Width/2");
        assert_eq!(opposite("-Width/2"), "Width/2");
        assert_eq!(opposite("Left + 0.1"), "-(Left + 0.1)");
        assert_eq!(mirrored("0.2", "0.5"), "0.8");
        assert_eq!(mirrored("Left", "Left"), "Left");
        assert_eq!(mirrored("0.2", "Left"), "2 * Left - 0.2");
        assert_eq!(mirrored("-Width/2", "0"), "Width/2");
    }
}
