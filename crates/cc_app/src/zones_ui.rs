//! Zones in the application: the Zones dialog (*Manage → Zones*: the
//! project's zones with their color, name, number, description, rooms and
//! area; the selected rooms put in a zone) and the zone row of a room's
//! properties. Every change goes through the engine's commands; OK keeps
//! the dialog's changes, Cancel undoes them.

use crate::graphics_dialog::{Edits, key, run};
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::table::row;
use crate::theme::PALETTE;
use cc_core::{ElementId, ElementKind, ZoneId};
use cc_engine::Ref;
use cc_engine::commands::zones as cmd;
use cc_views::format;
use egui::{Context, RichText, Ui};
use std::collections::BTreeMap;

/// A text being typed, sent when the field loses focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Name,
    Number,
    Description,
}

/// The open Zones dialog.
pub struct ZonesDialog {
    selected: Option<ZoneId>,
    drafts: BTreeMap<(ZoneId, Field), String>,
    edits: Edits,
}

pub fn open(state: &mut AppState) {
    let selected = state.project().zones.first().map(|z| z.id);
    let edits = Edits::begin(state);
    state.dialogs.zones = Some(ZonesDialog { selected, drafts: BTreeMap::new(), edits });
}

/// The selected rooms.
fn selected_rooms(state: &AppState) -> Vec<u64> {
    let p = state.project();
    state
        .selection
        .iter()
        .filter(|id| matches!(p.element(**id).map(|e| &e.kind), Some(ElementKind::Room(_))))
        .map(|id| id.0)
        .collect()
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(d) = state.dialogs.zones.as_mut() else { return };
    let mut selected = d.selected;
    let mut drafts = std::mem::take(&mut d.drafts);
    selected = selected.filter(|id| state.project().zone(*id).is_some());
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("zones", t!("dlg-zones")).width(900.0).show(
        ctx,
        |ui| body(ui, state, &mut selected, &mut drafts),
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if let Some(d) = state.dialogs.zones.as_mut() {
        (d.selected, d.drafts) = (selected, drafts);
    }
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if let Some(keep) = close
        && let Some(d) = state.dialogs.zones.take()
    {
        d.edits.finish(state, keep);
    }
}

/// A name no zone has yet.
fn new_name(state: &AppState) -> String {
    let names: Vec<String> = state.project().zones.iter().map(|z| z.name.to_lowercase()).collect();
    (1..10_000)
        .map(|n| t!("zone-default-name", "n" => n))
        .find(|n| !names.contains(&n.to_lowercase()))
        .unwrap_or_default()
}

fn body(
    ui: &mut Ui,
    state: &mut AppState,
    selected: &mut Option<ZoneId>,
    drafts: &mut BTreeMap<(ZoneId, Field), String>,
) {
    ui.label(RichText::new(t!("zone-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(10.0);
    let rooms = selected_rooms(state);
    let zones = state.project().zones.clone();
    settings::list_title(ui, &t!("dlg-zones"), Some(zones.len()), |ui| {
        let tip = t!("zone-add-tip", "count" => rooms.len());
        if settings::button(ui, true, &t!("zone-add")).on_hover_text(tip).clicked() {
            let command = cmd::ZoneCreate { name: new_name(state), rooms: rooms.clone(), ..Default::default() };
            if let Some(out) = crate::actions::run_command(state, command) {
                *selected = out["id"].as_u64().map(ZoneId);
            }
        }
    });
    if zones.is_empty() {
        settings::empty_state(ui, Icon::Zones, &t!("zone-empty"));
        return;
    }
    // Areas and room counts read through the engine's query.
    let listed = state.session.run(cmd::ZonesList {}).unwrap_or_default();
    let stats = |id: ZoneId| {
        listed
            .as_array()
            .and_then(|a| a.iter().find(|z| z["id"].as_u64() == Some(id.0)))
            .map(|z| (z["rooms"].as_array().map_or(0, Vec::len), z["area"].as_f64().unwrap_or(0.0)))
            .unwrap_or_default()
    };
    let fixed = [36.0, 170.0, 80.0, 0.0, 60.0, 96.0];
    egui::ScrollArea::vertical().max_height(340.0).auto_shrink([false, true]).show(ui, |ui| {
        settings::card(ui, |ui| {
            let flexible = (ui.available_width()
                - 2.0 * settings::ROW_PAD_X
                - fixed.iter().sum::<f32>()
                - 40.0
                - 7.0 * settings::CELL_GAP)
                .max(140.0);
            let widths = [fixed[0], fixed[1], fixed[2], flexible, fixed[4], fixed[5]];
            let names = [
                String::new(),
                t!("prop-name"),
                t!("zone-number"),
                t!("zone-description"),
                t!("zone-rooms"),
                t!("zone-area"),
            ];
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
            let count = zones.len();
            for (i, z) in zones.iter().enumerate() {
                let on = *selected == Some(z.id);
                let (room_count, area) = stats(z.id);
                let (_, line) = settings::card_row(ui, z.id.0, 44.0, on, i + 1 == count, |ui| {
                    settings::cell(ui, widths[0], |ui| {
                        let [r, g, b] = z.color;
                        let mut color = egui::Color32::from_rgb(r, g, b);
                        if ui.color_edit_button_srgba(&mut color).changed() {
                            let command = cmd::ZoneSet {
                                zone: Ref::Id(z.id.0),
                                color: Some([color.r(), color.g(), color.b()]),
                                ..Default::default()
                            };
                            run(state, Some(key(("zone-color", z.id.0))), command);
                        }
                    });
                    let texts = [
                        (Field::Name, &z.name, widths[1]),
                        (Field::Number, &z.number, widths[2]),
                        (Field::Description, &z.description, widths[3]),
                    ];
                    for (field, current, w) in texts {
                        settings::cell(ui, w, |ui| {
                            let slot = (z.id, field);
                            let mut text = drafts.get(&slot).cloned().unwrap_or_else(|| current.clone());
                            settings::framed(ui);
                            let edit = ui.add(settings::text_edit(&mut text, w));
                            if edit.changed() {
                                drafts.insert(slot, text);
                            }
                            if edit.lost_focus()
                                && let Some(text) = drafts.remove(&slot).filter(|t| t.trim() != current.trim())
                            {
                                let mut command = cmd::ZoneSet { zone: Ref::Id(z.id.0), ..Default::default() };
                                match field {
                                    Field::Name => command.name = Some(text),
                                    Field::Number => command.number = Some(text),
                                    Field::Description => command.description = Some(text),
                                }
                                run(state, None, command);
                            }
                        });
                    }
                    settings::cell(ui, widths[4], |ui| {
                        let color = if room_count > 0 { PALETTE.accent } else { PALETTE.text_faint };
                        settings::badge(ui, &room_count.to_string(), color);
                    });
                    settings::cell(ui, widths[5], |ui| {
                        ui.label(format::area(area));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = t!("zone-delete", "name" => z.name.clone());
                        if settings::icon_button(ui, Icon::Close, &label, true, true).clicked() {
                            run(state, None, cmd::ZoneDelete { zone: Ref::Id(z.id.0) });
                        }
                    });
                });
                if line.clicked() {
                    *selected = Some(z.id);
                }
            }
        });
    });
    // The selected rooms go into the selected zone.
    let Some(zone) = *selected else { return };
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let label = t!("zone-assign", "count" => rooms.len());
        if settings::button(ui, !rooms.is_empty(), &label).on_hover_text(t!("zone-assign-tip")).clicked() {
            run(state, None, cmd::ZoneSet { zone: Ref::Id(zone.0), add: rooms.clone(), ..Default::default() });
        }
        let label = t!("zone-unassign", "count" => rooms.len());
        if settings::button(ui, !rooms.is_empty(), &label).clicked() {
            run(state, None, cmd::ZoneSet { zone: Ref::Id(zone.0), remove: rooms, ..Default::default() });
        }
    });
}

/// The zone row of a room's properties.
pub fn room_row(ui: &mut Ui, state: &mut AppState, id: ElementId, current: Option<ZoneId>) {
    let mut items: Vec<(Option<ZoneId>, String)> = vec![(None, t!("zone-none"))];
    items.extend(state.project().zones.iter().map(|z| (Some(z.id), z.name.clone())));
    let mut zone = current;
    let changed =
        row(ui, &t!("prop-zone"), |ui| settings::combo_items(ui, ("room-zone", id.0), 180.0, &mut zone, &items));
    if changed {
        crate::engine_edit::element(state, id, None, |e| {
            if let ElementKind::Room(r) = &mut e.kind {
                r.zone = zone;
            }
        });
    }
}
