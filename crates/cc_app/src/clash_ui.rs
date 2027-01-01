//! Clash detection in the application: the Clash Detection dialog
//! (*Insert → Coordination*). Its tests set categories of
//! set A against set B with a tolerance; a run lists the clashes, each
//! reviewed with a status and a note and shown in a 3D view. Its BCF tab
//! writes the open clashes to a BCF file and reads one to show its issues.
//! Every change goes through the engine's commands; OK keeps the dialog's
//! changes, Cancel undoes them.

use crate::graphics_dialog::{Edits, run};
use crate::i18n::tr;
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::clash::{ClashStatus, ClashTest};
use cc_core::{Category, ClashTestId, ElementId};
use cc_engine::Ref;
use cc_engine::commands::clash as cmd;
use cc_views::format;
use egui::{Context, RichText, Ui};
use glam::DVec3;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Tests,
    Bcf,
}

/// Where to look once the dialog closes.
struct Show {
    elements: Vec<ElementId>,
    target: DVec3,
    distance: f64,
    direction: Option<DVec3>,
}

/// The open Clash Detection dialog.
pub struct ClashDialog {
    tab: Tab,
    selected: Option<ClashTestId>,
    /// The name being typed.
    name: Option<(ClashTestId, String)>,
    /// Notes being typed, by test and clash number.
    notes: BTreeMap<(ClashTestId, usize), String>,
    /// Whether approved and resolved clashes are listed.
    closed: bool,
    /// The topics of the BCF file read.
    topics: Vec<Value>,
    show: Option<Show>,
    edits: Edits,
}

pub fn open(state: &mut AppState) {
    let selected = state.project().clash_tests.first().map(|t| t.id);
    let edits = Edits::begin(state);
    state.dialogs.clash = Some(ClashDialog {
        tab: Tab::Tests,
        selected,
        name: None,
        notes: BTreeMap::new(),
        closed: false,
        topics: Vec::new(),
        show: None,
        edits,
    });
}

/// The name of a status, translated.
pub fn status_label(s: ClashStatus) -> String {
    match s {
        ClashStatus::New => t!("clash-status-new"),
        ClashStatus::Active => t!("clash-status-active"),
        ClashStatus::Reviewed => t!("clash-status-reviewed"),
        ClashStatus::Approved => t!("clash-status-approved"),
        ClashStatus::Resolved => t!("clash-status-resolved"),
    }
}

fn status_color(s: ClashStatus) -> egui::Color32 {
    match s {
        ClashStatus::New => PALETTE.danger,
        ClashStatus::Active => PALETTE.warning,
        ClashStatus::Reviewed => PALETTE.accent,
        ClashStatus::Approved | ClashStatus::Resolved => PALETTE.text_faint,
    }
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.clash.take() else { return };
    d.selected = d
        .selected
        .filter(|id| state.project().clash_test(*id).is_some())
        .or_else(|| state.project().clash_tests.first().map(|t| t.id));
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("clash-detection", t!("dlg-clash")).width(1060.0).show(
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
        None if d.show.is_some() => Some(true),
        None => None,
    };
    match close {
        Some(keep) => {
            let show = d.show.take();
            d.edits.finish(state, keep);
            if let Some(show) = show {
                look(state, show);
            }
        }
        None => state.dialogs.clash = Some(d),
    }
}

/// Select the elements and turn a 3D view to them.
fn look(state: &mut AppState, show: Show) {
    if state.tool != crate::tools::Tool::Select {
        state.set_tool(crate::tools::Tool::Select);
    }
    state.selection = show.elements.into_iter().filter(|e| state.project().element(*e).is_some()).collect();
    if let Some(view) = crate::view3d::model_view(state) {
        crate::view3d::look_at(state, view, show.target, show.distance, show.direction);
    }
}

fn body(ui: &mut Ui, state: &mut AppState, d: &mut ClashDialog) {
    settings::tabs(ui, &mut d.tab, &[(Tab::Tests, t!("clash-tab-tests")), (Tab::Bcf, t!("clash-tab-bcf"))]);
    match d.tab {
        Tab::Tests => tests(ui, state, d),
        Tab::Bcf => bcf(ui, state, d),
    }
}

