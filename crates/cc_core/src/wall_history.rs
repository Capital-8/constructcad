//! What a wall was made of in earlier phases (issue #780): a wall keeps its
//! id, doors and joins while plaster, insulation or a lining is added to it.
//! The wall's type is its latest composition; [`crate::Wall::past_types`]
//! holds the types it had before, each with the phase that changed it. Views
//! of an earlier phase show the wall with the type it had then
//! ([`Project::staged`]), and its core stays where it stood.

use crate::{Element, ElementId, ElementKind, ElementTypeId, LocationLine, PhaseId, Project, TypeData, View, Wall};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A type a wall had before the phase `until` changed its composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastType {
    /// The phase from which the wall is of the next type.
    pub until: PhaseId,
    pub type_id: ElementTypeId,
}

/// A composition of a wall: the phase that makes it (`None`: the wall is
/// built with it) and its type.
pub type Stage = (Option<PhaseId>, ElementTypeId);

/// A wall's compositions, in time order; the last is the wall's own type.
pub fn stages(e: &Element, w: &Wall) -> Vec<Stage> {
    let from = std::iter::once(None).chain(w.past_types.iter().map(|p| Some(p.until)));
    from.zip(w.past_types.iter().map(|p| p.type_id).chain([e.type_id])).collect()
}

/// Give wall `e` these compositions (in time order; nothing when empty).
pub fn set_stages(e: &mut Element, stages: &[Stage]) {
    let Some((_, last)) = stages.last() else { return };
    let past = stages
        .iter()
        .zip(stages.iter().skip(1))
        .filter_map(|((_, type_id), (until, _))| Some(PastType { until: (*until)?, type_id: *type_id }))
        .collect();
    if let ElementKind::Wall(w) = &mut e.kind {
        w.past_types = past;
        e.type_id = *last;
    }
}

impl Project {
    /// The type `e` has in phase number `phase`: a wall's past type while
    /// its composition had not changed yet, else its own.
    pub fn type_in_phase(&self, e: &Element, phase: usize) -> ElementTypeId {
        let past = e.as_wall().map_or(&[][..], |w| &w.past_types);
        past.iter()
            .filter_map(|p| Some((self.phase_index(p.until)?, p.type_id)))
            .filter(|(until, _)| *until > phase)
            .min_by_key(|(until, _)| *until)
            .map_or(e.type_id, |(_, id)| id)
    }

    /// Whether a wall is of another type in phase number `phase` than now.
    pub fn composition_differs(&self, phase: usize) -> bool {
        self.walls().any(|(e, w)| !w.past_types.is_empty() && self.type_in_phase(e, phase) != e.type_id)
    }

    /// Give each wall the type it has in phase number `phase`.
    pub fn stage_walls(&mut self, phase: usize) {
        let changed: Vec<(ElementId, ElementTypeId)> = self
            .walls()
            .filter(|(_, w)| !w.past_types.is_empty())
            .map(|(e, _)| (e.id, self.type_in_phase(e, phase)))
            .collect();
        for (id, type_id) in changed {
            if let Some(e) = self.elements.get_mut(&id) {
                e.type_id = type_id;
            }
        }
    }

    /// The project as `view` shows it, with each wall of the type it has in
    /// the view's phase; `None` when that is the project itself.
    pub fn staged(&self, view: &View) -> Option<Project> {
        let phase = self.staged_phase(view)?;
        let mut p = self.clone();
        p.stage_walls(phase);
        Some(p)
    }

    /// The number of `view`'s phase when a wall has another composition in it.
    pub fn staged_phase(&self, view: &View) -> Option<usize> {
        if !view.kind.is_phased() {
            return None;
        }
        self.view_phase(view).and_then(|ph| self.phase_index(ph)).filter(|i| self.composition_differs(*i))
    }

    /// Position of a wall's location line across the wall, measured from the
    /// centerline towards the exterior (left) face. A wall whose composition
    /// changed keeps its core where its first type, drawn on that line, put it.
    pub fn wall_line_offset(&self, element: &Element, wall: &Wall) -> f64 {
        let Some(own) = self.element_type(element.type_id) else { return 0.0 };
        let line = own.location_offset(wall.location_line);
        match wall.past_types.first().and_then(|p| self.element_type(p.type_id)) {
            Some(first) => {
                let core = LocationLine::CoreCenter;
                first.location_offset(wall.location_line) - first.location_offset(core) + own.location_offset(core)
            }
            None => line,
        }
    }

    /// The faces of wall `e`, as signed distances to the left of its
    /// location line: `(left, right)`.
    pub fn faces_of_wall(&self, e: &Element, w: &Wall) -> (f64, f64) {
        let (half, offset) = (self.thickness_of(e) * 0.5, self.wall_line_offset(e, w));
        (half - offset, -half - offset)
    }

    /// The past types to keep for each wall whose own are not in order: of a
    /// type and a phase that exist, after the wall is built, one per phase
    /// and in time order. Curtain walls have none.
    pub(crate) fn past_type_fixes(&self) -> Vec<(ElementId, Vec<PastType>)> {
        let layered = |id: ElementTypeId| {
            self.element_type(id).is_some_and(|t| matches!(&t.data, TypeData::Wall { curtain: None, .. }))
        };
        let mut out = Vec::new();
        for (e, w) in self.walls().filter(|(_, w)| !w.past_types.is_empty()) {
            let created = self.created_index(e);
            let mut kept: Vec<(usize, PastType)> = w
                .past_types
                .iter()
                .filter(|p| layered(p.type_id) && layered(e.type_id))
                .filter_map(|p| Some((self.phase_index(p.until)?, *p)))
                .filter(|(until, _)| *until > created)
                .collect();
            kept.sort_by_key(|(until, _)| *until);
            let mut seen = BTreeSet::new();
            kept.retain(|(until, _)| seen.insert(*until));
            let kept: Vec<PastType> = kept.into_iter().map(|(_, p)| p).collect();
            if kept != w.past_types {
                out.push((e.id, kept));
            }
        }
        out
    }
}
