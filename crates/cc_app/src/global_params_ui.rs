//! The Global Parameters dialog (*Manage → Project → Global Parameters*):
//! the project's named values, their formulas, and what each drives (a
//! numeric field of the selected elements, a level's elevation, the value
//! of selected dimensions). Every change runs a `global_param_*` command
//! inside one undoable dialog session: OK keeps them, Cancel undoes them.

use crate::dialog::{Dialog, session};
use crate::graphics_dialog::key;
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::global_param::{Binding, GlobalKind};
use cc_core::{ElementKind, GlobalParamId, LevelId};
use cc_engine::Ref;
use cc_engine::commands::global_params as cmd;
use egui::{Context, RichText, Ui};
use std::collections::{BTreeSet, HashMap};

/// Width of the dialog body.
const WIDTH: f32 = 880.0;
/// Height of the list.
const LIST_HEIGHT: f32 = 260.0;
/// Where the columns of the list start.
const COLUMNS: [f32; 6] = [0.0, 170.0, 290.0, 420.0, 610.0, 730.0];

/// What a text cell edits.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Text {
    Name,
    Formula,
    Group,
}

/// The open Global Parameters dialog.
#[derive(Default)]
pub struct GlobalParamsDialog {
    /// The parameter whose bindings are shown.
    selected: Option<GlobalParamId>,
    /// Texts being typed, kept until the field loses focus.
    drafts: HashMap<(GlobalParamId, Text), String>,
    /// The field of the selected elements to drive (`""`: dimensions' values).
    field: String,
    /// The level to drive.
    level: Option<LevelId>,
    error: Option<String>,
}

/// Open the Global Parameters dialog (as a new, undoable dialog session).
pub fn open(state: &mut AppState) {
    if state.dialogs.global_params.is_none() {
        let selected = state.project().global_params.first().map(|g| g.id);
        state.dialogs.global_params = Some(GlobalParamsDialog { selected, ..Default::default() });
    }
}

/// Show the Global Parameters dialog if it is open.
pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.global_params.take() else { return };
    session::begin(state);
    let mut ok = 0;
    let response = Dialog::new("global-params", t!("cmd-global-params")).width(WIDTH).show(
        ctx,
        |ui| body(ui, state, &mut d),
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if crate::dialogs::ok_cancel(state, &response, ok) {
        state.dialogs.global_params = None;
    } else {
        state.dialogs.global_params = Some(d);
    }
}

/// Run a command, its error shown in the dialog.
fn run<C: cc_engine::Command + serde::Serialize>(
    state: &mut AppState,
    d: &mut GlobalParamsDialog,
    merge: Option<u64>,
    command: C,
) -> bool {
    let result = match merge {
        Some(k) => state.session.run_merged(k, command),
        None => state.session.run(command),
    };
    match result {
        Ok(_) => {
            d.error = None;
            true
        }
        Err(e) => {
            d.error = Some(e.message);
            false
        }
    }
}

fn set(param: GlobalParamId) -> cmd::GlobalParamSet {
    cmd::GlobalParamSet {
        param: Ref::Id(param.0),
        name: None,
        kind: None,
        value: None,
        formula: None,
        group: None,
        description: None,
    }
}

/// A name no parameter has: `param_1`, `param_2`…
fn free_name(state: &AppState) -> String {
    let p = state.project();
    (1..).map(|n| format!("param_{n}")).find(|n| p.global_param_named(n).is_none()).unwrap_or_default()
}

fn body(ui: &mut Ui, state: &mut AppState, d: &mut GlobalParamsDialog) {
    ui.label(RichText::new(t!("gp-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if settings::button(ui, true, &t!("gp-new")).clicked() {
            let create = cmd::GlobalParamCreate {
                name: free_name(state),
                kind: None,
                value: Some(0.0),
                formula: None,
                group: None,
                description: None,
            };
            let before: BTreeSet<GlobalParamId> = state.project().global_params.iter().map(|g| g.id).collect();
            if run(state, d, None, create) {
                d.selected = state.project().global_params.iter().map(|g| g.id).find(|id| !before.contains(id));
            }
        }
        if let Some(message) = &d.error {
            ui.label(RichText::new(message).size(12.0).color(PALETTE.danger));
        }
    });
    ui.add_space(6.0);
    list(ui, state, d);
    ui.add_space(10.0);
    drives(ui, state, d);
}

