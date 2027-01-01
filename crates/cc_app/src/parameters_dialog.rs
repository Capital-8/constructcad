//! The Project Parameters dialog: the fields the project adds to the
//! elements of some categories (or to their types), shared with other
//! projects through a file. Every change goes through the engine's
//! commands; OK keeps the dialog's changes, Cancel undoes them. Values are
//! edited in the properties (see [`crate::properties`]).

use crate::graphics_dialog::{Edits, run};
use crate::i18n::tr;
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::parameter::{ParamType, ProjectParameter};
use cc_core::{Category, ParameterId};
use cc_engine::Ref;
use cc_engine::commands::parameters as cmd;
use egui::{Context, RichText, Ui};
use std::collections::BTreeMap;

/// A text being typed, sent when the field loses focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Draft {
    Name,
    Group,
    Pset,
    Description,
}

/// The open Project Parameters dialog.
pub struct ParametersDialog {
    selected: Option<ParameterId>,
    drafts: BTreeMap<(ParameterId, Draft), String>,
    /// The kind and whether a new parameter goes on types.
    new_kind: ParamType,
    new_by_type: bool,
    edits: Edits,
}

impl ParametersDialog {
    /// The kind a new parameter takes.
    #[cfg(test)]
    pub fn set_new_kind(&mut self, kind: ParamType) {
        self.new_kind = kind;
    }
}

pub fn open(state: &mut AppState) {
    let selected = state.project().parameters.first().map(|p| p.id);
    let edits = Edits::begin(state);
    state.dialogs.parameters = Some(ParametersDialog {
        selected,
        drafts: BTreeMap::new(),
        new_kind: ParamType::Text,
        new_by_type: false,
        edits,
    });
}

/// The name of a kind of value, translated.
pub fn kind_label(kind: ParamType) -> String {
    tr(kind.key())
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(d) = state.dialogs.parameters.as_mut() else { return };
    let mut selected = d.selected;
    let mut drafts = std::mem::take(&mut d.drafts);
    let (mut new_kind, mut new_by_type) = (d.new_kind, d.new_by_type);
    selected = selected
        .filter(|id| state.project().parameter(*id).is_some())
        .or_else(|| state.project().parameters.first().map(|p| p.id));
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("project-parameters", t!("dlg-parameters")).width(900.0).show(
        ctx,
        |ui| {
            ui.label(RichText::new(t!("pp-hint")).size(12.0).color(PALETTE.text_muted));
            ui.add_space(12.0);
            let (list_w, gap) = (330.0, 20.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(egui::vec2(list_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(list_w);
                    list(ui, state, &mut selected, &mut new_kind, &mut new_by_type);
                });
                let rest = ui.available_width();
                ui.allocate_ui_with_layout(egui::vec2(rest, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(rest);
                    let param = selected.and_then(|id| state.project().parameter(id).cloned());
                    match param {
                        Some(p) => details(ui, state, &p, &mut drafts, &mut selected),
                        None => settings::empty_state(ui, Icon::ProjectParameters, &t!("pp-none")),
                    }
                });
            });
        },
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if let Some(d) = state.dialogs.parameters.as_mut() {
        (d.selected, d.drafts, d.new_kind, d.new_by_type) = (selected, drafts, new_kind, new_by_type);
    }
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if let Some(keep) = close
        && let Some(d) = state.dialogs.parameters.take()
    {
        d.edits.finish(state, keep);
    }
}

