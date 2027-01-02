//! *Modify | Walls → Wall Sweep*: the dialog that runs `wall_sweep_create`
//! on the selected walls (moldings and reveals, see
//! [`cc_core::wall_sweep`]), and the rows of a sweep that runs along a wall.

use crate::dialog::Dialog;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::table::{checkbox, row};
use crate::theme::PALETTE;
use cc_core::profile_sweep::Sweep;
use cc_core::wall_sweep::SweepHost;
use cc_core::{Category, ElementId, ElementKind, ElementTypeId};
use cc_engine::Ref;
use cc_engine::commands::sweep::WallSweepCreate;
use egui::{Context, Ui};

/// The faces a new sweep goes on: the codes of `wall_sweep_create`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faces {
    Interior,
    Exterior,
    Both,
}

impl Faces {
    fn code(self) -> &'static str {
        match self {
            Faces::Interior => "interior",
            Faces::Exterior => "exterior",
            Faces::Both => "both",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WallSweepDialog {
    /// Cut into the wall instead of standing off it.
    pub reveal: bool,
    /// `None`: the project has no sweep type yet and gets a baseboard.
    pub type_id: Option<ElementTypeId>,
    pub faces: Faces,
    pub from_top: bool,
    pub height: f64,
    pub error: Option<String>,
}

pub fn open(state: &mut AppState) {
    state.dialogs.wall_sweep = Some(WallSweepDialog {
        reveal: false,
        type_id: state.project().default_type(Category::Sweep),
        faces: Faces::Interior,
        from_top: false,
        height: 0.0,
        error: None,
    });
}

/// The command OK runs for `walls`.
pub fn command(d: &WallSweepDialog, walls: &[ElementId]) -> WallSweepCreate {
    WallSweepCreate {
        walls: walls.iter().map(|w| w.0).collect(),
        side: Some(d.faces.code().into()),
        height: Some(d.height),
        from_top: d.from_top,
        reveal: d.reveal,
        type_ref: d.type_id.map(|t| Ref::Id(t.0)),
    }
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.wall_sweep.clone() else { return };
    let mut types: Vec<(Option<ElementTypeId>, String)> =
        state.project().types_of(Category::Sweep).map(|t| (Some(t.id), t.name.clone())).collect();
    if types.is_empty() {
        types.push((None, crate::i18n::tr(state.project().defaults().baseboard.0)));
    }
    let shapes = [(false, t!("opt-wall-sweep-molding")), (true, t!("opt-wall-sweep-reveal"))];
    let faces = [
        (Faces::Interior, t!("opt-face-interior")),
        (Faces::Exterior, t!("opt-face-exterior")),
        (Faces::Both, t!("opt-face-both")),
    ];
    let from = [(false, t!("opt-from-wall-base")), (true, t!("opt-from-wall-top"))];
    let mut ok = None;
    let response = Dialog::new("wall-sweep", t!("cmd-wall-sweep")).width(480.0).show(
        ctx,
        |ui| {
            const W: f32 = 220.0;
            settings::setting(ui, &t!("prop-wall-sweep-shape"), Some(&t!("hint-wall-sweep-shape")), |ui| {
                settings::combo_items(ui, "ws-shape", W, &mut d.reveal, &shapes);
            });
            settings::setting(ui, &t!("prop-wall-sweep-profile"), None, |ui| {
                settings::combo_items(ui, "ws-type", W, &mut d.type_id, &types);
            });
            settings::setting(ui, &t!("prop-wall-sweep-face"), None, |ui| {
                settings::combo_items(ui, "ws-face", W, &mut d.faces, &faces);
            });
            settings::setting(ui, &t!("prop-wall-sweep-from"), None, |ui| {
                settings::combo_items(ui, "ws-from", W, &mut d.from_top, &from);
            });
            settings::setting(ui, &t!("prop-height"), None, |ui| {
                settings::drag(ui, crate::properties::length_drag(&mut d.height).range(0.0..=100.0));
            });
            if let Some(e) = &d.error {
                ui.add_space(6.0);
                settings::callout(ui, PALETTE.danger, e);
            }
        },
        |f| {
            ok = Some(f.primary(t!("action-ok")));
            f.secondary(t!("action-cancel"));
        },
    );
    if response.clicked.is_some() && response.clicked == ok {
        let p = state.project();
        let walls: Vec<ElementId> = state
            .selection
            .iter()
            .copied()
            .filter(|id| p.element(*id).is_some_and(|e| e.as_wall().is_some()))
            .collect();
        match state.session.run(command(&d, &walls)) {
            Ok(out) => {
                let ids = out["ids"].as_array().cloned().unwrap_or_default();
                state.selection = ids.iter().filter_map(|i| i.as_u64()).map(ElementId).collect();
                state.dialogs.wall_sweep = None;
            }
            Err(e) => {
                d.error = Some(e.message);
                state.dialogs.wall_sweep = Some(d);
            }
        }
        return;
    }
    if response.clicked.is_some() || response.dismissed {
        state.dialogs.wall_sweep = None;
    } else {
        state.dialogs.wall_sweep = Some(d);
    }
}

fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut SweepHost)) {
    crate::engine_edit::element(state, id, Some(crate::properties::key((id, field))), |e| {
        if let ElementKind::Sweep(Sweep { host: Some(h), .. }) = &mut e.kind {
            f(h);
        }
    });
}