/// A name no test has yet.
fn new_name(state: &AppState) -> String {
    let names: Vec<String> = state.project().clash_tests.iter().map(|t| t.name.to_lowercase()).collect();
    (1..10_000)
        .map(|n| t!("clash-default-name", "n" => n))
        .find(|n| !names.contains(&n.to_lowercase()))
        .unwrap_or_default()
}

/// The categories a set can take, by translated name.
fn categories() -> Vec<(String, Category)> {
    let skipped = [Category::Room, Category::Area, Category::Mass, Category::Topography];
    let mut out: Vec<(String, Category)> =
        Category::ALL.into_iter().filter(|c| c.is_model() && !skipped.contains(c)).map(|c| (tr(c.key()), c)).collect();
    out.sort();
    out
}

fn tests(ui: &mut Ui, state: &mut AppState, d: &mut ClashDialog) {
    ui.label(RichText::new(t!("clash-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(10.0);
    let list = state.project().clash_tests.clone();
    let (list_w, gap) = (250.0, 18.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(list_w);
            settings::list_title(ui, &t!("clash-tests"), Some(list.len()), |ui| {
                if settings::button(ui, true, &t!("clash-test-add")).clicked() {
                    let command = cmd::ClashTestCreate { name: new_name(state), ..Default::default() };
                    if let Some(out) = crate::actions::run_command(state, command) {
                        d.selected = out["id"].as_u64().map(ClashTestId);
                    }
                }
            });
            if list.is_empty() {
                settings::empty_state(ui, Icon::ClashDetection, &t!("clash-empty"));
                return;
            }
            egui::ScrollArea::vertical().id_salt("clash-tests").max_height(470.0).show(ui, |ui| {
                settings::card(ui, |ui| {
                    let count = list.len();
                    for (i, t) in list.iter().enumerate() {
                        let on = d.selected == Some(t.id);
                        let open = t.clashes.iter().filter(|c| c.status.is_open()).count();
                        let (_, line) = settings::card_row(ui, t.id.0, 40.0, on, i + 1 == count, |ui| {
                            settings::cell(ui, list_w - 80.0, |ui| {
                                ui.add(egui::Label::new(&t.name).truncate());
                            });
                            let color = if open > 0 { PALETTE.danger } else { PALETTE.text_faint };
                            settings::badge(ui, &open.to_string(), color).on_hover_text(t!("clash-open-tip"));
                        });
                        if line.clicked() {
                            d.selected = Some(t.id);
                        }
                    }
                });
            });
        });
        ui.add_space(gap);
        ui.vertical(|ui| {
            let Some(t) = d.selected.and_then(|id| list.iter().find(|t| t.id == id)) else { return };
            test_pane(ui, state, d, t);
        });
    });
}