fn list(ui: &mut Ui, state: &mut AppState, d: &mut GlobalParamsDialog) {
    let params = state.project().global_params.clone();
    let values = state.project().global_values().unwrap_or_default();
    settings::card(ui, |ui| {
        let names = [
            t!("gp-col-name"),
            t!("gp-col-kind"),
            t!("gp-col-value"),
            t!("gp-col-formula"),
            t!("gp-col-group"),
            t!("gp-col-drives"),
        ];
        let header: Vec<(f32, String)> = COLUMNS.iter().copied().zip(names).collect();
        settings::card_header(ui, &header);
        if params.is_empty() {
            settings::empty_state(ui, Icon::GlobalParams, &t!("gp-empty"));
            return;
        }
        egui::ScrollArea::vertical().max_height(LIST_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
            let count = params.len();
            for (i, g) in params.iter().enumerate() {
                let selected = d.selected == Some(g.id);
                let value = values.get(&g.id).copied().unwrap_or(g.value);
                let (_, row) = settings::card_row(ui, ("gp-row", g.id.0), 40.0, selected, i + 1 == count, |ui| {
                    settings::cell(ui, COLUMNS[1] - COLUMNS[0] - settings::CELL_GAP, |ui| {
                        text_cell(ui, state, d, g.id, Text::Name, &g.name, 150.0);
                    });
                    settings::cell(ui, COLUMNS[2] - COLUMNS[1] - settings::CELL_GAP, |ui| {
                        let mut kind = g.kind;
                        let label = |k: GlobalKind| crate::i18n::tr(k.key());
                        if settings::combo(ui, ("gp-kind", g.id.0), 100.0, &mut kind, GlobalKind::ALL, label) {
                            run(state, d, None, cmd::GlobalParamSet { kind: Some(kind.code().into()), ..set(g.id) });
                        }
                    });
                    settings::cell(ui, COLUMNS[3] - COLUMNS[2] - settings::CELL_GAP, |ui| {
                        value_cell(ui, state, d, g.id, g.kind, value, !g.formula.trim().is_empty());
                    });
                    settings::cell(ui, COLUMNS[4] - COLUMNS[3] - settings::CELL_GAP, |ui| {
                        text_cell(ui, state, d, g.id, Text::Formula, &g.formula, 180.0)
                            .on_hover_text(t!("gp-formula-tip"));
                    });
                    settings::cell(ui, COLUMNS[5] - COLUMNS[4] - settings::CELL_GAP, |ui| {
                        text_cell(ui, state, d, g.id, Text::Group, &g.group, 110.0);
                    });
                    settings::cell(ui, 70.0, |ui| {
                        ui.label(RichText::new(g.bindings.len().to_string()).size(12.5));
                    });
                    let in_use = !state.project().global_users(g.id).is_empty();
                    let tip = if in_use { t!("gp-delete-in-use") } else { t!("gp-delete") };
                    if settings::icon_button(ui, Icon::Delete, &tip, !in_use, true).clicked()
                        && run(state, d, None, cmd::GlobalParamDelete { param: Ref::Id(g.id.0) })
                        && d.selected == Some(g.id)
                    {
                        d.selected = None;
                    }
                });
                if row.clicked() {
                    d.selected = Some(g.id);
                }
            }
        });
    });
}

/// A text of a parameter, set when the field loses focus.
fn text_cell(
    ui: &mut Ui,
    state: &mut AppState,
    d: &mut GlobalParamsDialog,
    id: GlobalParamId,
    what: Text,
    current: &str,
    width: f32,
) -> egui::Response {
    let k = (id, what);
    let mut text = d.drafts.get(&k).cloned().unwrap_or_else(|| current.to_string());
    let r = ui.scope(|ui| {
        settings::framed(ui);
        ui.add(settings::text_edit(&mut text, width))
    });
    let r = r.inner;
    if r.changed() {
        d.drafts.insert(k, text);
    }
    if r.lost_focus()
        && let Some(text) = d.drafts.remove(&k)
        && text != current
    {
        let command = match what {
            Text::Name => cmd::GlobalParamSet { name: Some(text), ..set(id) },
            Text::Formula => cmd::GlobalParamSet { formula: Some(text), ..set(id) },
            Text::Group => cmd::GlobalParamSet { group: Some(text), ..set(id) },
        };
        run(state, d, None, command);
    }
    r
}

