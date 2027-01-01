//! Revisions in the application: the Revisions dialog (*View → Revisions*:
//! the project's sequence of revisions with their dates, descriptions,
//! who they are issued to and by, and whether they are issued; how they
//! are numbered), the Revision Cloud tool (a sketch in the active view,
//! `revision_cloud_create`) and the revision row of a selected cloud.
//! Every change goes through the engine's commands; OK keeps the dialog's
//! changes, Cancel undoes them.

use crate::graphics_dialog::{Edits, run};
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::table::{readonly_row, row, section};
use crate::theme::PALETTE;
use cc_core::region::Region;
use cc_core::revision::RevisionNumbering;
use cc_core::{ElementId, ElementKind, RevisionId};
use cc_engine::Ref;
use cc_engine::commands::revisions as cmd;
use egui::{Context, RichText, Ui};
use std::collections::BTreeMap;

/// A text being typed, sent when the field loses focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Date,
    Description,
    IssuedTo,
    IssuedBy,
}

/// The open Revisions dialog.
pub struct RevisionsDialog {
    selected: Option<RevisionId>,
    drafts: BTreeMap<(RevisionId, Field), String>,
    edits: Edits,
}

pub fn open(state: &mut AppState) {
    let selected = state.project().revisions.last().map(|r| r.id);
    let edits = Edits::begin(state);
    state.dialogs.revisions = Some(RevisionsDialog { selected, drafts: BTreeMap::new(), edits });
}

/// A revision's text as a `revision_set` command.
fn set_text(id: RevisionId, field: Field, text: String) -> cmd::RevisionSet {
    let mut texts = cmd::RevisionTexts::default();
    match field {
        Field::Date => texts.date = Some(text),
        Field::Description => texts.description = Some(text),
        Field::IssuedTo => texts.issued_to = Some(text),
        Field::IssuedBy => texts.issued_by = Some(text),
    }
    cmd::RevisionSet { revision: Some(Ref::Id(id.0)), texts, ..Default::default() }
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(d) = state.dialogs.revisions.as_mut() else { return };
    let mut selected = d.selected;
    let mut drafts = std::mem::take(&mut d.drafts);
    selected = selected.filter(|id| state.project().revision(*id).is_some());
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("revisions", t!("dlg-revisions")).width(960.0).show(
        ctx,
        |ui| body(ui, state, &mut selected, &mut drafts),
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if let Some(d) = state.dialogs.revisions.as_mut() {
        (d.selected, d.drafts) = (selected, drafts);
    }
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if let Some(keep) = close
        && let Some(d) = state.dialogs.revisions.take()
    {
        d.edits.finish(state, keep);
    }
}

fn body(
    ui: &mut Ui,
    state: &mut AppState,
    selected: &mut Option<RevisionId>,
    drafts: &mut BTreeMap<(RevisionId, Field), String>,
) {
    ui.label(RichText::new(t!("rev-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(10.0);
    let mut numbering = state.project().revision_numbering;
    let options = RevisionNumbering::ALL
        .into_iter()
        .map(|n| settings::Segment { value: n, text: numbering_label(n), text_size: 12.0, name: numbering_label(n) })
        .collect();
    settings::setting_row(ui, &t!("rev-numbering"), Some(&t!("rev-numbering-desc")), |ui| {
        if settings::segmented(ui, &mut numbering, options) {
            let command = cmd::RevisionSet { numbering: Some(numbering.code().into()), ..Default::default() };
            run(state, None, command);
        }
    });
    ui.add_space(12.0);
    let revisions = state.project().revisions.clone();
    settings::list_title(ui, &t!("rev-list"), Some(revisions.len()), |ui| {
        if settings::button(ui, true, &t!("rev-add")).on_hover_text(t!("rev-add-tip")).clicked() {
            let date = {
                let (y, m, d) = crate::i18n::today();
                format!("{y:04}-{m:02}-{d:02}")
            };
            let texts = cmd::RevisionTexts { date: Some(date), ..Default::default() };
            if let Some(out) = crate::actions::run_command(state, cmd::RevisionCreate { texts }) {
                *selected = out["id"].as_u64().map(RevisionId);
            }
        }
    });
    if revisions.is_empty() {
        settings::empty_state(ui, Icon::Revisions, &t!("rev-empty"));
        return;
    }
    let fixed = [40.0, 104.0, 0.0, 130.0, 130.0, 56.0, 64.0];
    egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
        settings::card(ui, |ui| {
            let flexible = (ui.available_width()
                - 2.0 * settings::ROW_PAD_X
                - fixed.iter().sum::<f32>()
                - 64.0
                - 8.0 * settings::CELL_GAP)
                .max(140.0);
            let widths = [fixed[0], fixed[1], flexible, fixed[3], fixed[4], fixed[5], fixed[6]];
            let names = [
                t!("rev-number"),
                t!("rev-date"),
                t!("rev-description"),
                t!("rev-issued-to"),
                t!("rev-issued-by"),
                t!("rev-clouds"),
                t!("rev-issued"),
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
            let count = revisions.len();
            for (i, r) in revisions.iter().enumerate() {
                let on = *selected == Some(r.id);
                let number = state.project().revision_number(r.id).unwrap_or_default();
                let clouds = state.project().revision_clouds(r.id);
                let (_, line) = settings::card_row(ui, r.id.0, 44.0, on, i + 1 == count, |ui| {
                    settings::cell(ui, widths[0], |ui| {
                        ui.label(RichText::new(&number).strong());
                    });
                    let texts = [
                        (Field::Date, &r.date, widths[1]),
                        (Field::Description, &r.description, widths[2]),
                        (Field::IssuedTo, &r.issued_to, widths[3]),
                        (Field::IssuedBy, &r.issued_by, widths[4]),
                    ];
                    for (field, current, w) in texts {
                        settings::cell(ui, w, |ui| {
                            let key = (r.id, field);
                            let mut text = drafts.get(&key).cloned().unwrap_or_else(|| current.clone());
                            settings::framed(ui);
                            let edit = ui.add_enabled(!r.issued, settings::text_edit(&mut text, w));
                            if edit.changed() {
                                drafts.insert(key, text);
                            }
                            if edit.lost_focus()
                                && let Some(text) = drafts.remove(&key).filter(|t| t.trim() != current.trim())
                            {
                                run(state, None, set_text(r.id, field, text));
                            }
                        });
                    }
                    settings::cell(ui, widths[5], |ui| {
                        let color = if clouds > 0 { PALETTE.accent } else { PALETTE.text_faint };
                        settings::badge(ui, &clouds.to_string(), color);
                    });
                    settings::cell(ui, widths[6], |ui| {
                        let mut issued = r.issued;
                        if crate::table::checkbox(ui, &mut issued).changed() {
                            let command = cmd::RevisionSet {
                                revision: Some(Ref::Id(r.id.0)),
                                issued: Some(issued),
                                ..Default::default()
                            };
                            run(state, None, command);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let later = format!("{}: {number}", t!("rev-later"));
                        if settings::icon_button(ui, Icon::ChevronDown, &later, i + 1 < count, false).clicked() {
                            let command = cmd::RevisionSet {
                                revision: Some(Ref::Id(r.id.0)),
                                index: Some(i + 2),
                                ..Default::default()
                            };
                            run(state, None, command);
                            *selected = Some(r.id);
                        }
                        let earlier = format!("{}: {number}", t!("rev-earlier"));
                        if settings::icon_button(ui, Icon::ChevronUp, &earlier, i > 0, false).clicked() {
                            let command = cmd::RevisionSet {
                                revision: Some(Ref::Id(r.id.0)),
                                index: Some(i),
                                ..Default::default()
                            };
                            run(state, None, command);
                            *selected = Some(r.id);
                        }
                    });
                });
                if line.clicked() {
                    *selected = Some(r.id);
                }
            }
        });
    });
    delete_bar(ui, state, selected);
}

/// Deleting the selected revision: its clouds go with it, or to the
/// revision before it (after it, for the first).
fn delete_bar(ui: &mut Ui, state: &mut AppState, selected: &mut Option<RevisionId>) {
    let p = state.project();
    let Some(id) = *selected else { return };
    let Some(i) = p.revisions.iter().position(|r| r.id == id) else { return };
    let number = p.revision_number(id).unwrap_or_default();
    let clouds = p.revision_clouds(id);
    let neighbour = i.checked_sub(1).and_then(|j| p.revisions.get(j)).or(p.revisions.get(i + 1)).map(|r| r.id);
    ui.add_space(14.0);
    egui::Frame::new()
        .fill(PALETTE.danger.gamma_multiply(0.06))
        .stroke(egui::Stroke::new(1.0, PALETTE.danger.gamma_multiply(0.25)))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let text = if clouds == 0 { t!("rev-delete-none") } else { t!("rev-delete-clouds", "count" => clouds) };
                ui.label(RichText::new(text).color(PALETTE.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = t!("rev-delete", "number" => number.clone());
                    if crate::dialog::styled_button(ui, &label, crate::dialog::Style::Danger).clicked() {
                        // Clouds go to the neighbour, or with the revision when it is the only one.
                        let move_to = (clouds > 0).then_some(neighbour).flatten();
                        let command = cmd::RevisionDelete {
                            revision: Ref::Id(id.0),
                            delete_clouds: clouds > 0 && move_to.is_none(),
                            move_to: move_to.map(|m| Ref::Id(m.0)),
                        };
                        if run(state, None, command) {
                            *selected = neighbour;
                        }
                    }
                });
            });
        });
}