/// The parameters, a new one's kind and the buttons that add, import and
/// export them.
fn list(
    ui: &mut Ui,
    state: &mut AppState,
    selected: &mut Option<ParameterId>,
    new_kind: &mut ParamType,
    new_by_type: &mut bool,
) {
    let params = state.project().parameters.clone();
    settings::list_title(ui, &t!("pp-list"), Some(params.len()), |ui| {
        if settings::button(ui, !params.is_empty(), &t!("pp-export")).on_hover_text(t!("pp-export-tip")).clicked() {
            export(state);
        }
        if settings::button(ui, true, &t!("pp-import")).on_hover_text(t!("pp-import-tip")).clicked() {
            import(state);
        }
    });
    settings::card(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("pp-list").max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
            if params.is_empty() {
                settings::empty_state(ui, Icon::ProjectParameters, &t!("pp-empty"));
                ui.add_space(12.0);
            }
            let count = params.len();
            for (i, p) in params.iter().enumerate() {
                let on = *selected == Some(p.id);
                let (_, row) = settings::card_row(ui, ("pp", p.id.0), 44.0, on, i + 1 == count, |ui| {
                    ui.vertical(|ui| {
                        ui.add_space(5.0);
                        ui.add(egui::Label::new(RichText::new(&p.name).size(13.0)).truncate().selectable(false));
                        let what = format!(
                            "{} · {}",
                            kind_label(p.kind),
                            if p.by_type { t!("pp-on-type") } else { t!("pp-on-instance") }
                        );
                        let muted = RichText::new(what).size(11.5).color(PALETTE.text_muted);
                        ui.add(egui::Label::new(muted).selectable(false));
                    });
                });
                if row.clicked() {
                    *selected = Some(p.id);
                }
            }
        });
    });
    ui.add_space(14.0);
    settings::group(ui, &t!("pp-new"));
    settings::field(ui, &t!("pp-kind"), None, |ui| {
        settings::combo(ui, "pp-new-kind", 200.0, new_kind, ParamType::ALL, kind_label);
    });
    let options = vec![
        settings::Segment { value: false, text: t!("pp-on-instance"), text_size: 12.5, name: t!("pp-on-instance") },
        settings::Segment { value: true, text: t!("pp-on-type"), text_size: 12.5, name: t!("pp-on-type") },
    ];
    settings::segmented(ui, new_by_type, options);
    ui.add_space(10.0);
    if settings::button(ui, true, &t!("pp-add")).on_hover_text(t!("pp-add-tip")).clicked() {
        let names: Vec<String> = params.iter().map(|p| p.name.to_lowercase()).collect();
        let name = (1..10_000)
            .map(|n| t!("pp-default-name", "n" => n))
            .find(|n| !names.contains(&n.to_lowercase()))
            .unwrap_or_default();
        let command = cmd::ParameterCreate {
            name,
            kind: Some(new_kind.name().to_string()),
            categories: start_categories(state).into_iter().map(cc_engine::category_name).collect(),
            by_type: *new_by_type,
            group: String::new(),
            pset: String::new(),
            description: String::new(),
        };
        if let Some(out) = crate::actions::run_command(state, command) {
            *selected = out["id"].as_u64().map(ParameterId);
        }
    }
}

/// The categories a new parameter starts with: those of the selection, or walls.
fn start_categories(state: &AppState) -> Vec<Category> {
    let p = state.project();
    let mut out: Vec<Category> =
        state.selection.iter().filter_map(|id| p.element(*id)).map(|e| e.category()).filter(|c| c.is_model()).collect();
    out.sort();
    out.dedup();
    if out.is_empty() { vec![Category::Wall] } else { out }
}

/// A text field holding a draft while focused; returns the text to commit
/// when it loses focus with a change.
fn draft_field(
    ui: &mut Ui,
    drafts: &mut BTreeMap<(ParameterId, Draft), String>,
    which: (ParameterId, Draft),
    current: &str,
) -> Option<String> {
    let mut text = drafts.get(&which).cloned().unwrap_or_else(|| current.to_string());
    let r = ui.add(settings::text_edit(&mut text, f32::INFINITY));
    if r.changed() {
        drafts.insert(which, text);
    }
    if r.lost_focus() {
        return drafts.remove(&which).filter(|t| t.trim() != current.trim());
    }
    None
}

