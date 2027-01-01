//! The levels a level mark writes: measured from the floors under its point
//! unless the mark sets them.
//!
//! In a plan the finished level is the top of the highest floor of the
//! plan's level under the point (the level itself where there is none); in
//! elevations and sections it is the height of the point. The raw level is
//! the top of that floor's structure (below its finish layers): in sections
//! from the floor whose top the point lies on, on the cut line.
//!
//! With the model's geometry, a plan reads the top of any surface of its
//! level under the point ([`SURFACES`]: floors, roofs, terrain, pads,
//! stairs and ramps), sloped or not, and its slope ([`surface_at`]).

use crate::ModelGeometry;
use crate::polygon;
use crate::solid::Ray;
use cc_core::{Category, ElementId, ElementKind, LevelId, Project, View, ViewKind, level_mark::LevelMark};
use glam::{DVec2, DVec3};

/// The categories whose tops spot dimensions read in plans.
pub const SURFACES: [Category; 6] =
    [Category::Floor, Category::Roof, Category::Topography, Category::Pad, Category::Stair, Category::Ramp];

/// Where rays down onto the surfaces start, meters.
const RAY_TOP: f64 = 1.0e5;

/// The top of a surface under a plan point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    /// The element whose top it is.
    pub element: ElementId,
    /// Its height there (an elevation of the project).
    pub top: f64,
    /// The face's normal there, pointing up.
    pub normal: DVec3,
}

impl Surface {
    /// The slope there (rise over run; 0 on a level face).
    pub fn slope(&self) -> f64 {
        let n = self.normal;
        if n.z.abs() < 1e-9 { f64::INFINITY } else { n.truncate().length() / n.z.abs() }
    }

    /// The plan direction down the slope (unit; none on a level face).
    pub fn downhill(&self) -> Option<DVec2> {
        let d = self.normal.truncate();
        (d.length() > 1e-9).then(|| d.normalize())
    }
}

/// The highest top of a surface of `level` (or of any level) under the plan point `p`.
pub fn surface_at(project: &Project, geom: &ModelGeometry, level: Option<LevelId>, p: DVec2) -> Option<Surface> {
    let ray = Ray { origin: DVec3::new(p.x, p.y, RAY_TOP), dir: DVec3::NEG_Z };
    let mut best: Option<Surface> = None;
    for solid in &geom.solids {
        if solid.secondary || !SURFACES.contains(&solid.category) {
            continue;
        }
        if level.is_some_and(|l| project.element(solid.element).is_none_or(|e| e.level != l)) {
            continue;
        }
        let Some((t, face)) = solid.raycast_face(ray) else { continue };
        let Some(face) = solid.faces.get(face) else { continue };
        let top = RAY_TOP - t;
        if !top.is_finite() || best.is_some_and(|b| b.top >= top) {
            continue;
        }
        let normal = if face.normal.z < 0.0 { -face.normal } else { face.normal };
        best = Some(Surface { element: solid.element, top, normal });
    }
    best
}

/// The raw level under a surface's top: a floor's finish layers taken off.
fn raw_of(project: &Project, s: &Surface) -> Option<f64> {
    let e = project.element(s.element)?;
    if !matches!(e.kind, ElementKind::Floor(_)) {
        return None;
    }
    let finish = project.element_type(e.type_id).map_or(0.0, |t| t.core_range().0);
    (finish > 1e-9).then_some(s.top - finish)
}

/// The east and north coordinates of the plan point `p`: from `origin` (the
/// project origin's), along the site's true north (the project's +Y without a site).
pub fn coordinates(project: &Project, origin: [f64; 2], p: DVec2) -> (f64, f64) {
    let north = project.info.site.as_ref().map_or(DVec2::Y, |s| s.north());
    let east = DVec2::new(north.y, -north.x);
    (origin[0] + p.dot(east), origin[1] + p.dot(north))
}

/// Levels to write, as elevations of the project (the type's datum not added).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkLevels {
    pub finished: f64,
    /// The raw level, when the mark writes one.
    pub raw: Option<f64>,
}

/// Floors closer than this to a section point's height are the ones it lies on.
const ON_FLOOR: f64 = 1e-3;