fn test_pane(ui: &mut Ui, state: &mut AppState, d: &mut ClashDialog, t: &ClashTest) {
    let set = || cmd::ClashTestSet { test: Ref::Id(t.id.0), ..Default::default() };
    ui.horizontal(|ui| {
        settings::field(ui, &t!("prop-name"), None, |ui| {
            let mut text =
                d.name.as_ref().filter(|(id, _)| *id == t.id).map_or_else(|| t.name.clone(), |n| n.1.clone());
            settings::framed(ui);
            let edit = ui.add(settings::text_edit(&mut text, 240.0));
            if edit.changed() {
                d.name = Some((t.id, text.clone()));
            }
            if edit.lost_focus()
                && let Some((_, name)) = d.name.take().filter(|(_, n)| n.trim() != t.name.trim())
            {
                run(state, None, cmd::ClashTestSet { name: Some(name), ..set() });
            }
        });
        ui.add_space(12.0);
        settings::field(ui, &t!("clash-tolerance"), None, |ui| {
            let mut mm = t.tolerance * 1000.0;
            let drag = egui::DragValue::new(&mut mm).range(0.0..=1000.0).speed(0.5).suffix(" mm");
            if settings::drag(ui, drag).on_hover_text(t!("clash-tolerance-tip")).changed() {
                let key = crate::graphics_dialog::key(("clash-tolerance", t.id.0));
                run(state, Some(key), cmd::ClashTestSet { tolerance: Some(mm / 1000.0), ..set() });
            }
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                if crate::dialog::styled_button(ui, &t!("clash-run"), crate::dialog::Style::Primary).clicked() {
                    run_test(state, t.id);
                }
                let when = if t.last_run.is_empty() {
                    t!("clash-never-run")
                } else {
                    t!("clash-last-run", "date" => t.last_run.clone())
                };
                ui.label(RichText::new(when).size(12.0).color(PALETTE.text_muted));
            });
        });
    });
    ui.add_space(8.0);
    let all = categories();
    settings::columns(ui, 14.0, |ui, column| {
        let (title, current) = if column == 0 { (t!("clash-set-a"), &t.a) } else { (t!("clash-set-b"), &t.b) };
        let summary = if current.categories.is_empty() {
            t!("clash-all-categories")
        } else {
            current.categories.len().to_string()
        };
        ui.label(RichText::new(format!("{title} · {summary}")).strong());
        let mut chosen = current.categories.clone();
        settings::card(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("clash-set", column)).max_height(120.0).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    settings::columns_n(ui, 2, 6.0, |ui, half| {
                        let per = all.len().div_ceil(2);
                        for (label, c) in all.iter().skip(half * per).take(per) {
                            let mut on = chosen.contains(c);
                            if ui.checkbox(&mut on, label.as_str()).changed() {
                                if on {
                                    chosen.push(*c);
                                } else {
                                    chosen.retain(|x| x != c);
                                }
                            }
                        }
                    });
                });
            });
        });
        if chosen != current.categories {
            let names: Vec<String> = chosen.into_iter().map(cc_engine::category_name).collect();
            let command = if column == 0 {
                cmd::ClashTestSet { a: Some(names), ..set() }
            } else {
                cmd::ClashTestSet { b: Some(names), ..set() }
            };
            run(state, None, command);
        }
    });
    ui.add_space(10.0);
    let counts = t.counts();
    settings::list_title(ui, &t!("clash-clashes"), Some(t.clashes.len()), |ui| {
        settings::switch(ui, &mut d.closed, &t!("clash-show-closed"));
    });
    ui.horizontal(|ui| {
        for (s, n) in ClashStatus::ALL.into_iter().zip(counts) {
            settings::badge(ui, &format!("{} {n}", status_label(s)), status_color(s));
        }
    });
    ui.add_space(6.0);
    clash_rows(ui, state, d, t);
}

fn run_test(state: &mut AppState, id: ClashTestId) {
    if let Some(out) = crate::actions::run_command(state, cmd::ClashTestRun { test: Ref::Id(id.0) }) {
        let found = out["found"].as_u64().unwrap_or(0);
        let new = out["new"].as_u64().unwrap_or(0);
        state.message = if out["cut_short"].as_bool() == Some(true) {
            t!("msg-clash-cut-short", "found" => found)
        } else {
            t!("msg-clash-run", "found" => found, "new" => new)
        };
    }
}

/// An element as a clash row names it: category, type and id.
fn element_text(state: &AppState, id: ElementId) -> String {
    let p = state.project();
    match p.element(id) {
        Some(e) => format!("{} · {} [{}]", tr(e.category().key()), p.type_name(e.type_id), e.id.0),
        None => t!("clash-deleted", "id" => id.0),
    }
}

