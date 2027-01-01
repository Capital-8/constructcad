//! Area plans: area schemes, the area boundary lines and areas of a
//! scheme, and area plans (floor plans that show a scheme's areas filled in
//! color). See [`cc_core::area`].

use super::{add_element, created, edit};
use crate::error::{EngineError, Result};
use crate::refs::{self, Point, Ref, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::area::{Area, AreaBoundary, AreaScheme, DEFAULT_SCHEMES, MAX_SCHEMES, MAX_TEXT};
use cc_core::room_colors::MAX_LEGEND_OFFSET;
use cc_core::{AreaSchemeId, Category, EditCtx, ElementKind, ElementType, ElementTypeId, LevelId, Project, TypeData};
use cc_core::{View, ViewId, ViewKind};
use glam::DVec2;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The area scheme `r` names (id or name).
pub fn scheme(p: &Project, r: &Ref) -> Result<AreaSchemeId> {
    let found = match r {
        Ref::Id(id) => p.area_scheme(AreaSchemeId(*id)),
        Ref::Name(name) => p.area_scheme_named(name),
    };
    found.map(|s| s.id).ok_or_else(|| EngineError::not_found("no such area scheme (see `area_schemes_list`)"))
}

fn scheme_json(p: &Project, s: &AreaScheme) -> Value {
    let count =
        |c: Category| p.elements.values().filter(|e| e.category() == c && Project::scheme_of(e) == Some(s.id)).count();
    let plans = p.views.values().filter(|v| v.kind.area_scheme() == Some(s.id)).count();
    json!({
        "id": s.id.0,
        "name": s.name,
        "description": s.description,
        "areas": count(Category::Area),
        "boundaries": count(Category::AreaBoundary),
        "plans": plans,
    })
}

/// A scheme that is valid and whose name no other scheme (but `except`) has.
fn checked(p: &Project, s: &AreaScheme, except: Option<AreaSchemeId>) -> Result<()> {
    if let Some(message) = s.check() {
        return Err(EngineError::invalid(message));
    }
    if p.area_scheme_named(&s.name).is_some_and(|o| Some(o.id) != except) {
        return Err(EngineError::invalid(format!("an area scheme is already named '{}'", s.name.trim())));
    }
    Ok(())
}

/// The project's default schemes (gross building and rentable) when it has
/// none; returns the first scheme.
fn ensure_schemes(e: &mut EditCtx) -> Option<AreaSchemeId> {
    if e.project().area_schemes.is_empty() {
        for key in DEFAULT_SCHEMES {
            let id = AreaSchemeId(e.alloc_id());
            e.area_schemes_mut().push(AreaScheme { id, name: crate::i18n::tr(key), description: String::new() });
        }
    }
    e.project().area_schemes.first().map(|s| s.id)
}

/// The type of `category` (made with the first element when the project has none).
fn type_for(e: &mut EditCtx, category: Category) -> ElementTypeId {
    if let Some(t) = e.project().default_type(category) {
        return t;
    }
    let (name, data) = match category {
        Category::Area => (t!("tpl-type-area"), TypeData::Area {}),
        _ => (t!("tpl-type-area-boundary"), TypeData::AreaBoundary {}),
    };
    let id = ElementTypeId(e.alloc_id());
    e.add_type(ElementType { id, name, data, info: Default::default(), uid: Default::default() })
}

/// The project's area schemes: id, name, description, and how many areas,
/// boundary lines and area plans each has.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaSchemesList {}

impl Command for AreaSchemesList {
    const NAME: &'static str = "area_schemes_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        Ok(p.area_schemes.iter().map(|x| scheme_json(p, x)).collect())
    }
}

/// Add an area scheme: a way of measuring areas (gross, rentable, usable,
/// by a code's rules…) with its own boundary lines, areas and area plans.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaSchemeCreate {
    /// Its name, unique in the project.
    pub name: String,
    /// What it measures.
    #[serde(default)]
    pub description: String,
}

impl Command for AreaSchemeCreate {
    const NAME: &'static str = "area_scheme_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.area_schemes.len() >= MAX_SCHEMES {
            return Err(EngineError::invalid(format!("a project has at most {MAX_SCHEMES} area schemes")));
        }
        let mut x =
            AreaScheme { id: AreaSchemeId(0), name: self.name.trim().to_string(), description: self.description };
        checked(p, &x, None)?;
        edit(s, t!("tx-area-scheme-create"), |e| {
            x.id = AreaSchemeId(e.alloc_id());
            e.area_schemes_mut().push(x.clone());
            Ok(())
        })?;
        let p = s.project();
        Ok(p.area_scheme(x.id).map_or(Value::Null, |x| scheme_json(p, x)))
    }
}

