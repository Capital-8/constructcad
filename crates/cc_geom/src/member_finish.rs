//! The layers of the finishes on the sides of columns and beams (see
//! `cc_core::member_finish`). Each layer runs along the sides of the section
//! with the same finish, mitered where two sides meet, over the length of the
//! member; it then loses what other bodies (slabs, walls, other members and
//! the finishes laid before it) take. The layers are secondary solids of the
//! member: drawn and cut, but out of its volume, joins and exported body.

use crate::{BeamGeom, ModelGeometry, Solid, csg, polygon};
use cc_core::member_finish::{MemberSide, takes_finishes};
use cc_core::{Category, Element, ElementId, ElementKind, FinishId, Project, SectionOutline};
use glam::{DVec2, DVec3};

/// A layer of a finish on a run of sides of a member.
#[derive(Debug, Clone)]
pub struct FinishPart {
    pub finish: FinishId,
    /// Its place among the finish's layers, from the body out.
    pub layer: usize,
    pub sides: Vec<MemberSide>,
    /// The layer's material, else the finish's (may be empty).
    pub material: String,
    pub thickness: f64,
    /// Area of the body it covers, square meters (less the part others take).
    pub area: f64,
    pub volume: f64,
    pub solid: Solid,
}

/// The finish layers of one member.
#[derive(Debug, Clone, Default)]
pub struct MemberFinishGeom {
    pub parts: Vec<FinishPart>,
}

impl MemberFinishGeom {
    /// Area finished: that of each finish's first layer.
    pub fn area(&self) -> f64 {
        let first = |p: &&FinishPart| !self.parts.iter().any(|q| q.finish == p.finish && q.layer < p.layer);
        self.parts.iter().filter(first).map(|p| p.area).sum()
    }

    pub fn volume(&self) -> f64 {
        self.parts.iter().map(|p| p.volume).sum()
    }
}

/// How far two sides may turn and still be stepped, not mitered, when their
/// finishes differ in thickness (the facets of a round section), as a cosine.
const STEP_COS: f64 = 0.87;
/// Longest miter, in times the thickness.
const MAX_MITER: f64 = 4.0;
/// Bodies that take the place of a finish.
const TAKERS: [Category; 6] =
    [Category::Column, Category::Beam, Category::Wall, Category::Floor, Category::Roof, Category::Foundation];

/// A run of sides with one finish: the plan of one layer, the sides and the
/// length of the body's outline it covers.
struct Run {
    sides: Vec<MemberSide>,
    length: f64,
    /// For each corner of the run, its point on the body and the miter to
    /// the outside of all the layers.
    corners: Vec<(DVec2, DVec2)>,
    /// The run goes around the whole section.
    closed: bool,
}

impl Run {
    /// The section of the layer between the depths `from` and `to`, as
    /// fractions of the total thickness.
    fn section(&self, from: f64, to: f64) -> SectionOutline {
        let at = |t: f64| self.corners.iter().map(move |(p, m)| *p + *m * t);
        if self.closed {
            let hole = if from > 0.0 { at(from).collect() } else { self.corners.iter().map(|(p, _)| *p).collect() };
            return SectionOutline { outer: at(to).collect(), holes: vec![hole] };
        }
        let mut ring: Vec<DVec2> = at(from).collect();
        ring.extend(at(to).collect::<Vec<_>>().into_iter().rev());
        SectionOutline { outer: polygon::ccw(&ring), holes: Vec::new() }
    }
}

