//! Linked models in the application: the Linked Models dialog
//! (*Insert → Coordination*): the project's links with their file and
//! whether it was read, where each is placed (offset and rotation), and
//! whether it is shown and halftone; links added from a file, removed, and
//! read again. Every change goes through the engine's commands; OK keeps
//! the dialog's changes, Cancel undoes them.

use crate::graphics_dialog::{Edits, key, run};
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::LinkId;
use cc_engine::Ref;
use cc_engine::commands::links as cmd;
use egui::{Context, RichText, Ui};
use serde_json::Value;
use std::collections::BTreeMap;

/// The open Linked Models dialog.
pub struct LinksDialog {
    /// Names being typed.
    names: BTreeMap<LinkId, String>,
    edits: Edits,
}

pub fn open(state: &mut AppState) {
    let edits = Edits::begin(state);
    state.dialogs.links = Some(LinksDialog { names: BTreeMap::new(), edits });
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.links.take() else { return };
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("linked-models", t!("dlg-links")).width(1000.0).show(
        ctx,
        |ui| body(ui, state, &mut d),
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    match close {
        Some(keep) => d.edits.finish(state, keep),
        None => state.dialogs.links = Some(d),
    }
}

/// Pick a file and link it.
pub fn add(state: &mut AppState) {
    let dialog = rfd::FileDialog::new()
        .add_filter(t!("file-filter-link"), &["ccad", "ifc"])
        .add_filter(t!("file-filter"), &["ccad"])
        .add_filter(t!("file-filter-ifc"), &["ifc"]);
    let Some(path) = dialog.pick_file() else { return };
    let command = cmd::LinkAdd { path, name: None, offset: None, rotation: None, halftone: false };
    if let Err(e) = state.session.run(command) {
        state.dialogs.error = Some(t!("msg-link-failed", "error" => e.message));
    }
}

fn set(id: LinkId) -> cmd::LinkSet {
    cmd::LinkSet { link: Ref::Id(id.0), ..Default::default() }
}

fn body(ui: &mut Ui, state: &mut AppState, d: &mut LinksDialog) {
    ui.label(RichText::new(t!("links-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(10.0);
    let listed: Vec<Value> =
        state.session.run(cmd::LinksList {}).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let mut adding = false;
    let mut reloading = false;
    settings::list_title(ui, &t!("dlg-links"), Some(listed.len()), |ui| {
        adding = settings::button(ui, true, &t!("links-add")).clicked();
        reloading = settings::button(ui, !listed.is_empty(), &t!("links-reload"))
            .on_hover_text(t!("links-reload-tip"))
            .clicked();
    });
    if adding {
        add(state);
        return;
    }
    if reloading {
        state.session.reload_links();
    }
    if listed.is_empty() {
        settings::empty_state(ui, Icon::LinkedModels, &t!("links-empty"));
        return;
    }
    egui::ScrollArea::vertical().max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
        settings::card(ui, |ui| {
            let fixed = [44.0, 170.0, 0.0, 74.0, 74.0, 74.0, 70.0, 64.0];
            let flexible = (ui.available_width()
                - 2.0 * settings::ROW_PAD_X
                - fixed.iter().sum::<f32>()
                - 32.0
                - 9.0 * settings::CELL_GAP)
                .max(150.0);
            let widths = [fixed[0], fixed[1], flexible, fixed[3], fixed[4], fixed[5], fixed[6], fixed[7]];
            let names = [
                t!("links-shown"),
                t!("prop-name"),
                t!("links-file"),
                "X".to_string(),
                "Y".to_string(),
                "Z".to_string(),
                t!("links-rotation"),
                t!("links-halftone"),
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
            let count = listed.len();
            for (i, l) in listed.iter().enumerate() {
                let Some(id) = l["id"].as_u64().map(LinkId) else { continue };
                let name = l["name"].as_str().unwrap_or_default().to_string();
                settings::card_row(ui, ("link", id.0), 44.0, false, i + 1 == count, |ui| {
                    settings::cell(ui, widths[0], |ui| {
                        let mut on = l["visible"].as_bool().unwrap_or(true);
                        if crate::table::checkbox(ui, &mut on).on_hover_text(t!("links-shown-tip")).changed() {
                            run(state, None, cmd::LinkSet { visible: Some(on), ..set(id) });
                        }
                    });
                    settings::cell(ui, widths[1], |ui| {
                        let mut text = d.names.get(&id).cloned().unwrap_or_else(|| name.clone());
                        settings::framed(ui);
                        let edit = ui.add(settings::text_edit(&mut text, widths[1]));
                        if edit.changed() {
                            d.names.insert(id, text);
                        }
                        if edit.lost_focus()
                            && let Some(text) = d.names.remove(&id).filter(|t| t.trim() != name.trim())
                        {
                            run(state, None, cmd::LinkSet { name: Some(text), ..set(id) });
                        }
                    });
                    settings::cell(ui, widths[2], |ui| {
                        ui.horizontal(|ui| {
                            match l["error"].as_str() {
                                Some(why) => {
                                    settings::badge(ui, &t!("links-not-read"), PALETTE.danger).on_hover_text(why);
                                }
                                None if l["loaded"].as_bool() == Some(true) => {
                                    let tip = t!("links-read-tip", "count" => l["elements"].as_u64().unwrap_or(0));
                                    settings::badge(ui, &t!("links-read"), PALETTE.accent).on_hover_text(tip);
                                }
                                None => {
                                    settings::badge(ui, &t!("links-hidden"), PALETTE.text_faint);
                                }
                            }
                            let path = l["path"].as_str().unwrap_or_default();
                            let file = l["file"].as_str().unwrap_or(path).to_string();
                            ui.add(egui::Label::new(RichText::new(path).color(PALETTE.text_muted)).truncate())
                                .on_hover_text(file);
                        });
                    });
                    let offset: Vec<f64> = l["offset"]
                        .as_array()
                        .map(|a| a.iter().filter_map(Value::as_f64).collect())
                        .unwrap_or_default();
                    for axis in 0..3 {
                        settings::cell(ui, widths[3 + axis], |ui| {
                            let mut v = offset.get(axis).copied().unwrap_or(0.0);
                            let drag = egui::DragValue::new(&mut v).speed(0.05).max_decimals(3).suffix(" m");
                            if settings::drag(ui, drag).changed() {
                                let mut o = [0.0; 3];
                                for (k, slot) in o.iter_mut().enumerate() {
                                    *slot = offset.get(k).copied().unwrap_or(0.0);
                                }
                                o[axis] = v;
                                let merge = key(("link-offset", id.0, axis));
                                run(state, Some(merge), cmd::LinkSet { offset: Some(o), ..set(id) });
                            }
                        });
                    }
                    settings::cell(ui, widths[6], |ui| {
                        let mut r = l["rotation"].as_f64().unwrap_or(0.0);
                        let drag = egui::DragValue::new(&mut r).speed(0.5).max_decimals(2).suffix("°");
                        if settings::drag(ui, drag).changed() {
                            run(
                                state,
                                Some(key(("link-rotation", id.0))),
                                cmd::LinkSet { rotation: Some(r), ..set(id) },
                            );
                        }
                    });
                    settings::cell(ui, widths[7], |ui| {
                        let mut on = l["halftone"].as_bool().unwrap_or(false);
                        if crate::table::checkbox(ui, &mut on).changed() {
                            run(state, None, cmd::LinkSet { halftone: Some(on), ..set(id) });
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = t!("links-remove", "name" => name.clone());
                        if settings::icon_button(ui, Icon::Close, &label, true, true).clicked() {
                            run(state, None, cmd::LinkRemove { link: Ref::Id(id.0) });
                        }
                    });
                });
            }
        });
    });
}
