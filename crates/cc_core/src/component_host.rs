//! Components on walls and ceilings (issue #634), and supports on pipes (issue #697).
//!
//! A placed component can hold on to a wall face or a ceiling
//! ([`ComponentHost`]): it keeps its distance to the face and its turn
//! relative to it as the wall moves, turns, changes thickness or is
//! flipped, and its height under the ceiling; it is deleted with its host.
//! `Component::position`, `rotation_deg` and `base_offset` stay the truth
//! every other part of the program reads: each edit derives them again from
//! the host ([`EditCtx::finish`]), or the host's values from them when the
//! component itself was moved.
//!
//! In a component's own frame a wall it stands against lies toward +Y (its
//! back) and the room toward −Y, as in the built-in devices and fixtures.

use crate::{Component, EditCtx, Element, ElementId, ElementKind, Project, Wall};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// What a component is made to be placed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ComponentHosting {
    /// Anywhere.
    #[default]
    Free,
    Wall,
    Ceiling,
}

impl ComponentHosting {
    pub const ALL: [Self; 3] = [Self::Free, Self::Wall, Self::Ceiling];

    /// Name in commands.
    pub fn name(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Wall => "wall",
            Self::Ceiling => "ceiling",
        }
    }

    /// Localization key.
    pub fn key(self) -> &'static str {
        match self {
            Self::Free => "comp-host-free",
            Self::Wall => "comp-host-wall",
            Self::Ceiling => "comp-host-ceiling",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|h| h.name() == name)
    }

    pub fn is_free(&self) -> bool {
        *self == Self::Free
    }
}

/// What a placed component holds on to, and where on it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ComponentHost {
    Wall {
        wall: ElementId,
        /// On the face to the left of the wall's line, walked from its start.
        left: bool,
        /// Meters along the location line from its start.
        along: f64,
        /// Meters from the face, into the room.
        away: f64,
        /// Degrees turned from facing the room squarely.
        turn: f64,
    },
    Ceiling {
        ceiling: ElementId,
        /// Meters from its underside down to the component's insertion point.
        drop: f64,
    },
    /// A support on a pipe: on its axis, X along it.
    Pipe {
        pipe: ElementId,
        /// Meters along the run from its start.
        along: f64,
    },
}

impl ComponentHost {
    pub fn element(&self) -> ElementId {
        match self {
            Self::Wall { wall, .. } => *wall,
            Self::Ceiling { ceiling, .. } => *ceiling,
            Self::Pipe { pipe, .. } => *pipe,
        }
    }

    /// The same place on another element.
    pub fn on(self, id: ElementId) -> Self {
        match self {
            Self::Wall { left, along, away, turn, .. } => Self::Wall { wall: id, left, along, away, turn },
            Self::Ceiling { drop, .. } => Self::Ceiling { ceiling: id, drop },
            Self::Pipe { along, .. } => Self::Pipe { pipe: id, along },
        }
    }

    pub fn is_finite(&self) -> bool {
        match self {
            Self::Wall { along, away, turn, .. } => along.is_finite() && away.is_finite() && turn.is_finite(),
            Self::Ceiling { drop, .. } => drop.is_finite(),
            Self::Pipe { along, .. } => along.is_finite(),
        }
    }
}

fn degrees(v: DVec2) -> f64 {
    v.to_angle().to_degrees()
}

impl Project {
    /// The components on wall or ceiling `host`.
    pub fn components_on(&self, host: ElementId) -> impl Iterator<Item = &Element> {
        self.elements.values().filter(
            move |e| matches!(&e.kind, ElementKind::Component(c) if c.host.is_some_and(|h| h.element() == host)),
        )
    }

    /// The distances to the left of `wall`'s location line of its left and right faces.
    fn component_faces(&self, wall: &Element, w: &Wall) -> (f64, f64) {
        self.wall_faces(wall.type_id, w.location_line)
    }