/// The levels `mark` writes in `view` (none in views without levels: 3D,
/// legends, diagrams…).
pub fn levels(project: &Project, geom: Option<&ModelGeometry>, view: &View, mark: &LevelMark) -> Option<MarkLevels> {
    let (finished, raw) = match &view.kind {
        ViewKind::FloorPlan { level, .. } | ViewKind::CeilingPlan { level, .. } => {
            let surface = geom.and_then(|g| surface_at(project, g, Some(*level), mark.position));
            match (surface, top_floor(project, *level, mark.position)) {
                (Some(s), _) => (s.top, raw_of(project, &s)),
                (None, Some((top, raw))) => (top, raw),
                (None, None) => (project.level_elevation(*level), None),
            }
        }
        ViewKind::Section { .. } | ViewKind::Elevation { .. } => {
            let z = mark.position.y;
            let raw = match (&view.kind, view.projection()) {
                (ViewKind::Section { .. }, Some(proj)) => {
                    let at = proj.origin + proj.right * mark.position.x;
                    floors_at(project, None, at).find(|(top, _)| (top - z).abs() < ON_FLOOR).and_then(|(_, raw)| raw)
                }
                _ => None,
            };
            (z, raw)
        }
        _ => return None,
    };
    let finished = mark.finished.unwrap_or(finished);
    let raw = if mark.show_raw { mark.raw.or(raw) } else { None };
    Some(MarkLevels { finished, raw })
}