/// A parameter's value: a field in its kind's unit, or the formula's result.
fn value_cell(
    ui: &mut Ui,
    state: &mut AppState,
    d: &mut GlobalParamsDialog,
    id: GlobalParamId,
    kind: GlobalKind,
    value: f64,
    formula: bool,
) {
    let (units, comma) = cc_views::format::current();
    if formula {
        let shown = match kind {
            GlobalKind::Length => cc_views::format::length_with(&units, comma, value),
            GlobalKind::Area => cc_views::format::area_with(&units, comma, value),
            GlobalKind::Volume => cc_views::format::volume_with(&units, comma, value),
            GlobalKind::Angle => cc_views::format::angle_with(&units, comma, value),
            GlobalKind::YesNo if value != 0.0 => t!("gp-yes"),
            GlobalKind::YesNo => t!("gp-no"),
            GlobalKind::Number | GlobalKind::Integer => format!("{value}"),
        };
        ui.label(RichText::new(shown).size(12.5).color(PALETTE.text_muted)).on_hover_text(t!("gp-value-formula"));
        return;
    }
    let mut v = value;
    let changed = if kind == GlobalKind::YesNo {
        let mut on = v != 0.0;
        let r = ui.checkbox(&mut on, "");
        v = if on { 1.0 } else { 0.0 };
        r.changed()
    } else {
        let drag = match kind {
            GlobalKind::Length => crate::properties::length_drag(&mut v).speed(0.01),
            GlobalKind::Area => crate::properties::number_drag(&mut v).speed(0.1).suffix(" m²"),
            GlobalKind::Volume => crate::properties::number_drag(&mut v).speed(0.1).suffix(" m³"),
            GlobalKind::Angle => crate::properties::number_drag(&mut v).speed(1.0).suffix("°"),
            GlobalKind::Integer => crate::properties::number_drag(&mut v).speed(1.0).max_decimals(0),
            _ => crate::properties::number_drag(&mut v).speed(0.1),
        };
        let r = settings::drag(ui, drag);
        if r.drag_stopped() || r.lost_focus() {
            state.session.doc.break_merge();
        }
        r.changed()
    };
    if changed {
        run(state, d, Some(key(("global-param", id.0))), cmd::GlobalParamSet { value: Some(v), ..set(id) });
    }
}

/// The numeric fields every selected element has (as `element_set` names them).
fn common_fields(state: &AppState) -> Vec<String> {
    let p = state.project();
    let mut common: Option<BTreeSet<String>> = None;
    for id in &state.selection {
        let Some(e) = p.element(*id) else { continue };
        let fields: BTreeSet<String> = match serde_json::to_value(&e.kind) {
            Ok(serde_json::Value::Object(o)) => o
                .into_iter()
                .next()
                .and_then(|(_, inner)| inner.as_object().cloned())
                .map(|f| {
                    f.into_iter().filter(|(_, v)| v.is_f64() || v.is_i64() || v.is_u64()).map(|(k, _)| k).collect()
                })
                .unwrap_or_default(),
            _ => BTreeSet::new(),
        };
        common = Some(match common {
            Some(c) => c.intersection(&fields).cloned().collect(),
            None => fields,
        });
    }
    common.unwrap_or_default().into_iter().collect()
}

/// What `b` drives, as the list shows it.
fn binding_text(state: &AppState, b: &Binding) -> String {
    let p = state.project();
    match b {
        Binding::Field { element, field } => {
            let category = p.element(*element).map(|e| crate::actions::t_category(e.category())).unwrap_or_default();
            t!("gp-binding-field", "category" => category, "id" => element.0, "field" => field.clone())
        }
        Binding::Level { level } => {
            let name = p.level(*level).map(|l| l.name.clone()).unwrap_or_default();
            t!("gp-binding-level", "name" => name)
        }
        Binding::Dimension { element } => t!("gp-binding-dimension", "id" => element.0),
    }
}