    /// Where a component at `position` turned `rotation_deg` stands on wall
    /// `wall`: on the face of the side it is on (`None`: no such wall).
    pub fn host_on_wall(&self, wall: ElementId, position: DVec2, rotation_deg: f64) -> Option<ComponentHost> {
        let e = self.element(wall)?;
        let w = e.as_wall()?;
        let (l, r) = self.component_faces(e, w);
        let (along, across) = w.project(position);
        let left = across >= (l + r) / 2.0;
        let tangent = w.tangent_at(along);
        let (away, x) = if left { (across - l, -tangent) } else { (r - across, tangent) };
        let turn = (rotation_deg - degrees(x)).rem_euclid(360.0);
        // A turn a hair short of a full one is none.
        let turn = if 360.0 - turn < 1e-7 { 0.0 } else { turn };
        let host = ComponentHost::Wall { wall, left, along, away, turn };
        host.is_finite().then_some(host)
    }

    /// The plan position and rotation of a component on a wall (`None` for
    /// other hosts, or when the wall is gone).
    pub fn pose_on_wall(&self, host: &ComponentHost) -> Option<(DVec2, f64)> {
        let ComponentHost::Wall { wall, left, along, away, turn } = *host else { return None };
        let e = self.element(wall)?;
        let w = e.as_wall()?;
        let (l, r) = self.component_faces(e, w);
        let tangent = w.tangent_at(along);
        let (across, x) = if left { (l + away, -tangent) } else { (r - away, tangent) };
        let position = w.at(along, across);
        position.is_finite().then_some((position, (degrees(x) + turn).rem_euclid(360.0)))
    }

    /// The elevation of the underside of a ceiling.
    pub fn ceiling_underside(&self, ceiling: ElementId) -> Option<f64> {
        let e = self.element(ceiling)?;
        let ElementKind::Ceiling(c) = &e.kind else { return None };
        Some(self.level_elevation(e.level) + c.height_offset)
    }

    /// The place of a component `along` pipe `pipe`: plan position,
    /// rotation (`None` on a riser: any) and height over level `level`.
    pub fn pose_on_pipe(
        &self,
        pipe: ElementId,
        along: f64,
        level: crate::LevelId,
    ) -> Option<(DVec2, Option<f64>, f64)> {
        let e = self.element(pipe)?;
        let ElementKind::Pipe(s) = &e.kind else { return None };
        let t = if s.length() < 1e-9 { 0.0 } else { (along / s.length()).clamp(0.0, 1.0) };
        let z = s.start_offset + s.rise() * t + self.level_elevation(e.level) - self.level_elevation(level);
        let position = s.start.lerp(s.end, t);
        let turn = (!s.is_vertical()).then(|| degrees(s.end - s.start).rem_euclid(360.0));
        (position.is_finite() && z.is_finite()).then_some((position, turn, z))
    }

    /// `c` set on the pipe it holds on to, with the pipe's diameter in its
    /// type's first instance parameter if it is a support.
    fn on_its_pipe(&self, e: &Element, c: &mut Component) {
        let Some(ComponentHost::Pipe { pipe, along }) = c.host else { return };
        let Some((position, turn, z)) = self.pose_on_pipe(pipe, along, e.level) else {
            c.host = None;
            return;
        };
        if position.distance(c.position) > 1e-7 {
            c.position = position;
        }
        if let Some(turn) = turn {
            // A clamp is the same turned half round.
            let off = (turn - c.rotation_deg).rem_euclid(180.0);
            if off > 1e-6 && off < 180.0 - 1e-6 {
                c.rotation_deg = turn;
            }
        }
        if (z - c.base_offset).abs() > 1e-7 {
            c.base_offset = z;
        }
        if let Some(crate::TypeData::Component { def, .. }) = self.element_type(e.type_id).map(|t| &t.data)
            && def.mep == Some(crate::MepData::PipeSupport)
            && let Some(name) = def.params.iter().find(|p| p.instance).map(|p| &p.name)
            && let Some(d) = self.element(pipe).and_then(|x| self.element_type(x.type_id)).and_then(|t| t.diameter())
            && c.overrides.get(name) != Some(&d)
        {
            c.overrides.insert(name.clone(), d);
        }
    }