/// The top and raw level of the highest floor of `level` under `p`.
fn top_floor(project: &Project, level: LevelId, p: DVec2) -> Option<(f64, Option<f64>)> {
    floors_at(project, Some(level), p).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// Top and raw level (the top of the structure, when finish layers lie on
/// it) of each floor under `p`, of `level` or of any level.
fn floors_at(project: &Project, level: Option<LevelId>, p: DVec2) -> impl Iterator<Item = (f64, Option<f64>)> + '_ {
    project.elements.values().filter_map(move |e| {
        let ElementKind::Floor(f) = &e.kind else { return None };
        if level.is_some_and(|l| l != e.level) {
            return None;
        }
        if !polygon::contains(&f.boundary, p) || f.all_openings().any(|o| polygon::contains(o, p)) {
            return None;
        }
        let top = project.level_elevation(e.level) + f.height_offset;
        let finish = project.element_type(e.type_id).map_or(0.0, |t| t.core_range().0);
        top.is_finite().then_some((top, (finish > 1e-9).then_some(top - finish)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::{Category, Element, ElementId, Floor, ViewId};

    /// The template with its 12 cm slab (3 cm screed over the concrete), 15 cm
    /// above the ground level over a 4 x 4 square, a plan of that level and a
    /// section across the floor looking north along y = 2.
    fn project() -> (Project, LevelId, View, View) {
        let mut p = Project::from_template();
        let level = p.levels[0].id;
        let type_id = p.default_type(Category::Floor).unwrap();
        let square = vec![DVec2::ZERO, DVec2::new(4.0, 0.0), DVec2::new(4.0, 4.0), DVec2::new(0.0, 4.0)];
        let id = ElementId(9999);
        let e = Element {
            id,
            level,
            type_id,
            mark: String::new(),
            comments: String::new(),
            uid: Default::default(),
            kind: ElementKind::Floor(Floor::new(square, 0.15)),
            phase_created: Default::default(),
            phase_demolished: None,
            design_option: None,
            paints: Vec::new(),
            side_finishes: Default::default(),
            plugin_data: Default::default(),
            params: Default::default(),
        };
        p.elements.insert(id, e);
        let plan = View::new(ViewId(9998), "P", 50, ViewKind::floor_plan(level));
        let kind =
            ViewKind::Section { start: DVec2::new(-1.0, 2.0), end: DVec2::new(6.0, 2.0), depth: 10.0, segments: None };
        let section = View::new(ViewId(9997), "S", 50, kind);
        (p, level, plan, section)
    }

    #[test]
    fn plans_measure_the_floor_under_the_point() {
        let (p, level, view, _) = project();
        let z = p.level_elevation(level);
        let mark = LevelMark::new(view.id, DVec2::new(1.0, 1.0));
        let m = levels(&p, None, &view, &mark).unwrap();
        assert!((m.finished - (z + 0.15)).abs() < 1e-9, "{m:?}");
        // The 3 cm screed over the slab's concrete.
        assert!(m.raw.is_some_and(|r| (r - (z + 0.12)).abs() < 1e-9), "{m:?}");
        // Off the floor: the level, no raw level.
        let off = levels(&p, None, &view, &LevelMark::new(view.id, DVec2::new(9.0, 1.0))).unwrap();
        assert_eq!(off, MarkLevels { finished: z, raw: None });
        // Set values win; the raw level can be hidden.
        let set = LevelMark { finished: Some(3.0), show_raw: false, ..mark.clone() };
        assert_eq!(levels(&p, None, &view, &set).unwrap(), MarkLevels { finished: 3.0, raw: None });
        let set = LevelMark { raw: Some(2.9), ..mark };
        assert_eq!(levels(&p, None, &view, &set).unwrap().raw, Some(2.9));
        // No levels in legends.
        let legend = View::new(ViewId(1), "L", 50, ViewKind::Legend { types: Vec::new() });
        assert!(levels(&p, None, &legend, &LevelMark::new(legend.id, DVec2::ZERO)).is_none());
    }

    #[test]
    fn plans_read_any_surface_of_their_level_and_its_slope() {
        let (mut p, level, view, _) = project();
        let z = p.level_elevation(level);
        // With the geometry: the floor's top, flat.
        let geom = ModelGeometry::build(&p);
        let mark = LevelMark::new(view.id, DVec2::new(1.0, 1.0));
        let m = levels(&p, Some(&geom), &view, &mark).unwrap();
        assert!((m.finished - (z + 0.15)).abs() < 1e-9, "{m:?}");
        assert!(m.raw.is_some_and(|r| (r - (z + 0.12)).abs() < 1e-9), "{m:?}");
        let s = surface_at(&p, &geom, Some(level), DVec2::new(1.0, 1.0)).unwrap();
        assert!(s.slope() < 1e-9 && s.downhill().is_none());
        // A surface of the floor's element sloping 1:10 down toward +x, over it:
        // its top and slope are read; a wall's top is not.
        let mut geom = geom;
        let face = |verts: Vec<DVec3>| {
            let n = (verts[1] - verts[0]).cross(verts[2] - verts[0]).normalize();
            crate::solid::Face::new(verts, n)
        };
        let up = |x: f64, y: f64| DVec3::new(x, y, z + 1.0 - x / 10.0);
        let mut slab = crate::solid::Solid::new(ElementId(9999), Category::Floor, [0, 0, 0]);
        slab.faces.push(face(vec![up(0.0, 0.0), up(4.0, 0.0), up(4.0, 4.0), up(0.0, 4.0)]));
        geom.solids.push(slab);
        let mut wall = crate::solid::Solid::new(ElementId(9999), Category::Wall, [0, 0, 0]);
        let high = |x: f64, y: f64| DVec3::new(x, y, z + 5.0);
        wall.faces.push(face(vec![high(0.0, 0.0), high(4.0, 0.0), high(4.0, 4.0), high(0.0, 4.0)]));
        geom.solids.push(wall);
        let s = surface_at(&p, &geom, Some(level), DVec2::new(2.0, 1.0)).unwrap();
        assert!((s.slope() - 0.1).abs() < 1e-6, "{s:?}");
        assert!(s.downhill().unwrap().distance(DVec2::X) < 1e-6, "{s:?}");
        assert!((s.top - (z + 0.8)).abs() < 1e-6, "{s:?}");
        // Surfaces of other levels are not read.
        assert!(surface_at(&p, &geom, Some(LevelId(424242)), DVec2::new(2.0, 1.0)).is_none());
        // Off every surface: nothing, and the coordinates turn with the site's north.
        assert!(surface_at(&p, &geom, Some(level), DVec2::new(9.0, 1.0)).is_none());
        assert_eq!(coordinates(&p, [1000.0, 5000.0], DVec2::new(2.0, 3.0)), (1002.0, 5003.0));
        let mut site = cc_core::site::SiteLocation::at(0.0, 0.0);
        site.true_north = 90.0;
        p.info.site = Some(site);
        let (e, n) = coordinates(&p, [0.0, 0.0], DVec2::new(2.0, 3.0));
        assert!((e - 3.0).abs() < 1e-9 && (n + 2.0).abs() < 1e-9, "{e} {n}");
    }

    #[test]
    fn sections_measure_the_height_of_the_point() {
        let (p, level, _, section) = project();
        let z = p.level_elevation(level);
        let x = section.projection().unwrap().project(DVec2::new(1.0, 2.0), 0.0).x;
        let on = levels(&p, None, &section, &LevelMark::new(section.id, DVec2::new(x, z + 0.15))).unwrap();
        assert!((on.finished - (z + 0.15)).abs() < 1e-9);
        assert!(on.raw.is_some_and(|r| (r - (z + 0.12)).abs() < 1e-9), "{on:?}");
        // Above the floor, or beside it: the height only.
        let above = levels(&p, None, &section, &LevelMark::new(section.id, DVec2::new(x, z + 1.0))).unwrap();
        assert_eq!(above, MarkLevels { finished: z + 1.0, raw: None });
        let x = section.projection().unwrap().project(DVec2::new(5.0, 2.0), 0.0).x;
        let beside = levels(&p, None, &section, &LevelMark::new(section.id, DVec2::new(x, z + 0.15))).unwrap();
        assert_eq!(beside.raw, None);
    }
}
