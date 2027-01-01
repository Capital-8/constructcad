//! The project's Measurements & Quantities dialog (*Manage → Project →
//! Measurements & Quantities*): how quantities are derived across the
//! project, starting with a Room Finishes page. Every change runs
//! `finish_measurement_set` inside one undoable dialog session; OK keeps
//! the edits and Cancel undoes them all.

use crate::dialog::{Dialog, session};
use crate::graphics_dialog::key;
use crate::i18n::tr;
use crate::icons::Icon;
use crate::properties;
use crate::settings::{self, Segment};
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::Units;
use cc_core::finish::AreaBasis;
use cc_engine::commands::finishes as cmd;
use cc_views::format;
use egui::{Context, RichText, Ui};

/// Width of the dialog body.
const WIDTH: f32 = 900.0;
/// Height of the sidebar page body.
const HEIGHT: f32 = 500.0;

/// The open Measurements & Quantities dialog.
#[derive(Default)]
pub struct MeasurementsDialog {
    error: Option<String>,
}

/// Open the Measurements & Quantities dialog (as a new, undoable dialog session).
pub fn open(state: &mut AppState) {
    if state.dialogs.measurements.is_none() {
        state.dialogs.measurements = Some(MeasurementsDialog::default());
    }
}

/// Show the Measurements & Quantities dialog if it is open.
pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.measurements.take() else { return };
    session::begin(state);
    let mut ok = 0;
    let response = Dialog::new("measurements", t!("cmd-measurements")).width(WIDTH).flush().show(
        ctx,
        |ui| {
            settings::sidebar_layout(ui, &t!("cmd-measurements"), HEIGHT, |ui, pane| match pane {
                settings::Pane::Sidebar => {
                    settings::nav_item(ui, Icon::Finish, &t!("meas-page-room-finishes"), true);
                }
                settings::Pane::Page => room_finishes_page(ui, state, &mut d),
            });
        },
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if crate::dialogs::ok_cancel(state, &response, ok) {
        state.dialogs.measurements = None;
    } else {
        state.dialogs.measurements = Some(d);
    }
}

fn threshold_drag<'a>(value: &'a mut f64, units: &Units, comma: bool) -> egui::DragValue<'a> {
    let format_units = units.clone();
    let parse_units = units.clone();
    properties::number_drag(value)
        .speed(0.05)
        .range(0.0..=100.0)
        .custom_formatter(move |v, _| format::area_with(&format_units, comma, v))
        .custom_parser(move |s| format::parse_area_with(&parse_units, s))
}

fn number_field(ui: &mut Ui, value: &mut f64, units: &Units, comma: bool) -> egui::Response {
    ui.scope(|ui| {
        settings::framed(ui);
        ui.spacing_mut().interact_size = egui::vec2(110.0, 28.0);
        ui.add(threshold_drag(value, units, comma))
    })
    .inner
}

fn room_finishes_page(ui: &mut Ui, state: &mut AppState, d: &mut MeasurementsDialog) {
    const BASIS: u8 = 1;
    const THRESHOLD: u8 = 2;
    const WALLS: u8 = 4;
    const DOORS: u8 = 8;
    let units = state.project().units.clone();
    let comma = crate::i18n::language().decimal_comma();
    let mut m = state.project().finish_measurement.clone();
    let old = m.clone();
    let mut changed: u8 = 0;
    let mut drag_merge: Option<u64> = None;
    let mut drag_stopped = false;
    settings::page(
        ui,
        "measurements-room-finishes",
        &t!("meas-room-finishes-title"),
        &t!("meas-room-finishes-desc"),
        true,
        |ui| {
            if let Some(message) = &d.error {
                ui.label(RichText::new(message).size(12.0).color(PALETTE.danger));
                ui.add_space(6.0);
            }
            settings::group(ui, &t!("meas-group-basis"));
            settings::setting(ui, &t!("meas-area-basis"), Some(&t!("meas-area-basis-desc")), |ui| {
                let options = vec![
                    Segment {
                        value: AreaBasis::Net,
                        text: tr("meas-basis-net"),
                        text_size: 12.5,
                        name: tr("meas-basis-net"),
                    },
                    Segment {
                        value: AreaBasis::Gross,
                        text: tr("meas-basis-gross"),
                        text_size: 12.5,
                        name: tr("meas-basis-gross"),
                    },
                ];
                if settings::segmented(ui, &mut m.area_basis, options) {
                    changed |= BASIS;
                }
            });
            settings::setting(ui, &t!("meas-opening-threshold"), Some(&t!("meas-opening-threshold-desc")), |ui| {
                let r = number_field(ui, &mut m.opening_threshold, &units, comma);
                if r.changed() {
                    changed |= THRESHOLD;
                    drag_merge = Some(key("measurements-threshold"));
                }
                if r.drag_stopped() || r.lost_focus() {
                    drag_stopped = true;
                }
            });
            if settings::switch_setting(
                ui,
                &t!("meas-deduct-walls"),
                Some(&t!("meas-deduct-walls-desc")),
                &mut m.deduct_openings_from_walls,
            )
            .changed()
            {
                changed |= WALLS;
            }
            if settings::switch_setting(
                ui,
                &t!("meas-deduct-base"),
                Some(&t!("meas-deduct-base-desc")),
                &mut m.deduct_doors_from_base,
            )
            .changed()
            {
                changed |= DOORS;
            }
            settings::group(ui, &t!("meas-note-group"));
            settings::note(ui, &crate::i18n::finish_measurement_note(&old, &units, comma));
        },
    );
    if changed != 0 {
        let command = cmd::FinishMeasurementSet {
            area_basis: Some(match m.area_basis {
                AreaBasis::Net => cmd::AreaBasisArg::Net,
                AreaBasis::Gross => cmd::AreaBasisArg::Gross,
            }),
            opening_threshold: Some(m.opening_threshold),
            deduct_openings_from_walls: Some(m.deduct_openings_from_walls),
            deduct_doors_from_base: Some(m.deduct_doors_from_base),
        };
        let merge = (changed == THRESHOLD).then_some(drag_merge).flatten();
        let result = match merge {
            Some(k) => state.session.run_merged(k, command),
            None => state.session.run(command),
        };
        match result {
            Ok(_) => d.error = None,
            Err(e) => d.error = Some(e.message),
        }
    }
    if drag_stopped {
        state.session.doc.break_merge();
    }
}