fn clash_rows(ui: &mut Ui, state: &mut AppState, d: &mut ClashDialog, t: &ClashTest) {
    let shown: Vec<(usize, &cc_core::clash::Clash)> =
        t.clashes.iter().enumerate().filter(|(_, c)| d.closed || c.status.is_open()).collect();
    if shown.is_empty() {
        let text = if t.last_run.is_empty() { t!("clash-run-first") } else { t!("clash-none") };
        settings::empty_state(ui, Icon::ClashDetection, &text);
        return;
    }
    egui::ScrollArea::vertical().id_salt("clash-rows").max_height(250.0).auto_shrink([false, true]).show(ui, |ui| {
        settings::card(ui, |ui| {
            let fixed = [34.0, 0.0, 0.0, 72.0, 118.0, 150.0];
            let flexible = ((ui.available_width()
                - 2.0 * settings::ROW_PAD_X
                - fixed.iter().sum::<f32>()
                - 32.0
                - 7.0 * settings::CELL_GAP)
                / 2.0)
                .max(110.0);
            let widths = [fixed[0], flexible, flexible, fixed[3], fixed[4], fixed[5]];
            let names = [
                "#".to_string(),
                t!("clash-element-a"),
                t!("clash-element-b"),
                t!("clash-depth"),
                t!("clash-status"),
                t!("clash-note"),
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
            let count = shown.len();
            for (row, (i, c)) in shown.iter().enumerate() {
                let number = i + 1;
                settings::card_row(ui, (t.id.0, number), 40.0, false, row + 1 == count, |ui| {
                    settings::cell(ui, widths[0], |ui| {
                        ui.label(RichText::new(number.to_string()).color(PALETTE.text_muted));
                    });
                    for (w, e) in [(widths[1], c.a), (widths[2], c.b)] {
                        let text = element_text(state, e);
                        settings::cell(ui, w, |ui| {
                            ui.add(egui::Label::new(text).truncate());
                        });
                    }
                    settings::cell(ui, widths[3], |ui| {
                        ui.label(format::length(c.depth))
                            .on_hover_text(t!("clash-volume", "volume" => format::volume(c.volume)));
                    });
                    settings::cell(ui, widths[4], |ui| {
                        let mut status = c.status;
                        let changed = settings::combo(
                            ui,
                            ("clash-status", t.id.0, number),
                            104.0,
                            &mut status,
                            ClashStatus::ALL,
                            status_label,
                        );
                        if changed {
                            let command = cmd::ClashUpdate {
                                test: Ref::Id(t.id.0),
                                clashes: vec![number],
                                status: Some(status.code().to_string()),
                                note: None,
                            };
                            run(state, None, command);
                        }
                    });
                    settings::cell(ui, widths[5], |ui| {
                        let slot = (t.id, number);
                        let mut text = d.notes.get(&slot).cloned().unwrap_or_else(|| c.note.clone());
                        settings::framed(ui);
                        let edit = ui.add(settings::text_edit(&mut text, widths[5]).hint_text(t!("clash-note-hint")));
                        if edit.changed() {
                            d.notes.insert(slot, text);
                        }
                        if edit.lost_focus()
                            && let Some(text) = d.notes.remove(&slot).filter(|n| n.trim() != c.note.trim())
                        {
                            let command = cmd::ClashUpdate {
                                test: Ref::Id(t.id.0),
                                clashes: vec![number],
                                status: None,
                                note: Some(text),
                            };
                            run(state, None, command);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if settings::icon_button(ui, Icon::View3D, &t!("clash-show"), true, false).clicked() {
                            d.show = Some(Show {
                                elements: vec![c.a, c.b],
                                target: c.point,
                                distance: (c.depth * 10.0).clamp(3.0, 30.0),
                                direction: None,
                            });
                        }
                    });
                });
            }
        });
    });
}

fn vec3(v: &Value) -> Option<DVec3> {
    let a = v.as_array()?;
    Some(DVec3::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?))
}

/// The middle of the elements' bodies.
fn middle(state: &mut AppState, elements: &[ElementId]) -> Option<DVec3> {
    let g = state.session.geometry();
    let mut bounds: Option<(DVec3, DVec3)> = None;
    for e in elements {
        for s in g.solids_of(*e) {
            if let Some((lo, hi)) = s.bounds() {
                bounds = Some(bounds.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
            }
        }
    }
    bounds.map(|(lo, hi)| (lo + hi) / 2.0)
}

fn bcf(ui: &mut Ui, state: &mut AppState, d: &mut ClashDialog) {
    ui.label(RichText::new(t!("bcf-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(10.0);
    let open: usize =
        state.project().clash_tests.iter().map(|t| t.clashes.iter().filter(|c| c.status.is_open()).count()).sum();
    ui.horizontal(|ui| {
        let label = t!("bcf-export", "count" => open);
        if settings::button(ui, open > 0, &label).clicked() {
            export(state);
        }
        if settings::button(ui, true, &t!("bcf-open")).clicked()
            && let Some(path) = rfd::FileDialog::new().add_filter(t!("file-filter-bcf"), &["bcf", "bcfzip"]).pick_file()
        {
            match state.session.run(cmd::BcfRead { path }) {
                Ok(out) => d.topics = out["topics"].as_array().cloned().unwrap_or_default(),
                Err(e) => state.dialogs.error = Some(t!("msg-bcf-read-failed", "error" => e.message)),
            }
        }
    });
    ui.add_space(10.0);
    settings::list_title(ui, &t!("bcf-topics"), Some(d.topics.len()), |_| {});
    if d.topics.is_empty() {
        settings::empty_state(ui, Icon::ClashDetection, &t!("bcf-empty"));
        return;
    }
    let topics = d.topics.clone();
    egui::ScrollArea::vertical().id_salt("bcf-topics").max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
        settings::card(ui, |ui| {
            let fixed = [110.0, 90.0, 110.0];
            let flexible = (ui.available_width()
                - 2.0 * settings::ROW_PAD_X
                - fixed.iter().sum::<f32>()
                - 32.0
                - 5.0 * settings::CELL_GAP)
                .max(160.0);
            let widths = [flexible, fixed[0], fixed[1], fixed[2]];
            let names = [t!("bcf-title"), t!("clash-status"), t!("bcf-type"), t!("bcf-elements")];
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
            let count = topics.len();
            for (i, topic) in topics.iter().enumerate() {
                let elements: Vec<ElementId> = topic["elements"]
                    .as_array()
                    .map(|a| a.iter().filter_map(Value::as_u64).map(ElementId).collect())
                    .unwrap_or_default();
                let missing = topic["missing"].as_u64().unwrap_or(0);
                settings::card_row(ui, ("bcf", i), 40.0, false, i + 1 == count, |ui| {
                    settings::cell(ui, widths[0], |ui| {
                        let title = topic["title"].as_str().unwrap_or_default();
                        let r = ui.add(egui::Label::new(title).truncate());
                        if let Some(text) = topic["description"].as_str().filter(|s| !s.is_empty()) {
                            r.on_hover_text(text);
                        }
                    });
                    settings::cell(ui, widths[1], |ui| {
                        ui.label(topic["status"].as_str().unwrap_or_default());
                    });
                    settings::cell(ui, widths[2], |ui| {
                        ui.label(topic["type"].as_str().unwrap_or_default());
                    });
                    settings::cell(ui, widths[3], |ui| {
                        let color = if elements.is_empty() { PALETTE.text_faint } else { PALETTE.accent };
                        let r = settings::badge(ui, &elements.len().to_string(), color);
                        if missing > 0 {
                            r.on_hover_text(t!("bcf-missing", "count" => missing));
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let camera = &topic["camera"];
                        let can = camera.is_object() || !elements.is_empty();
                        if settings::icon_button(ui, Icon::View3D, &t!("clash-show"), can, false).clicked() {
                            d.show = topic_show(state, camera, elements.clone());
                        }
                    });
                });
            }
        });
    });
}

/// Where a topic is: its camera, or the middle of its elements.
fn topic_show(state: &mut AppState, camera: &Value, elements: Vec<ElementId>) -> Option<Show> {
    let distance = 10.0;
    if let (Some(position), Some(direction)) = (vec3(&camera["position"]), vec3(&camera["direction"]))
        && let Some(dir) = direction.try_normalize()
    {
        return Some(Show { elements, target: position + dir * distance, distance, direction: Some(dir) });
    }
    let target = middle(state, &elements)?;
    Some(Show { elements, target, distance, direction: None })
}

/// Write the open clashes of every test to a BCF file.
fn export(state: &mut AppState) {
    let name = format!("{}.bcf", state.project().info.name.trim()).replace(['/', '\\'], "-");
    let dialog = rfd::FileDialog::new().add_filter(t!("file-filter-bcf"), &["bcf"]).set_file_name(name);
    let Some(mut path) = dialog.save_file() else { return };
    if path.extension().is_none() {
        path.set_extension("bcf");
    }
    let command = cmd::BcfExport { path: path.clone(), tests: Vec::new(), include_closed: false };
    match state.session.run(command) {
        Ok(_) => state.message = t!("msg-exported", "path" => path.display()),
        Err(e) => state.dialogs.error = Some(t!("msg-export-failed", "error" => e.message)),
    }
}
