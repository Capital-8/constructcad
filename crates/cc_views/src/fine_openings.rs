//! Doors and windows in plans at the Fine detail level (issue 588): drawn
//! from the pieces of their components instead of the category's symbol.
//!
//! The pieces the plan cuts are drawn where they stand in the wall (jambs,
//! casings, sashes and panes, each frame piece in its material's cut
//! pattern, panes in thin lines), the pieces below the cut in projection
//! (sill boards, thresholds); a door's leaves (the pieces cut between the
//! ends of the opening) are drawn open, square to the wall, turned about
//! their hinge on their face on the side the door opens to, with the arc
//! their free edge runs back to the closed position. Windows keep their
//! dashed swings (drawn by the caller).

use crate::{Drawing2D, LineStyle};
use cc_core::component::ComponentPart;
use cc_core::{DetailLevel, Element, MaterialClass, Project};
use cc_geom::{ModelGeometry, Opening, WallGeom};
use glam::{DVec2, DVec3};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// How close to an end of the opening a piece reaches to stand at it (a
/// jamb, a casing) rather than between them (a leaf), meters.
const EDGE: f64 = 1e-3;

/// A material shown as glass: of class Glass or at least half transparent.
fn is_glass(project: &Project, material: &str) -> bool {
    project
        .material(material)
        .is_some_and(|m| m.identity.class == MaterialClass::Glass || m.graphics.transparency >= 0.5)
}

/// How a door's leaves open: the hinges of its operation (as
/// [`cc_core::DoorOperation::hinges`], with the hand flip applied) and the
/// side of the wall it opens to (+1 along the wall's normal).
pub(crate) struct Swing<'a> {
    pub hinges: &'a [(f64, f64)],
    pub flip_hand: bool,
    pub side: f64,
}