/// Rename an area scheme or change its description.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaSchemeSet {
    /// The scheme: id or name.
    pub scheme: Ref,
    /// A new name, unique in the project.
    #[serde(default)]
    pub name: Option<String>,
    /// A new description.
    #[serde(default)]
    pub description: Option<String>,
}

impl Command for AreaSchemeSet {
    const NAME: &'static str = "area_scheme_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = scheme(p, &self.scheme)?;
        let mut x = p.area_scheme(id).cloned().ok_or_else(|| EngineError::not_found("area scheme"))?;
        if let Some(name) = self.name {
            x.name = name.trim().to_string();
        }
        if let Some(description) = self.description {
            x.description = description;
        }
        checked(p, &x, Some(id))?;
        edit(s, t!("tx-area-scheme-set"), |e| {
            if let Some(slot) = e.area_schemes_mut().iter_mut().find(|s| s.id == id) {
                *slot = x.clone();
            }
            Ok(())
        })?;
        let p = s.project();
        Ok(p.area_scheme(id).map_or(Value::Null, |x| scheme_json(p, x)))
    }
}

/// Delete an area scheme with its areas, boundary lines and area plans.
/// Returns how many of each went.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaSchemeDelete {
    /// The scheme: id or name.
    pub scheme: Ref,
}

impl Command for AreaSchemeDelete {
    const NAME: &'static str = "area_scheme_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = scheme(p, &self.scheme)?;
        let out = p.area_scheme(id).map_or(Value::Null, |x| scheme_json(p, x));
        let elements: Vec<_> =
            p.elements.values().filter(|e| Project::scheme_of(e) == Some(id)).map(|e| e.id).collect();
        let plans: Vec<ViewId> = p.views.values().filter(|v| v.kind.area_scheme() == Some(id)).map(|v| v.id).collect();
        edit(s, t!("tx-area-scheme-delete"), |e| {
            for el in &elements {
                e.remove_element(*el);
            }
            for v in &plans {
                e.remove_view(*v);
            }
            e.area_schemes_mut().retain(|s| s.id != id);
            Ok(())
        })?;
        Ok(out)
    }
}

/// Boundary lines along the outside of the walls of `level`: the loop
/// around the outer faces of the walls that enclose most.
fn outside_of_walls(s: &mut Session, level: LevelId) -> Vec<(DVec2, DVec2)> {
    let p = s.project().clone();
    let geom = s.geometry();
    let outlines: Vec<Vec<DVec2>> = p
        .walls()
        .filter(|(e, _)| e.level == level)
        .filter_map(|(e, _)| geom.walls.get(&e.id))
        .map(|g| {
            let mut ring = g.footprint();
            if let Some(first) = ring.first().copied() {
                ring.push(first);
            }
            ring
        })
        .collect();
    let Some(outline) = cc_geom::outer_boundary(&outlines) else { return Vec::new() };
    let n = outline.len();
    (0..n)
        .map(|i| (outline[i], outline[(i + 1) % n]))
        .filter(|(a, b)| a.distance(*b) >= AreaBoundary::MIN_LENGTH)
        .collect()
}

/// A point inside `ring`: the center of its largest triangle.
fn inside_point(ring: &[DVec2]) -> Option<DVec2> {
    let tri = |t: &[usize; 3]| Some([*ring.get(t[0])?, *ring.get(t[1])?, *ring.get(t[2])?]);
    let triangles: Vec<[DVec2; 3]> = cc_geom::polygon::triangulate(ring).iter().filter_map(tri).collect();
    let size = |t: &[DVec2; 3]| (t[1] - t[0]).perp_dot(t[2] - t[0]).abs();
    let largest = triangles.iter().max_by(|a, b| size(a).total_cmp(&size(b)))?;
    Some((largest[0] + largest[1] + largest[2]) / 3.0)
}

