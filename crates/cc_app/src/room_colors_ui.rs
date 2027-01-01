//! Room colors in the application: the *Room Colors* row of a floor plan's
//! properties (by which value, or none) and the Room Colors dialog (the
//! color of each value, the legend's title, place and ranges). Every change
//! is a `room_colors_set`; the dialog's OK keeps them, Cancel undoes them.

use crate::graphics_dialog::{Edits, run};
use crate::i18n::tr;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::table::row;
use crate::theme::PALETTE;
use cc_core::room_colors::{ColorBy, MAX_AREA_STEP, MIN_AREA_STEP, to_hex};
use cc_core::{ViewId, ViewKind};
use cc_engine::Ref;
use cc_engine::commands::room_colors::RoomColorsSet;
use egui::{Context, RichText, Ui};

/// Whether `view` can color its rooms (a floor plan of the architecture).
pub fn applies(state: &AppState, view: ViewId) -> bool {
    matches!(state.project().view(view).map(|v| &v.kind), Some(ViewKind::FloorPlan { structural: false, .. }))
}

/// The *Room Colors* rows of a floor plan's properties: the value that
/// colors its rooms (or none) and the button that opens the dialog.
pub fn rows(ui: &mut Ui, state: &mut AppState, id: ViewId) {
    if !applies(state, id) {
        return;
    }
    let current = state.project().view(id).and_then(|v| v.room_colors.as_ref().map(|c| c.by));
    let mut chosen = current;
    let name = |by: Option<ColorBy>| by.map_or_else(|| t!("room-colors-off"), |b| tr(b.key()));
    row(ui, &t!("prop-room-colors"), |ui| {
        egui::ComboBox::from_id_salt(("room-colors", id.0)).selected_text(name(current)).show_ui(ui, |ui| {
            ui.selectable_value(&mut chosen, None, name(None));
            for by in ColorBy::ALL {
                ui.selectable_value(&mut chosen, Some(by), name(Some(by)));
            }
        });
    });
    if chosen != current {
        let command = match chosen {
            Some(by) => RoomColorsSet { view: Ref::Id(id.0), by: Some(by.code().into()), ..Default::default() },
            None => RoomColorsSet { view: Ref::Id(id.0), remove: true, ..Default::default() },
        };
        crate::actions::run_command(state, command);
    }
    if current.is_some() {
        row(ui, "", |ui| {
            if ui.button(t!("room-colors-edit")).clicked() {
                open(state, id);
            }
        });
    }
}

/// The open Room Colors dialog of a plan.
pub struct RoomColorsDialog {
    view: ViewId,
    /// The legend's title while it is typed.
    title: Option<String>,
    edits: Edits,
}

pub fn open(state: &mut AppState, view: ViewId) {
    let edits = Edits::begin(state);
    state.dialogs.room_colors = Some(RoomColorsDialog { view, title: None, edits });
}