/// Draws the door or window `e` in opening `o` of wall `g` from its pieces;
/// `swing` for a door. Returns false, having drawn nothing, when the plan
/// cuts none of its pieces (the caller then draws the symbol).
pub(crate) fn draw(
    d: &mut Drawing2D,
    project: &Project,
    geom: &ModelGeometry,
    (g, o, e): (&WallGeom, &Opening, &Element),
    swing: Option<Swing>,
    (cut_z, scale): (f64, u32),
) -> bool {
    let Some(parts) = geom.opening_fills.get(&e.id) else { return false };
    let shown = |p: &&ComponentPart| !p.void && !p.plan_only && p.detail.shows(DetailLevel::Fine);
    let cut = |p: &ComponentPart| p.z0 <= cut_z && cut_z <= p.z1;
    if !parts.iter().filter(shown).any(cut) {
        return false;
    }
    let id = Some(e.id);
    let spacing = crate::cut::spacing(scale);
    let width = o.u1 - o.u0;
    let center = (o.u0 + o.u1) * 0.5;
    // The pieces were placed in the upright wall: a slanted one is cut where it leans to.
    let lean = g.lean_at(cut_z.clamp(g.base_z, g.top_z));
    let (origin, dir, normal) = g.frame_at(center);
    let local = |q: DVec2| {
        let r = q + lean - origin;
        DVec2::new(r.dot(dir) - o.u0, r.dot(normal))
    };
    let world = |p: DVec2| origin + dir * (o.u0 + p.x) + normal * p.y;
    let span = |p: &ComponentPart| {
        let xs = p.footprint.iter().map(|q| local(*q).x);
        xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    // A door's leaves: prisms cut between the ends of the opening.
    let has_leaves = swing.is_some();
    let leaf = |p: &ComponentPart| {
        let (x0, x1) = span(p);
        has_leaves && p.faces.is_empty() && cut(p) && x0 > EDGE && x1 < width - EDGE
    };
    for p in parts.iter().filter(shown).filter(|p| !leaf(p)) {
        let below = p.z1 < cut_z;
        if !cut(p) && !below {
            continue;
        }
        if !p.faces.is_empty() {
            let faces: Vec<Vec<DVec3>> =
                p.faces.iter().map(|f| f.iter().map(|v| *v + lean.extend(0.0)).collect()).collect();
            crate::plan::draw_mesh(d, &faces, &p.smooth, cut_z, false, e.id);
            continue;
        }
        let footprint: Vec<DVec2> = p.footprint.iter().map(|q| *q + lean).collect();
        if footprint.len() < 3 {
            continue;
        }
        if below {
            d.polyline(&footprint, true, LineStyle::Projection, id);
        } else if is_glass(project, &p.material) {
            d.polyline(&footprint, true, LineStyle::Thin, id);
        } else {
            let patterned = project.material(&p.material).is_some_and(|m| !m.graphics.cut.is_empty());
            if patterned {
                crate::cut::cut_fill(d, project, &p.material, footprint.clone(), spacing, id);
            }
            d.polyline(&footprint, true, LineStyle::Cut, id);
        }
    }
    let Some(swing) = swing else { return true };
    let leaves: Vec<&ComponentPart> = parts.iter().filter(shown).filter(|p| leaf(p)).collect();
    let count = swing.hinges.len().max(1) as f64;
    for &(at, toward) in swing.hinges {
        let (at, toward) = if swing.flip_hand { (1.0 - at, -toward) } else { (at, toward) };
        // The leaves of this hinge: those whose middle lies in its share of the opening.
        let start = at * (width - width / count);
        let share = (start, start + width / count);
        let mine: Vec<&ComponentPart> = leaves
            .iter()
            .copied()
            .filter(|p| {
                let (x0, x1) = span(p);
                let mid = (x0 + x1) * 0.5;
                share.0 <= mid && mid <= share.1
            })
            .collect();
        let pts = mine.iter().flat_map(|p| p.footprint.iter().map(|q| local(*q)));
        let (lo, hi) = pts.fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), q| (lo.min(q), hi.max(q)));
        let radius = hi.x - lo.x;
        if mine.is_empty() || !radius.is_finite() || radius <= EDGE {
            // No leaf the plan cuts: the symbol's swing for this hinge.
            let hinge = (o.u0 + at * width, toward);
            crate::plan::swing(d, g, center, hinge, (width / count, LineStyle::Thin, scale), swing.side, id);
            continue;
        }
        // The hinge: the leaf's edge on the hinge's side, on its face towards the swing.
        let hinge = DVec2::new(if toward > 0.0 { lo.x } else { hi.x }, if swing.side > 0.0 { hi.y } else { lo.y });
        let turn = DVec2::from_angle(swing.side * toward * FRAC_PI_2);
        for p in &mine {
            let open: Vec<DVec2> = p.footprint.iter().map(|q| world(hinge + turn.rotate(local(*q) - hinge))).collect();
            d.polyline(&open, true, LineStyle::Projection, id);
        }
        let a0 = (normal * swing.side).to_angle();
        let mut a1 = (dir * toward).to_angle();
        if a1 - a0 > PI {
            a1 -= TAU;
        } else if a0 - a1 > PI {
            a1 += TAU;
        }
        d.arc(world(hinge), radius, a0, a1, LineStyle::Thin, id);
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::Prim;
    use crate::plan::plan_of;
    use cc_core::{
        Category, DetailLevel, Document, Element, ElementId, ElementKind, Hosted, Project, VisualStyle, Wall,
    };
    use cc_geom::ModelGeometry;
    use glam::DVec2;

    /// A wall along +X from the origin, 5 m long, hosting a door (or a
    /// window) of the template's type at its middle.
    fn hosted(window: bool, flip_hand: bool) -> (Document, ElementId) {
        let mut doc = Document::new(Project::from_template());
        let level = doc.project.levels[0].id;
        let id = doc.edit("t", |e| {
            let element = |id, type_id, kind| Element {
                id,
                level,
                type_id,
                mark: String::new(),
                comments: String::new(),
                uid: Default::default(),
                kind,
                phase_created: Default::default(),
                phase_demolished: None,
                design_option: None,
                paints: Vec::new(),
                side_finishes: Default::default(),
                plugin_data: Default::default(),
                params: Default::default(),
            };
            let wall_t = e.project().default_type(Category::Wall).unwrap();
            let category = if window { Category::Window } else { Category::Door };
            let opening_t = e.project().default_type(category).unwrap();
            let w = ElementId(e.alloc_id());
            let end = DVec2::new(5.0, 0.0);
            let wall = Wall { start: DVec2::ZERO, end, base_offset: 0.0, height: 3.0, ..Default::default() };
            e.add_element(element(w, wall_t, ElementKind::Wall(wall)));
            let o = ElementId(e.alloc_id());
            let sill_height = if window { 0.9 } else { 0.0 };
            let host = Hosted { host: w, offset: 2.5, sill_height, flip_facing: false, flip_hand };
            let kind = if window { ElementKind::Window(host) } else { ElementKind::Door(host) };
            e.add_element(element(o, opening_t, kind));
            o
        });
        (doc, id)
    }

    /// The points of the lines of `id` drawn in `style`.
    fn points(d: &crate::Drawing2D, id: ElementId, style: crate::LineStyle) -> Vec<DVec2> {
        d.prims
            .iter()
            .filter_map(|p| match p {
                Prim::Line { a, b, style: s, element: Some(e), .. } if *e == id && *s == style => Some([*a, *b]),
                _ => None,
            })
            .flatten()
            .collect()
    }

    fn drawn(doc: &Document, detail: DetailLevel) -> crate::Drawing2D {
        let geom = ModelGeometry::build(&doc.project);
        let level = doc.project.levels[0].id;
        plan_of(&doc.project, &geom, level, 1.2, (false, false), 50, (detail, VisualStyle::HiddenLine))
    }

    fn bounds(pts: &[DVec2]) -> (DVec2, DVec2) {
        pts.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| (lo.min(*p), hi.max(*p)))
    }

    fn near(a: DVec2, b: DVec2) -> bool {
        a.distance(b) < 1e-6
    }

    /// The template's door, 0.8 m wide in a 0.05 m frame with a leaf 0.04 m
    /// thick in the middle of the wall: Fine plans cut its jambs and draw the
    /// leaf open, square to the wall from its hinge, with the arc of its
    /// free edge; Medium plans keep the symbol.
    #[test]
    fn fine_plans_draw_a_door_from_its_pieces() {
        use crate::LineStyle::{Cut, Projection, Thin};
        let (doc, door) = hosted(false, false);
        let fine = drawn(&doc, DetailLevel::Fine);
        let jambs = points(&fine, door, Cut);
        assert!(!jambs.is_empty(), "the jambs are cut");
        let in_jamb =
            |p: &DVec2| (2.1 - 1e-6..=2.15 + 1e-6).contains(&p.x) || (2.85 - 1e-6..=2.9 + 1e-6).contains(&p.x);
        assert!(jambs.iter().all(in_jamb), "{jambs:?}");
        // The leaf: from the hinge at (2.15, 0.02), 0.7 m out along +Y, 0.04 m thick.
        let (lo, hi) = bounds(&points(&fine, door, Projection));
        assert!(near(lo, DVec2::new(2.15, 0.02)) && near(hi, DVec2::new(2.19, 0.72)), "{lo} {hi}");
        let arc = points(&fine, door, Thin);
        assert!(!arc.is_empty());
        assert!(arc.iter().all(|p| (p.distance(DVec2::new(2.15, 0.02)) - 0.7).abs() < 1e-6), "{arc:?}");
        assert!(arc.iter().any(|p| near(*p, DVec2::new(2.85, 0.02))), "the arc ends on the closed leaf");
        // Medium: the symbol (a line for the leaf), nothing cut.
        let medium = drawn(&doc, DetailLevel::Medium);
        assert!(points(&medium, door, Cut).is_empty());
        let (lo, hi) = bounds(&points(&medium, door, Projection));
        assert!((hi.x - lo.x).abs() < 1e-6, "a single line");
    }

    /// Hand flipped, the leaf hangs from the other jamb.
    #[test]
    fn a_flipped_door_opens_from_the_other_jamb() {
        let (doc, door) = hosted(false, true);
        let (lo, hi) = bounds(&points(&drawn(&doc, DetailLevel::Fine), door, crate::LineStyle::Projection));
        assert!(near(lo, DVec2::new(2.81, 0.02)) && near(hi, DVec2::new(2.85, 0.72)), "{lo} {hi}");
    }

    /// The template's window (1.2 m wide) at Fine: its sash's jambs cut, the pane in thin
    /// lines and the sill board, below the cut, in projection.
    #[test]
    fn fine_plans_draw_a_window_from_its_pieces() {
        use crate::LineStyle::{Cut, Projection, Thin};
        let (doc, window) = hosted(true, false);
        let fine = drawn(&doc, DetailLevel::Fine);
        let sash = points(&fine, window, Cut);
        assert!(!sash.is_empty());
        let (lo, hi) = bounds(&sash);
        assert!(near(lo, DVec2::new(1.9, -0.04)) && near(hi, DVec2::new(3.1, 0.04)), "{lo} {hi}");
        // The pane, 12 mm thick, between the sash's jambs.
        let (lo, hi) = bounds(&points(&fine, window, Thin));
        assert!(near(lo, DVec2::new(1.95, -0.006)) && near(hi, DVec2::new(3.05, 0.006)), "{lo} {hi}");
        assert!(!points(&fine, window, Projection).is_empty(), "the sill board");
        assert!(points(&drawn(&doc, DetailLevel::Medium), window, Cut).is_empty());
    }
}
