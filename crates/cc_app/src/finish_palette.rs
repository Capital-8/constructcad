//! The room properties palette's Finishes section: a Scheme row and the four
//! built-in surface rows (Floor, Wall, Ceiling, Base). Each row opens a
//! searchable picker filtered to finishes of that surface; a surface pick
//! creates an override (marked in its row) while a scheme is followed, and
//! "Use scheme" clears it again. Picking the value a room already has leaves
//! that room as it is. Every change runs one `room_finish_set` or
//! `room_finish_clear` command, one undo step.

use crate::actions;
use crate::finish_manager::surface_label;
use crate::finish_picker::{OptionRow, Pick, Picker, SurfacePicker, room, rooms, shared, surface_picker};
use crate::state::AppState;
use crate::t;
use crate::table::{row, section};
use cc_core::finish::{FinishScheme, FinishSchemeId, SurfaceKind};
use cc_core::{ElementId, Project};
use cc_engine::commands::finishes as cmd;

/// The Finishes section for one selected room or a multi-room selection.
pub(crate) fn show(ui: &mut egui::Ui, state: &mut AppState, selection: &[ElementId]) {
    let ids: Vec<u64> = selection.iter().map(|id| id.0).collect();
    if rooms(state.project(), &ids).is_empty() {
        return;
    }
    section(ui, "finishes-room", t!("section-finishes"), |ui| {
        scheme_row(ui, state, &ids);
        for surface in [SurfaceKind::floor(), SurfaceKind::wall(), SurfaceKind::ceiling(), SurfaceKind::base()] {
            surface_row(ui, state, &ids, &surface);
        }
    });
}

fn scheme_options(p: &Project) -> Vec<OptionRow<FinishSchemeId>> {
    let mut list: Vec<&FinishScheme> = p.finish_schemes.values().collect();
    list.sort_by_cached_key(|s| (s.name.to_lowercase(), s.id));
    list.into_iter().map(|s| OptionRow { value: s.id, label: s.name.clone(), tip: String::new() }).collect()
}

/// The rooms of `ids` whose scheme is not `scheme`: those a pick of it changes.
fn rooms_off_scheme(project: &Project, ids: &[u64], scheme: Option<FinishSchemeId>) -> Vec<u64> {
    ids.iter().copied().filter(|id| room(project, *id).is_some_and(|r| r.finishes.scheme != scheme)).collect()
}

fn scheme_row(ui: &mut egui::Ui, state: &mut AppState, ids: &[u64]) {
    let p = state.project();
    let selected = rooms(p, ids);
    // `None`: the rooms differ; `Some(None)`: no room follows a scheme.
    let common = shared(&selected.iter().map(|r| r.finishes.scheme).collect::<Vec<_>>());
    let current = common.flatten();
    let shown = match common {
        None => t!("props-varies"),
        Some(id) => {
            id.and_then(|id| p.finish_scheme_by_id(id)).map(|s| s.name.clone()).unwrap_or_else(|| t!("fm-not-set"))
        }
    };
    let mut entries = vec![(Pick::Clear, t!("fm-not-set"), common == Some(None))];
    if current.is_some() && selected.iter().any(|r| !r.finishes.surfaces.is_empty()) {
        entries.push((Pick::ClearOverrides, t!("fm-palette-clear-overrides"), false));
    }
    let label = t!("fm-scheme");
    let picker = Picker {
        id: egui::Id::new(("finish-palette", "scheme", ids)),
        label: &label,
        shown: &shown,
        hover: "",
        empty: t!("fm-palette-no-schemes"),
        entries,
        current,
    };
    let picked = row(ui, &label, |ui| picker.show(ui, || scheme_options(p)).pick);
    let (rooms, scheme) = match picked {
        None => return,
        Some(Pick::Clear) => (rooms_off_scheme(p, ids, None), None),
        // Applying the followed scheme again is what drops the overrides.
        Some(Pick::ClearOverrides) => (ids.to_vec(), current),
        Some(Pick::Value(id)) => (rooms_off_scheme(p, ids, Some(id)), Some(id)),
    };
    if rooms.is_empty() {
        return;
    }
    match scheme {
        Some(id) => {
            actions::run_command(state, cmd::RoomFinishSet { rooms, surface: None, finish: None, scheme: Some(id.0) });
        }
        None => {
            actions::run_command(state, cmd::RoomFinishClear { rooms, surface: None });
        }
    }
}

fn surface_row(ui: &mut egui::Ui, state: &mut AppState, ids: &[u64], surface: &SurfaceKind) {
    let label = surface_label(surface);
    let id = egui::Id::new(("finish-palette", surface.as_str(), ids));
    row(ui, &label, |ui| surface_picker(ui, state, ids, surface, SurfacePicker { id, label: &label, mark: true }));
}