/// The runs of `outline` (counter-clockwise) whose sides have the finishes
/// `finish` gives, with their thicknesses.
fn runs(
    outline: &[DVec2],
    side_of: &dyn Fn(DVec2) -> MemberSide,
    finish: &dyn Fn(MemberSide) -> Option<(FinishId, f64)>,
) -> Vec<(FinishId, Run)> {
    struct Edge {
        a: DVec2,
        b: DVec2,
        normal: DVec2,
        side: MemberSide,
        finish: Option<(FinishId, f64)>,
    }
    let n = outline.len();
    let edges: Vec<Edge> = (0..n)
        .filter_map(|i| {
            let (a, b) = (*outline.get(i)?, *outline.get((i + 1) % n)?);
            let normal = -(b - a).perp().try_normalize()?;
            let side = side_of(normal);
            Some(Edge { a, b, normal, side, finish: finish(side) })
        })
        .collect();
    let n = edges.len();
    if n < 3 {
        return Vec::new();
    }
    let depth = |e: &Edge| e.finish.map_or(0.0, |f| f.1);
    // The miter from the corner between `a` and `b` (none: they step).
    let miter = |a: &Edge, b: &Edge| -> Option<DVec2> {
        let (ta, tb) = (depth(a), depth(b));
        let cos = a.normal.dot(b.normal);
        if (ta - tb).abs() > 1e-9 && cos > STEP_COS {
            return None;
        }
        let det = a.normal.perp_dot(b.normal);
        if det.abs() < 1e-9 {
            return (cos > 0.0).then(|| a.normal * ta);
        }
        let m = DVec2::new(ta * b.normal.y - tb * a.normal.y, tb * a.normal.x - ta * b.normal.x) / det;
        (m.length() <= MAX_MITER * ta.max(tb)).then_some(m)
    };
    let pair = |i: usize| Some((edges.get((i + n - 1) % n)?, edges.get(i % n)?));
    // Whether the finish of the side before `i` runs on into it.
    let runs_on = |i: usize| {
        pair(i).is_some_and(|(a, b)| {
            a.finish.is_some() && a.finish.map(|f| f.0) == b.finish.map(|f| f.0) && miter(a, b).is_some()
        })
    };
    let closed = (0..n).all(runs_on);
    let starts: Vec<usize> = if closed { vec![0] } else { (0..n).filter(|&i| !runs_on(i)).collect() };
    let mut out = Vec::new();
    for start in starts {
        let Some((before, first)) = pair(start) else { continue };
        let Some((id, _)) = first.finish else { continue };
        let mut run = Run { sides: Vec::new(), length: 0.0, corners: Vec::new(), closed };
        run.corners.push((first.a, miter(before, first).unwrap_or(first.normal * depth(first))));
        for k in 0..n {
            let Some((e, next)) = pair(start + k + 1) else { break };
            run.length += e.a.distance(e.b);
            if !run.sides.contains(&e.side) {
                run.sides.push(e.side);
            }
            let last = k + 1 == n || !runs_on(start + k + 1);
            if !(closed && last) {
                run.corners.push((e.b, miter(e, next).unwrap_or(e.normal * depth(e))));
            }
            if last {
                break;
            }
        }
        run.sides.sort();
        out.push((id, run));
    }
    out
}

/// A member's body as the finishes follow it.
enum Body<'a> {
    Column { position: DVec2, rotation_deg: f64, base: f64, top: f64, curved: bool },
    Beam(&'a BeamGeom),
}

impl Body<'_> {
    fn length(&self) -> f64 {
        match self {
            Body::Column { base, top, .. } => (top - base).max(0.0),
            Body::Beam(g) => g.cut_length(),
        }
    }

    /// Sweep `section` along the member.
    fn add(&self, section: SectionOutline, s: &mut Solid) {
        match self {
            Body::Column { position, rotation_deg, base, top, curved } => {
                let (outer, holes) = crate::section::column_body(&section, *position, *rotation_deg);
                crate::section::add_column_body(s, &outer, &holes, *base, *top, *curved);
            }
            Body::Beam(g) => BeamGeom { section, ..(*g).clone() }.add_to(s),
        }
    }
}