/// What the selected parameter drives, and the buttons that bind it.
fn drives(ui: &mut Ui, state: &mut AppState, d: &mut GlobalParamsDialog) {
    let Some(g) = d.selected.and_then(|id| state.project().global_param(id)).cloned() else { return };
    settings::group(ui, &t!("gp-drives", "name" => g.name.clone()));
    if g.bindings.is_empty() {
        ui.label(RichText::new(t!("gp-drives-nothing")).size(12.0).color(PALETTE.text_muted));
    }
    egui::ScrollArea::vertical().id_salt("gp-bindings").max_height(110.0).auto_shrink([false, true]).show(ui, |ui| {
        for b in &g.bindings {
            ui.horizontal(|ui| {
                if settings::icon_button(ui, Icon::Close, &t!("gp-unbind"), true, true).clicked() {
                    let mut unbind =
                        cmd::GlobalParamUnbind { ids: vec![], field: None, levels: vec![], dimensions: vec![] };
                    match b {
                        Binding::Field { element, field } => {
                            unbind.ids = vec![element.0];
                            unbind.field = Some(field.clone());
                        }
                        Binding::Level { level } => unbind.levels = vec![Ref::Id(level.0)],
                        Binding::Dimension { element } => unbind.dimensions = vec![element.0],
                    }
                    run(state, d, None, unbind);
                }
                ui.label(RichText::new(binding_text(state, b)).size(12.5));
            });
        }
    });
    ui.add_space(6.0);
    // The selection: a numeric field of its elements, or dimensions' values.
    let dims = !state.selection.is_empty()
        && state
            .selection
            .iter()
            .all(|id| state.project().element(*id).is_some_and(|e| matches!(e.kind, ElementKind::Dimension(_))));
    let fields = if dims { vec![String::new()] } else { common_fields(state) };
    if !fields.contains(&d.field) {
        d.field = fields.iter().find(|f| *f == "height").or(fields.first()).cloned().unwrap_or_default();
    }
    settings::setting(ui, &t!("gp-bind-selection"), Some(&t!("gp-bind-selection-desc")), |ui| {
        let usable = !state.selection.is_empty() && !fields.is_empty();
        if usable {
            let options: Vec<usize> = (0..fields.len()).collect();
            let mut at = fields.iter().position(|f| *f == d.field).unwrap_or(0);
            let label = |i: usize| match fields.get(i).map(String::as_str) {
                Some("") => t!("gp-dimension-value"),
                Some(f) => f.to_string(),
                None => String::new(),
            };
            if settings::combo(ui, "gp-field", 150.0, &mut at, options, label) {
                d.field = fields.get(at).cloned().unwrap_or_default();
            }
        }
        if settings::button(ui, usable, &t!("gp-bind")).clicked() {
            let ids: Vec<u64> = state.selection.iter().map(|e| e.0).collect();
            let bind = if dims {
                cmd::GlobalParamBind {
                    param: Ref::Id(g.id.0),
                    ids: vec![],
                    field: None,
                    levels: vec![],
                    dimensions: ids,
                }
            } else {
                let field = Some(d.field.clone());
                cmd::GlobalParamBind { param: Ref::Id(g.id.0), ids, field, levels: vec![], dimensions: vec![] }
            };
            run(state, d, None, bind);
        }
    });
    settings::setting(ui, &t!("gp-bind-level"), Some(&t!("gp-bind-level-desc")), |ui| {
        let levels: Vec<(Option<LevelId>, String)> =
            state.project().levels.iter().map(|l| (Some(l.id), l.name.clone())).collect();
        if d.level.is_none_or(|l| !levels.iter().any(|(x, _)| *x == Some(l))) {
            d.level = levels.first().and_then(|(l, _)| *l);
        }
        let length = g.kind == GlobalKind::Length;
        settings::combo_items(ui, "gp-level", 150.0, &mut d.level, &levels);
        if settings::button(ui, length && d.level.is_some(), &t!("gp-bind")).clicked()
            && let Some(level) = d.level
        {
            let levels = vec![Ref::Id(level.0)];
            run(
                state,
                d,
                None,
                cmd::GlobalParamBind { param: Ref::Id(g.id.0), ids: vec![], field: None, levels, dimensions: vec![] },
            );
        }
    });
}