fn numbering_label(n: RevisionNumbering) -> String {
    match n {
        RevisionNumbering::Numeric => t!("rev-numbering-numeric"),
        RevisionNumbering::Alphabetic => t!("rev-numbering-alphabetic"),
    }
}

/// The properties of a selected revision cloud: its revision and view.
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, cloud: &Region) {
    let items: Vec<(Option<RevisionId>, String)> = {
        let p = state.project();
        p.revisions
            .iter()
            .map(|r| {
                let number = p.revision_number(r.id).unwrap_or_default();
                let label = if r.description.is_empty() { number } else { format!("{number} · {}", r.description) };
                (Some(r.id), label)
            })
            .collect()
    };
    section(ui, "revision-cloud", t!("section-revision"), |ui| {
        let mut revision = cloud.revision;
        let changed = row(ui, &t!("prop-revision"), |ui| {
            if items.is_empty() {
                ui.label(RichText::new(t!("rev-none")).color(PALETTE.text_muted));
                return false;
            }
            if revision.is_none() {
                revision = items.first().and_then(|(r, _)| *r);
            }
            settings::combo_items(ui, ("cloud-revision", id.0), 200.0, &mut revision, &items)
        });
        if changed {
            crate::engine_edit::element(state, id, None, |e| {
                if let ElementKind::RevisionCloud(r) = &mut e.kind {
                    r.revision = revision;
                }
            });
        }
        let p = state.project();
        if let Some(r) = cloud.revision.and_then(|r| p.revision(r)) {
            readonly_row(ui, &t!("rev-date"), r.date.clone());
            let issued = if r.issued { t!("rev-issued") } else { t!("rev-open") };
            readonly_row(ui, &t!("prop-revision-status"), issued);
        }
        let view = p.view(cloud.view).map(|v| v.name.clone()).unwrap_or_default();
        readonly_row(ui, &t!("prop-view"), view);
    });
}