/// The layers of `e` before other bodies take their part.
fn layers(project: &Project, geom: &ModelGeometry, e: &Element) -> Vec<FinishPart> {
    let Some(ty) = project.element_type(e.type_id) else { return Vec::new() };
    let (outline, body) = match &e.kind {
        ElementKind::Column(c) => {
            let Some(section) = project.type_section(&ty.data) else { return Vec::new() };
            let (base, top) = project.column_span(e, c);
            let (position, rotation_deg) = (c.position, c.rotation_deg);
            (section.outline.outer, Body::Column { position, rotation_deg, base, top, curved: section.curved })
        }
        ElementKind::Beam(_) => {
            let Some(g) = geom.beams.get(&e.id) else { return Vec::new() };
            (g.section.outer.clone(), Body::Beam(g))
        }
        _ => return Vec::new(),
    };
    let finish = |side: MemberSide| {
        let id = *e.side_finishes.get(&side)?;
        let total = project.finish_by_id(id)?.total_thickness();
        (total > 0.0 && total <= cc_core::member_finish::MAX_TOTAL).then_some((id, total))
    };
    let mut parts = Vec::new();
    for (id, run) in runs(&polygon::ccw(&outline), &MemberSide::facing, &finish) {
        let Some(def) = project.finish_by_id(id) else { continue };
        let total = def.total_thickness();
        let mut depth = 0.0;
        for (layer, l) in def.build_up.iter().flat_map(|b| &b.layers).enumerate() {
            let Some(thickness) = l.thickness else { continue };
            let section = run.section(depth / total, (depth + thickness) / total);
            depth += thickness;
            let material =
                if l.material.is_empty() { def.material.clone().unwrap_or_default() } else { l.material.clone() };
            let mut solid = Solid::of_material(e.id, e.category(), project, &material);
            solid.secondary = true;
            body.add(section, &mut solid);
            if solid.faces.is_empty() {
                continue;
            }
            let (area, volume) = (run.length * body.length(), solid.volume());
            parts.push(FinishPart {
                finish: id,
                layer,
                sides: run.sides.clone(),
                material,
                thickness,
                area,
                volume,
                solid,
            });
        }
    }
    parts
}

fn mesh(s: &Solid) -> Vec<Vec<DVec3>> {
    s.faces.iter().map(crate::Face::outward).collect()
}

/// Take from `part` what the closed mesh `body` occupies.
fn take(part: &mut FinishPart, body: &[Vec<DVec3>]) {
    let own = mesh(&part.solid);
    if !csg::bounds_overlap(&own, body) {
        return;
    }
    // Past the operation budget the layer stays whole.
    let Some(rest) = csg::subtract(&own, body) else { return };
    let before = part.volume;
    let faces = std::mem::take(&mut part.solid.faces);
    part.solid.add_polygons(rest);
    let volume = part.solid.volume().max(0.0);
    if (before - volume).abs() <= before * 1e-9 {
        // Only touching: its faces stay as they were.
        part.solid.faces = faces;
        return;
    }
    part.volume = volume;
    part.area *= if before > 0.0 { volume / before } else { 0.0 };
}

/// A layer already laid: its member, its bounds and its closed mesh.
type Laid = (ElementId, (DVec3, DVec3), Vec<Vec<DVec3>>);

fn boxes_meet(a: (DVec3, DVec3), b: (DVec3, DVec3)) -> bool {
    a.0.cmplt(b.1).all() && b.0.cmplt(a.1).all()
}