/// A merge key for dragged values of `view` (`what` tells them apart).
fn merge(view: ViewId, what: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    ("room-colors", view.0, what).hash(&mut h);
    h.finish()
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(d) = state.dialogs.room_colors.as_mut() else { return };
    let id = d.view;
    let mut title_draft = d.title.take();
    let Some(colors) = state.project().view(id).and_then(|v| v.room_colors.clone()) else {
        // The plan stopped coloring its rooms (undone, removed): nothing to edit.
        if let Some(d) = state.dialogs.room_colors.take() {
            d.edits.finish(state, true);
        }
        return;
    };
    state.session.view_geometry(id);
    let entries = {
        let p = state.project();
        match p.view(id) {
            Some(view) => cc_views::room_colors::entries(p, state.session.geom_for(id), view, &tr),
            None => Vec::new(),
        }
    };
    let view = Ref::Id(id.0);
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("room-colors", t!("dlg-room-colors")).width(620.0).show(
        ctx,
        |ui| {
            let hint = t!("room-colors-hint", "by" => tr(colors.by.key()));
            ui.label(RichText::new(hint).size(12.0).color(PALETTE.text_muted));
            ui.add_space(10.0);
            settings::list_title(ui, &t!("room-colors-values"), Some(entries.len()), |_| {});
            let widths = [40.0, 250.0, 70.0, 110.0];
            settings::card(ui, |ui| {
                let names = [String::new(), t!("room-colors-value"), t!("room-colors-rooms"), tr("col-area")];
                let mut x = 0.0;
                let columns: Vec<(f32, String)> = names
                    .into_iter()
                    .zip(widths)
                    .map(|(n, w)| {
                        let at = x;
                        x += w + settings::CELL_GAP;
                        (at, n)
                    })
                    .collect();
                settings::card_header(ui, &columns);
                let count = entries.len();
                for (i, e) in entries.iter().enumerate() {
                    settings::card_row(ui, ("room-color", i), 34.0, false, i + 1 == count, |ui| {
                        settings::cell(ui, widths[0], |ui| {
                            let mut rgb = e.color;
                            let r = ui.color_edit_button_srgb(&mut rgb);
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::ColorButton, true, e.label.clone())
                            });
                            if rgb != e.color {
                                let colors = [(e.key.clone(), Some(to_hex(rgb)))].into_iter().collect();
                                let command =
                                    RoomColorsSet { view: view.clone(), colors: Some(colors), ..Default::default() };
                                run(state, Some(merge(id, &e.key)), command);
                            }
                        });
                        settings::cell(ui, widths[1], |ui| {
                            ui.label(&e.label);
                        });
                        settings::cell(ui, widths[2], |ui| {
                            ui.label(e.count.to_string());
                        });
                        settings::cell(ui, widths[3], |ui| {
                            ui.label(cc_views::format::area(e.area));
                        });
                    });
                }
            });
            if entries.is_empty() {
                ui.label(RichText::new(t!("room-colors-empty")).color(PALETTE.text_muted));
            }
            ui.add_space(12.0);
            settings::group(ui, &t!("room-colors-legend"));
            let mut legend = colors.legend;
            if settings::switch_setting(ui, &t!("room-colors-show-legend"), None, &mut legend).changed() {
                run(state, None, RoomColorsSet { view: view.clone(), legend: Some(legend), ..Default::default() });
            }
            settings::setting(ui, &t!("room-colors-title"), Some(&t!("room-colors-title-tip")), |ui| {
                let mut text = title_draft.clone().unwrap_or_else(|| colors.title.clone());
                settings::framed(ui);
                let r = ui.add(settings::text_edit(&mut text, 220.0));
                if r.changed() {
                    title_draft = Some(text.clone());
                }
                if r.lost_focus() && text.trim() != colors.title {
                    title_draft = None;
                    let command = RoomColorsSet { view: view.clone(), title: Some(text), ..Default::default() };
                    run(state, None, command);
                }
            });
            settings::setting(ui, &t!("room-colors-place"), Some(&t!("room-colors-place-tip")), |ui| {
                let placed = colors.legend_at.is_some();
                if ui.add_enabled(placed, egui::Button::new(t!("room-colors-beside"))).clicked() {
                    let command = RoomColorsSet { view: view.clone(), legend_at: Some(None), ..Default::default() };
                    run(state, None, command);
                }
            });
            if colors.by == ColorBy::Area {
                settings::setting(ui, &t!("room-colors-step"), Some(&t!("room-colors-step-tip")), |ui| {
                    let mut step = colors.area_step;
                    let r = ui.add(crate::properties::number_drag(&mut step).range(MIN_AREA_STEP..=MAX_AREA_STEP));
                    if r.changed() && step != colors.area_step {
                        let command = RoomColorsSet { view: view.clone(), area_step: Some(step), ..Default::default() };
                        run(state, Some(merge(id, "step")), command);
                    }
                });
            }
        },
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if let Some(d) = state.dialogs.room_colors.as_mut() {
        d.title = title_draft;
    }
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if let Some(keep) = close
        && let Some(d) = state.dialogs.room_colors.take()
    {
        d.edits.finish(state, keep);
    }
}