    /// `component`'s host as its present place gives it.
    fn host_from_pose(&self, e: &Element, c: &Component, host: &ComponentHost) -> Option<ComponentHost> {
        match *host {
            ComponentHost::Wall { wall, .. } => {
                // One made for walls dragged onto another wall goes to it.
                let made_for_walls = matches!(
                    self.element_type(e.type_id).map(|t| &t.data),
                    Some(crate::TypeData::Component { def, .. }) if def.host == ComponentHosting::Wall
                );
                let wall = match self.host_on_wall(wall, c.position, c.rotation_deg)? {
                    ComponentHost::Wall { away, along, .. }
                        if made_for_walls
                            && (away > 0.3
                                || self
                                    .element(wall)
                                    .and_then(|w| w.as_wall())
                                    .is_some_and(|w| along < -1e-6 || along > w.length() + 1e-6)) =>
                    {
                        self.wall_at(e.level, c.position, wall).map_or(wall, |(w, _)| w)
                    }
                    _ => wall,
                };
                self.host_on_wall(wall, c.position, c.rotation_deg)
            }
            ComponentHost::Ceiling { ceiling, .. } => {
                let drop = self.ceiling_underside(ceiling)? - self.level_elevation(e.level) - c.base_offset;
                Some(ComponentHost::Ceiling { ceiling, drop })
            }
            ComponentHost::Pipe { pipe, along } => {
                // Along a riser it goes by its height, elsewhere by its place in plan.
                let x = self.element(pipe)?;
                let ElementKind::Pipe(s) = &x.kind else { return None };
                let length = s.length();
                let t = if length < 1e-9 {
                    0.0
                } else if s.is_vertical() {
                    let z = self.level_elevation(e.level) + c.base_offset - self.level_elevation(x.level);
                    (z - s.start_offset) / s.rise()
                } else {
                    let d = s.end - s.start;
                    (c.position - s.start).dot(d) / d.length_squared()
                };
                let along = if t.is_finite() { t.clamp(0.0, 1.0) * length } else { along };
                Some(ComponentHost::Pipe { pipe, along })
            }
        }
    }
}

/// How far the start of a run moved back along its own line (what a place
/// measured from it gains), when only its ends moved.
fn start_moved(was: &crate::MepSegment, now: &crate::MepSegment) -> f64 {
    let ends = |s: &crate::MepSegment| (s.start.extend(s.start_offset), s.end.extend(s.end_offset));
    let ((a0, a1), (b0, b1)) = (ends(was), ends(now));
    let (Some(d), Some(e)) = ((a1 - a0).try_normalize(), (b1 - b0).try_normalize()) else { return 0.0 };
    let moved = b0 - a0;
    let in_line = d.dot(e) > 1.0 - 1e-9 && moved.cross(d).length() < 1e-6;
    if in_line && (was.length() - now.length()).abs() > 1e-9 { -moved.dot(d) } else { 0.0 }
}

/// `host` on wall `now` that was `was`: the same place where the wall was
/// walked the other way (flipped) or its start moved along its own line,
/// and never past its ends.
fn carried(host: ComponentHost, was: &Wall, now: &Wall) -> ComponentHost {
    let ComponentHost::Wall { wall, mut left, mut along, away, turn } = host else { return host };
    let near = |a: DVec2, b: DVec2| a.distance(b) < 1e-6;
    if near(was.start, now.end) && near(was.end, now.start) && !near(was.start, now.start) {
        (along, left) = (was.length() - along, !left);
    } else if !was.is_curved() && !now.is_curved() && (was.length() - now.length()).abs() > 1e-9 {
        let (dir, moved) = (was.direction(), now.start - was.start);
        if now.direction().dot(dir) > 1.0 - 1e-9 && moved.dot(dir.perp()).abs() < 1e-6 {
            along -= moved.dot(dir);
        }
    }
    along = along.clamp(0.0, now.length().max(0.0));
    ComponentHost::Wall { wall, left, along, away, turn }
}