impl ModelGeometry {
    /// The finishes on the sides of columns, then of beams, as secondary
    /// solids (after the joins, which change the bodies).
    pub(crate) fn build_member_finishes(&mut self, project: &Project) {
        let mut members: Vec<(bool, &Element)> = (project.elements.values())
            .filter(|e| !e.side_finishes.is_empty())
            .filter_map(|e| Some((takes_finishes(&e.kind)?, e)))
            .collect();
        if members.is_empty() {
            return;
        }
        members.sort_by_key(|(beam, e)| (*beam, e.id));
        let bodies: Vec<(ElementId, (DVec3, DVec3))> = (self.solids.iter())
            .filter(|s| !s.secondary && TAKERS.contains(&s.category))
            .filter_map(|s| Some((s.element, s.bounds()?)))
            .collect();
        let mut meshes: std::collections::HashMap<ElementId, Vec<Vec<Vec<DVec3>>>> = Default::default();
        // The finishes laid so far, with their bounds.
        let mut laid: Vec<Laid> = Vec::new();
        self.solid_index = crate::build::SolidIndex::new(&self.solids);
        let mut made = Vec::new();
        for (_, e) in members {
            let mut parts = layers(project, self, e);
            let Some(around) =
                (parts.iter().filter_map(|p| p.solid.bounds())).reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
            else {
                continue;
            };
            let together = |id: ElementId| project.element(id).is_some_and(|o| project.coexist(e, o));
            let mut near: Vec<ElementId> = (bodies.iter())
                .filter(|(id, b)| *id != e.id && boxes_meet(*b, around) && together(*id))
                .map(|(id, _)| *id)
                .collect();
            near.dedup();
            for id in near {
                let found = meshes.entry(id).or_insert_with(|| self.closed_meshes(id));
                for body in found.iter() {
                    parts.iter_mut().for_each(|p| take(p, body));
                }
            }
            for (_, _, body) in laid.iter().filter(|(id, b, _)| boxes_meet(*b, around) && together(*id)) {
                parts.iter_mut().for_each(|p| take(p, body));
            }
            parts.retain(|p| p.volume > 1e-9 && !p.solid.faces.is_empty());
            laid.extend(parts.iter().filter_map(|p| Some((e.id, p.solid.bounds()?, mesh(&p.solid)))));
            made.push((e.id, MemberFinishGeom { parts }));
        }
        for (id, g) in made {
            self.solids.extend(g.parts.iter().map(|p| p.solid.clone()));
            self.member_finishes.insert(id, g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<DVec2> {
        [(-0.15, -0.15), (0.15, -0.15), (0.15, 0.15), (-0.15, 0.15)].map(|(x, y)| DVec2::new(x, y)).to_vec()
    }

    fn area(s: &SectionOutline) -> f64 {
        polygon::area(&s.outer) - s.holes.iter().map(|h| polygon::area(h)).sum::<f64>()
    }

    #[test]
    fn one_finish_goes_around_in_one_ring() {
        let found = runs(&square(), &MemberSide::facing, &|_| Some((FinishId(1), 0.02)));
        assert_eq!(found.len(), 1);
        let (_, run) = &found[0];
        assert!(run.closed && run.sides.len() == 4 && (run.length - 1.2).abs() < 1e-12);
        let (inner, outer) = (run.section(0.0, 0.25), run.section(0.25, 1.0));
        assert!((area(&inner) - (0.31 * 0.31 - 0.09)).abs() < 1e-12);
        assert!((area(&outer) - (0.34 * 0.34 - 0.31 * 0.31)).abs() < 1e-12);
    }

    #[test]
    fn different_finishes_share_the_corners_and_bare_sides_stay_flush() {
        // Plaster on three sides, a thicker tile on the fourth.
        let both = |s: MemberSide| Some(if s == MemberSide::XMax { (FinishId(2), 0.05) } else { (FinishId(1), 0.02) });
        let found = runs(&square(), &MemberSide::facing, &both);
        assert_eq!(found.len(), 2);
        let total: f64 = found.iter().map(|(_, r)| area(&r.section(0.0, 1.0))).sum();
        assert!((total - (0.37 * 0.34 - 0.09)).abs() < 1e-12, "no gap and no overlap: {total}");
        // One side alone ends square with the body.
        let one = |s: MemberSide| (s == MemberSide::YMin).then_some((FinishId(1), 0.02));
        let found = runs(&square(), &MemberSide::facing, &one);
        assert_eq!(found.len(), 1);
        assert!((area(&found[0].1.section(0.0, 1.0)) - 0.3 * 0.02).abs() < 1e-12);
    }

    #[test]
    fn a_round_section_steps_between_thicknesses() {
        let round: Vec<DVec2> =
            (0..48).map(|i| DVec2::from_angle(i as f64 / 48.0 * std::f64::consts::TAU) * 0.2).collect();
        let half = |s: MemberSide| (s == MemberSide::XMax).then_some((FinishId(1), 0.02));
        let found = runs(&round, &MemberSide::facing, &half);
        assert_eq!(found.len(), 1);
        let a = area(&found[0].1.section(0.0, 1.0));
        let quarter = (0.22f64.powi(2) - 0.04) * std::f64::consts::FRAC_PI_4;
        assert!((a - quarter).abs() < quarter * 0.06, "{a} {quarter}");
    }
}