/// Make an area plan of a level: a floor plan that shows the areas and
/// boundary lines of an area scheme, the areas filled in color with their
/// name and area. A project with no area scheme gets the default ones
/// (gross building and rentable). With `from_walls` (the default) and no
/// boundary line of the scheme on the level yet, lines are drawn along the
/// outside of the level's walls, and one area is placed inside them.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaPlanCreate {
    /// Level id or name (default: the lowest level).
    #[serde(default)]
    pub level: Option<Ref>,
    /// The area scheme: id or name (default: the first).
    #[serde(default)]
    pub scheme: Option<Ref>,
    /// The view's name (default: the scheme's and the level's).
    #[serde(default)]
    pub name: Option<String>,
    /// Draw boundary lines along the outside of the level's walls when the
    /// scheme has none there yet.
    #[serde(default = "yes")]
    pub from_walls: bool,
}

fn yes() -> bool {
    true
}

impl Default for AreaPlanCreate {
    fn default() -> Self {
        Self { level: None, scheme: None, name: None, from_walls: true }
    }
}

impl Command for AreaPlanCreate {
    const NAME: &'static str = "area_plan_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let level = refs::level_or_first(p, self.level.as_ref())?;
        let given = self.scheme.as_ref().map(|r| scheme(p, r)).transpose()?;
        if let Some(name) = &self.name
            && (name.trim().is_empty() || name.chars().count() > MAX_TEXT)
        {
            return Err(EngineError::invalid("the name is empty or too long"));
        }
        let has_lines = |p: &Project, scheme: AreaSchemeId| {
            p.elements
                .values()
                .any(|e| e.level == level && matches!(&e.kind, ElementKind::AreaBoundary(l) if l.scheme == scheme))
        };
        let lines = if self.from_walls { outside_of_walls(s, level) } else { Vec::new() };
        let level_name = s.project().level_name(level).to_string();
        let (view, scheme_id) = edit(s, t!("tx-area-plan-create"), |e| {
            let scheme = match given {
                Some(id) => id,
                None => ensure_schemes(e).ok_or_else(|| EngineError::invalid("no area scheme"))?,
            };
            if !has_lines(e.project(), scheme) && !lines.is_empty() {
                let type_id = type_for(e, Category::AreaBoundary);
                for (a, b) in &lines {
                    let line = AreaBoundary { start: *a, end: *b, scheme };
                    add_element(e, level, type_id, ElementKind::AreaBoundary(line));
                }
                // One area inside the lines, so the plan shows the gross area at once.
                let ring: Vec<DVec2> = lines.iter().map(|(a, _)| *a).collect();
                if let Some(inside) = inside_point(&ring) {
                    let type_id = type_for(e, Category::Area);
                    let area = Area { position: inside, scheme, name: t!("area-default-name"), number: "1".into() };
                    add_element(e, level, type_id, ElementKind::Area(area));
                }
            }
            let scheme_name = e.project().area_scheme(scheme).map(|x| x.name.clone()).unwrap_or_default();
            let name = self.name.clone().unwrap_or_else(|| format!("{scheme_name} - {level_name}"));
            let mut kind = ViewKind::floor_plan(level);
            if let ViewKind::FloorPlan { area_scheme, .. } = &mut kind {
                *area_scheme = Some(scheme);
            }
            let id = ViewId(e.alloc_id());
            Ok((e.add_view(View::new(id, &name, 100, kind)), scheme))
        })?;
        Ok(json!({"id": view.0, "scheme": scheme_id.0}))
    }
}

/// Change the legend of an area plan (the color and total area of each area
/// name): show or hide it, move it, or write a title over it. What is not
/// given stays. Returns the legend: `show`, `at` (where it is drawn),
/// `placed` (whether it was moved there) and `title`. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaLegendSet {
    /// The area plan (id or name).
    pub view: Ref,
    /// Draw the legend (an area plan starts with it shown).
    #[serde(default)]
    pub show: Option<bool>,
    /// The legend's top left corner in the plan (`[x, y]`, meters), or `null` for beside the areas.
    #[serde(default, deserialize_with = "refs::nullable", skip_serializing_if = "Option::is_none")]
    pub at: Option<Option<Point>>,
    /// The title over the legend (empty: none).
    #[serde(default)]
    pub title: Option<String>,
}