/// The selected parameter: its name, where it shows and goes, the
/// categories that have it, and deleting it.
fn details(
    ui: &mut Ui,
    state: &mut AppState,
    p: &ProjectParameter,
    drafts: &mut BTreeMap<(ParameterId, Draft), String>,
    selected: &mut Option<ParameterId>,
) {
    let set = || cmd::ParameterSet {
        parameter: Ref::Id(p.id.0),
        name: None,
        categories: None,
        group: None,
        pset: None,
        description: None,
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(&p.name).family(crate::theme::semibold()).size(16.0));
        settings::badge(ui, &kind_label(p.kind), PALETTE.accent_text);
        let (text, color) =
            if p.by_type { (t!("pp-on-type"), PALETTE.warning) } else { (t!("pp-on-instance"), PALETTE.success) };
        settings::badge(ui, &text, color);
    });
    ui.add_space(10.0);
    settings::columns(ui, 16.0, |ui, i| {
        if i == 0 {
            let name =
                settings::field(ui, &t!("prop-name"), None, |ui| draft_field(ui, drafts, (p.id, Draft::Name), &p.name));
            if let Some(name) = name {
                run(state, None, cmd::ParameterSet { name: Some(name), ..set() });
            }
            let group = settings::field(ui, &t!("pp-group"), Some(&t!("pp-group-hint")), |ui| {
                draft_field(ui, drafts, (p.id, Draft::Group), &p.group)
            });
            if let Some(group) = group {
                run(state, None, cmd::ParameterSet { group: Some(group), ..set() });
            }
        } else {
            let pset = settings::field(ui, &t!("pp-pset"), Some(&t!("pp-pset-hint")), |ui| {
                draft_field(ui, drafts, (p.id, Draft::Pset), &p.pset)
            });
            if let Some(pset) = pset {
                run(state, None, cmd::ParameterSet { pset: Some(pset), ..set() });
            }
            let description = settings::field(ui, &t!("pp-description"), None, |ui| {
                draft_field(ui, drafts, (p.id, Draft::Description), &p.description)
            });
            if let Some(description) = description {
                run(state, None, cmd::ParameterSet { description: Some(description), ..set() });
            }
        }
    });
    settings::list_title(ui, &t!("pp-categories"), Some(p.categories.len()), |_| {});
    let mut categories = p.categories.clone();
    let mut model: Vec<(String, Category)> =
        Category::ALL.into_iter().filter(|c| c.is_model()).map(|c| (tr(c.key()), c)).collect();
    model.sort();
    settings::card(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("pp-categories").max_height(190.0).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                settings::columns_n(ui, 3, 8.0, |ui, column| {
                    let per = model.len().div_ceil(3);
                    for (label, c) in model.iter().skip(column * per).take(per) {
                        let mut on = categories.contains(c);
                        // A parameter keeps at least one category.
                        let last = on && categories.len() == 1;
                        let r = ui.add_enabled(!last, egui::Checkbox::new(&mut on, label.as_str()));
                        if r.changed() {
                            if on {
                                categories.insert(*c);
                            } else {
                                categories.remove(c);
                            }
                        }
                    }
                });
            });
        });
    });
    if categories != p.categories {
        let names = categories.iter().map(|c| cc_engine::category_name(*c)).collect();
        run(state, None, cmd::ParameterSet { categories: Some(names), ..set() });
    }
    ui.add_space(12.0);
    let (elements, types) = {
        let project = state.project();
        let elements = project.elements.values().filter(|e| e.params.contains_key(&p.id)).count();
        let types = project.types.values().filter(|t| t.info.params.contains_key(&p.id)).count();
        (elements, types)
    };
    egui::Frame::new()
        .fill(PALETTE.danger.gamma_multiply(0.06))
        .stroke(egui::Stroke::new(1.0, PALETTE.danger.gamma_multiply(0.25)))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let count = if p.by_type { types } else { elements };
                let text = t!("pp-in-use", "n" => count);
                ui.label(RichText::new(text).size(12.0).color(PALETTE.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = t!("pp-delete");
                    if crate::dialog::styled_button(ui, &label, crate::dialog::Style::Danger).clicked()
                        && run(state, None, cmd::ParameterDelete { parameter: Ref::Id(p.id.0) })
                    {
                        *selected = None;
                    }
                });
            });
        });
}

/// Write the project's parameters to a file another project can import.
fn export(state: &mut AppState) {
    let dialog =
        rfd::FileDialog::new().add_filter(t!("file-filter-parameters"), &["json"]).set_file_name("parameters.json");
    let Some(mut path) = dialog.save_file() else { return };
    if path.extension().is_none() {
        path.set_extension("json");
    }
    let command = cmd::ParametersExport { path: path.clone(), parameters: None };
    if crate::actions::run_command(state, command).is_some() {
        state.message = t!("msg-exported", "path" => path.display());
    }
}