/// The constraints of sweep `id`, which runs along a wall: the wall, the
/// face, and the height from the wall's base or top.
pub fn rows(ui: &mut Ui, state: &mut AppState, id: ElementId, host: SweepHost) {
    let name = state.project().element(host.wall).map(|e| state.project().type_name(e.type_id).to_string());
    if row(ui, &t!("prop-wall-sweep-host"), |ui| ui.button(name.unwrap_or_default())).clicked() {
        state.selection = std::collections::BTreeSet::from([host.wall]);
    }
    let mut height = host.height;
    let drag = row(ui, &t!("prop-height"), |ui| ui.add(crate::properties::length_drag(&mut height).range(0.0..=100.0)));
    if drag.changed() {
        edit(state, id, "height", |h| h.height = height);
    }
    let (mut from_top, mut right, mut reveal) = (host.from_top, host.right, host.reveal);
    if row(ui, &t!("opt-from-wall-top"), |ui| checkbox(ui, &mut from_top)).changed() {
        edit(state, id, "from-top", |h| h.from_top = from_top);
    }
    if row(ui, &t!("opt-face-interior"), |ui| checkbox(ui, &mut right)).changed() {
        edit(state, id, "right", |h| h.right = right);
    }
    if row(ui, &t!("opt-wall-sweep-reveal"), |ui| checkbox(ui, &mut reveal)).changed() {
        edit(state, id, "reveal", |h| h.reveal = reveal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_runs_along_the_selected_walls() {
        let mut state = AppState::new(cc_core::Document::new(cc_core::Project::from_template()));
        let args = serde_json::json!({"start": [0, 0], "end": [4, 0]});
        let wall = ElementId(state.session.execute("wall_create", args).unwrap()["id"].as_u64().unwrap());
        open(&mut state);
        let d = WallSweepDialog { faces: Faces::Both, height: 0.5, ..state.dialogs.wall_sweep.clone().unwrap() };
        state.session.run(command(&d, &[wall])).unwrap();
        let hosts: Vec<(ElementId, SweepHost)> =
            state.project().sweeps_of(wall).filter_map(|(e, s)| Some((e.id, s.host?))).collect();
        assert_eq!(hosts.iter().map(|(_, h)| (h.right, h.height)).collect::<Vec<_>>(), [(false, 0.5), (true, 0.5)]);
        // A row of the properties changes the host, and the sweep follows.
        edit(&mut state, hosts[0].0, "height", |h| h.height = 1.25);
        let (_, sweep) = state.project().sweeps_of(wall).next().unwrap();
        assert!((sweep.base_offset - 1.25).abs() < 1e-9, "{sweep:?}");
    }
}