impl Command for AreaLegendSet {
    const NAME: &'static str = "area_legend_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = refs::view(s.project(), &self.view)?;
        let view = s.project().view(id).filter(|v| v.kind.area_scheme().is_some());
        let mut legend = view
            .map(|v| v.area_legend.clone())
            .ok_or_else(|| EngineError::invalid("only area plans have an area legend (see `area_plan_create`)"))?;
        if let Some(show) = self.show {
            legend.show = show;
        }
        if let Some(at) = self.at {
            legend.at = at.map(point).transpose()?;
            if legend.at.is_some_and(|p| p.abs().max_element() > MAX_LEGEND_OFFSET) {
                return Err(EngineError::invalid("`at` is too far"));
            }
        }
        if let Some(title) = self.title {
            if title.chars().count() > MAX_TEXT {
                return Err(EngineError::invalid(format!("the title is at most {MAX_TEXT} characters")));
            }
            legend.title = title.trim().to_string();
        }
        edit(s, t!("tx-area-legend"), |e| {
            e.view_mut(id).ok_or_else(|| EngineError::not_found("view"))?.area_legend = legend;
            Ok(())
        })?;
        s.view_geometry(id);
        let p = s.project();
        let view = p.view(id).ok_or_else(|| EngineError::not_found("view"))?;
        let l = &view.area_legend;
        let at = l.at.or_else(|| cc_views::area_legend::default_at(p, s.geom_for(id), view));
        Ok(json!({
            "view": id.0,
            "show": l.show,
            "at": at.map(|p| [p.x, p.y]),
            "placed": l.at.is_some(),
            "title": l.title,
        }))
    }
}

/// Draw an area boundary line from `start` to `end` on a level, in an area
/// scheme: the areas of the scheme on either side stop at it. Walls do not
/// bound areas; only these lines do.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaBoundaryCreate {
    /// Start point.
    pub start: Point,
    /// End point.
    pub end: Point,
    /// The area scheme: id or name.
    pub scheme: Ref,
    /// Level id or name (default: the lowest level).
    #[serde(default)]
    pub level: Option<Ref>,
}

impl Command for AreaBoundaryCreate {
    const NAME: &'static str = "area_boundary_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let scheme = scheme(p, &self.scheme)?;
        let line = AreaBoundary { start: point(self.start)?, end: point(self.end)?, scheme };
        if !line.is_valid() {
            return Err(EngineError::invalid("the line has no length"));
        }
        let level = refs::level_or_first(p, self.level.as_ref())?;
        let id = edit(s, t!("tx-area-boundary-create"), |e| {
            let type_id = type_for(e, Category::AreaBoundary);
            Ok(add_element(e, level, type_id, ElementKind::AreaBoundary(line)))
        })?;
        Ok(created(s, id))
    }
}

/// Place an area of a scheme at a point its boundary lines enclose on a
/// level, with a name and a number (default: the next free number of the
/// scheme).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct AreaCreate {
    /// A point inside the area.
    pub point: Point,
    /// The area scheme: id or name.
    pub scheme: Ref,
    /// Level id or name (default: the lowest level).
    #[serde(default)]
    pub level: Option<Ref>,
    /// Default: the area default name.
    #[serde(default)]
    pub name: Option<String>,
    /// Default: the next free number among the scheme's areas.
    #[serde(default)]
    pub number: Option<String>,
}

impl Command for AreaCreate {
    const NAME: &'static str = "area_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let position = point(self.point)?;
        let p = s.project();
        let scheme = scheme(p, &self.scheme)?;
        let level = refs::level_or_first(p, self.level.as_ref())?;
        if cc_geom::ModelGeometry::area_at(p, level, scheme, position).is_none() {
            return Err(EngineError::rejected("the point is not enclosed by area boundary lines of the scheme"));
        }
        let areas = s.geometry().areas.clone();
        let p = s.project();
        let taken = p.elements.values().any(|e| {
            e.level == level
                && matches!(&e.kind, ElementKind::Area(a) if a.scheme == scheme)
                && areas.get(&e.id).is_some_and(|b| cc_geom::polygon::contains(b, position))
        });
        if taken {
            return Err(EngineError::rejected("an area of the scheme is already placed there"));
        }
        let p = s.project();
        let number = self.number.unwrap_or_else(|| {
            crate::defaults::next_number(p.elements.values().filter_map(|e| match &e.kind {
                ElementKind::Area(a) if a.scheme == scheme => Some(a.number.as_str()),
                _ => None,
            }))
        });
        let name = self.name.unwrap_or_else(|| t!("area-default-name"));
        if name.chars().count() > MAX_TEXT || number.chars().count() > MAX_TEXT {
            return Err(EngineError::invalid(format!("names and numbers have at most {MAX_TEXT} characters")));
        }
        let area = Area { position, scheme, name, number };
        let id = edit(s, t!("tx-area-create"), |e| {
            let type_id = type_for(e, Category::Area);
            Ok(add_element(e, level, type_id, ElementKind::Area(area)))
        })?;
        Ok(created(s, id))
    }
}