/// Add the parameters of a file this project lacks.
fn import(state: &mut AppState) {
    let dialog = rfd::FileDialog::new().add_filter(t!("file-filter-parameters"), &["json"]);
    let Some(path) = dialog.pick_file() else { return };
    if let Some(out) = crate::actions::run_command(state, cmd::ParametersImport { path }) {
        let count = |key: &str| out[key].as_array().map_or(0, Vec::len);
        let (added, skipped) = (count("added"), count("skipped"));
        state.message = t!("pp-imported", "added" => added, "skipped" => skipped);
    }
}

/// Whose project parameter values a property grid edits.
#[derive(Debug, Clone, Copy)]
pub enum Owner {
    Element(cc_core::ElementId),
    Type(cc_core::ElementTypeId),
}

/// The project parameters of an element (or a type, see [`Owner`]) of
/// `category`, one section per group (those of no group under
/// *Parameters*), each value edited as its kind says. A value not set
/// shows the kind's default and is set when changed.
pub fn value_rows(ui: &mut Ui, state: &mut AppState, owner: Owner, category: Category) {
    use cc_core::parameter::ParamValue;
    let by_type = matches!(owner, Owner::Type(_));
    let p = state.project();
    let params: Vec<ProjectParameter> = p.parameters_for(category, by_type).cloned().collect();
    if params.is_empty() {
        return;
    }
    let values = match owner {
        Owner::Element(id) => p.element(id).map(|e| e.params.clone()),
        Owner::Type(id) => p.element_type(id).map(|t| t.info.params.clone()),
    }
    .unwrap_or_default();
    let mut groups: Vec<String> = params.iter().map(|x| x.group.trim().to_string()).collect();
    groups.sort();
    groups.dedup();
    for group in groups {
        let title = if group.is_empty() { t!("section-parameters") } else { group.clone() };
        let id = format!("project-params-{}-{group}", if by_type { "type" } else { "instance" });
        crate::table::section(ui, &id, title, |ui| {
            for x in params.iter().filter(|x| x.group.trim() == group) {
                let current = values.get(&x.id).cloned().unwrap_or_else(|| x.kind.default_value());
                let mut v = current.clone();
                let tip = (!x.description.is_empty()).then_some(x.description.as_str());
                let r = crate::table::row_tip(ui, &x.name, tip, |ui| match &mut v {
                    ParamValue::Text(t) => {
                        crate::table::live_text(ui, ("project-param", x.id.0), t, |ui, t| ui.text_edit_singleline(t))
                    }
                    ParamValue::Integer(i) => ui.add(egui::DragValue::new(i).speed(0.1)),
                    ParamValue::Bool(b) => {
                        let on = *b;
                        let r = crate::table::checkbox(ui, b);
                        let label = format!("{}: {}", x.name, if on { t!("value-yes") } else { t!("value-no") });
                        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, &label));
                        r
                    }
                    ParamValue::Number(n) => {
                        let drag = match x.kind {
                            ParamType::Length => crate::properties::length_drag(n),
                            ParamType::Area => crate::properties::area_drag(n),
                            ParamType::Volume => crate::properties::volume_drag(n),
                            ParamType::Angle => crate::properties::number_drag(n).suffix("°"),
                            _ => crate::properties::number_drag(n),
                        };
                        ui.add(drag.speed(0.01))
                    }
                });
                if r.changed() && v != current && v.fits(x.kind) {
                    let key = Some(crate::properties::key(("project-param", x.id.0, format!("{owner:?}"))));
                    match owner {
                        Owner::Element(id) => {
                            crate::engine_edit::element(state, id, key, |e| {
                                e.params.insert(x.id, v);
                            });
                        }
                        Owner::Type(id) => {
                            crate::engine_edit::element_type(state, id, key, |t| {
                                t.info.params.insert(x.id, v);
                            });
                        }
                    }
                }
                if r.drag_stopped() || r.lost_focus() {
                    state.session.doc.break_merge();
                }
            }
        });
    }
}