impl EditCtx<'_> {
    /// Components on walls and ceilings follow what this edit did to their
    /// hosts; one moved itself keeps its new place. A host that is no wall
    /// or ceiling any more is let go.
    pub(crate) fn sync_component_hosts(&mut self) {
        let p = self.project();
        let before: std::collections::BTreeMap<ElementId, Option<&Element>> =
            self.element_changes().into_iter().collect();
        if before.is_empty() && self.changed_types().is_empty() {
            return;
        }
        let mut updates: Vec<(ElementId, Component)> = Vec::new();
        for e in p.elements.values() {
            let ElementKind::Component(c) = &e.kind else { continue };
            let Some(host) = &c.host else { continue };
            let mut n = c.clone();
            let was = before.get(&e.id).copied();
            let moved = match was {
                // Left alone by this edit.
                None => false,
                Some(None) => true,
                Some(Some(b)) => match &b.kind {
                    ElementKind::Component(b_c) => {
                        b_c.position != c.position
                            || b_c.rotation_deg != c.rotation_deg
                            || b_c.base_offset != c.base_offset
                            || b_c.mirrored != c.mirrored
                            || b_c.host != c.host
                            || b.level != e.level
                    }
                    _ => true,
                },
            };
            if moved {
                n.host = p.host_from_pose(e, c, host);
                p.on_its_pipe(e, &mut n);
            } else if let ComponentHost::Pipe { pipe, along } = *host {
                let was = before.get(&pipe).copied().flatten().map(|b| &b.kind);
                let now = p.element(pipe).map(|x| &x.kind);
                if let (Some(ElementKind::Pipe(was)), Some(ElementKind::Pipe(now))) = (was, now) {
                    let along = (along + start_moved(was, now)).clamp(0.0, now.length());
                    n.host = Some(ComponentHost::Pipe { pipe, along });
                }
                p.on_its_pipe(e, &mut n);
            } else {
                let wall_was = before.get(&host.element()).copied().flatten().and_then(|b| b.as_wall().map(|w| (b, w)));
                let wall_now = p.element(host.element()).and_then(|x| x.as_wall().map(|w| (x, w)));
                let mut host = *host;
                if let (Some((was_e, was)), Some((now_e, now))) = (wall_was, wall_now) {
                    host = carried(host, was, now);
                    // It goes up and down with the wall's base.
                    let base = |x: &Element, w: &Wall| p.level_elevation(x.level) + w.base_offset;
                    n.base_offset += base(now_e, now) - base(was_e, was);
                }
                n.host = match host {
                    ComponentHost::Wall { .. } => p.pose_on_wall(&host).map(|(position, rotation)| {
                        if position.distance(n.position) > 1e-7 {
                            n.position = position;
                        }
                        let turned = (rotation - n.rotation_deg).rem_euclid(360.0);
                        if turned > 1e-6 && turned < 360.0 - 1e-6 {
                            n.rotation_deg = rotation;
                        }
                        host
                    }),
                    ComponentHost::Ceiling { ceiling, drop } => p.ceiling_underside(ceiling).map(|z| {
                        let base = z - p.level_elevation(e.level) - drop;
                        if (base - n.base_offset).abs() > 1e-7 {
                            n.base_offset = base;
                        }
                        // A ceiling moved whole takes it along in plan.
                        if let Some(by) = moved_whole(before.get(&ceiling).copied().flatten(), p.element(ceiling)) {
                            n.position += by;
                        }
                        host
                    }),
                    ComponentHost::Pipe { .. } => Some(host),
                };
            }
            if n != *c {
                updates.push((e.id, n));
            }
        }
        for (id, n) in updates {
            if let Some(ElementKind::Component(c)) = self.element_mut(id).map(|e| &mut e.kind) {
                *c = n;
            }
        }
    }
}

/// How far a ceiling moved in plan, when all of its outline moved alike.
fn moved_whole(was: Option<&Element>, now: Option<&Element>) -> Option<DVec2> {
    let (ElementKind::Ceiling(a), ElementKind::Ceiling(b)) = (&was?.kind, &now?.kind) else { return None };
    let by = *b.boundary.first()? - *a.boundary.first()?;
    let alike = a.boundary.len() == b.boundary.len()
        && a.boundary.iter().zip(&b.boundary).all(|(p, q)| (*q - *p).distance(by) < 1e-9);
    (alike && by.length() > 1e-9).then_some(by)
}
