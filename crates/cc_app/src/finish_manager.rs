//! The Finish Manager (*Manage → Project → Room Finishes*): the project's
//! finish definitions and schemes. Every change runs a `finish_*` engine
//! command inside one undoable dialog session; OK keeps the edits and Cancel
//! undoes them all; a number being dragged is one undo step. The measurement convention lives in the Measurements &
//! Quantities dialog, which the footer links to.

use crate::dialog::Dialog;
use crate::graphics_dialog::Edits;
use crate::i18n::tr;
use crate::icons::Icon;
use crate::properties;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::finish::{
    FinishAttribute, FinishBuildUp, FinishDef, FinishLayer, FinishLayerRole, FinishScheme, FinishUnit, FinishValue,
    MAX_LAYER_THICKNESS, SurfaceKind,
};
use cc_core::{BuildUpId, FinishId, FinishSchemeId, Uid};
use cc_engine::Ref;
use cc_engine::commands::finishes as cmd;
use egui::{Context, RichText, TextEdit, Ui};
use serde_json::json;
use std::collections::BTreeMap;

/// Width of the Finish Manager body.
const WIDTH: f32 = 920.0;
/// Fixed height of the list pane, so the dialog keeps its size with any number
/// of finishes or schemes.
const LIST_HEIGHT: f32 = 395.0;
/// Fixed height of the details pane, so switching tabs or a selected finish
/// does not resize the dialog.
const DETAILS_HEIGHT: f32 = 525.0;
/// Room between the two columns of fields.
const COLUMN_GAP: f32 = 16.0;
/// The thinnest layer a drag gives, in meters (the engine takes no zero).
const MIN_LAYER_THICKNESS: f64 = 0.0001;

/// What the editor's fields changed in a frame.
#[derive(Default)]
struct Changes {
    /// A value was set: an undo step of its own.
    set: bool,
    /// A number is being dragged: the edits of this key are one undo step.
    drag: Option<u64>,
    /// The drag, or typing the number, ended.
    drag_ended: bool,
}

impl Changes {
    /// A text field: its text is kept when the field loses the focus.
    fn text(&mut self, r: &egui::Response) {
        self.set |= r.lost_focus();
    }

    /// A dragged number, whose edits merge while `key` is the same.
    fn number(&mut self, r: &egui::Response, key: impl std::hash::Hash) {
        if r.changed() {
            self.drag = Some(properties::key(key));
        }
        self.drag_ended |= r.drag_stopped() || r.lost_focus();
    }

    /// The merge key of the edit to run: none when something else changed too.
    fn merge(&self) -> Option<u64> {
        if self.set { None } else { self.drag }
    }

    fn any(&self) -> bool {
        self.set || self.drag.is_some()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Finishes,
    Schemes,
}

/// The open Finish Manager.
pub struct FinishManagerDialog {
    page: Page,
    selected_finish: Option<FinishId>,
    finish_draft: Option<FinishDef>,
    finish_search: String,
    selected_scheme: Option<FinishSchemeId>,
    scheme_draft: Option<FinishScheme>,
    scheme_search: String,
    error: Option<String>,
    /// A short status line from the last action (e.g. a detached scheme).
    status: Option<String>,
    /// A finish whose deletion was refused as in use, waiting for a replacement.
    replace_pending: Option<FinishId>,
    replace_with: Option<FinishId>,
    /// Temporary text buffers for attribute fields and layer product refs of the selected finish.
    attr_allowed: BTreeMap<usize, String>,
    attr_min: BTreeMap<usize, String>,
    attr_max: BTreeMap<usize, String>,
    revision: u64,
    edits: Edits,
}

impl FinishManagerDialog {
    fn new(state: &AppState, edits: Edits) -> Self {
        let selected_finish = first_finish(state);
        let finish_draft = selected_finish.and_then(|id| state.project().finish_by_id(id).cloned());
        let selected_scheme = first_scheme(state);
        let scheme_draft = selected_scheme.and_then(|id| state.project().finish_scheme_by_id(id).cloned());
        Self {
            page: Page::Finishes,
            selected_finish,
            finish_draft,
            finish_search: String::new(),
            selected_scheme,
            scheme_draft,
            scheme_search: String::new(),
            error: None,
            status: None,
            replace_pending: None,
            replace_with: None,
            attr_allowed: BTreeMap::new(),
            attr_min: BTreeMap::new(),
            attr_max: BTreeMap::new(),
            revision: state.session.doc.revision(),
            edits,
        }
    }

    /// Forget the texts being typed for the selected finish.
    fn clear_buffers(&mut self) {
        self.attr_allowed.clear();
        self.attr_min.clear();
        self.attr_max.clear();
    }

    fn reload(&mut self, state: &AppState) {
        self.revision = state.session.doc.revision();
        self.status = None;
        self.clear_buffers();
        if self.replace_pending.is_some_and(|id| state.project().finish_by_id(id).is_none()) {
            self.replace_pending = None;
            self.replace_with = None;
        }
        if let Some(id) = self.selected_finish
            && let Some(def) = state.project().finish_by_id(id)
        {
            self.finish_draft = Some(def.clone());
        } else {
            self.selected_finish = first_finish(state);
            self.finish_draft = self.selected_finish.and_then(|id| state.project().finish_by_id(id).cloned());
        }
        if self.scheme_draft.as_ref().is_some_and(|def| def.id.0 == 0) {
            // Keep an unsaved new scheme draft across external refreshes.
        } else if let Some(id) = self.selected_scheme
            && let Some(def) = state.project().finish_scheme_by_id(id)
        {
            self.scheme_draft = Some(def.clone());
        } else {
            self.selected_scheme = first_scheme(state);
            self.scheme_draft = self.selected_scheme.and_then(|id| state.project().finish_scheme_by_id(id).cloned());
        }
    }
}

fn first_finish(state: &AppState) -> Option<FinishId> {
    state
        .project()
        .finish_types
        .values()
        .min_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)))
        .map(|f| f.id)
}

fn first_scheme(state: &AppState) -> Option<FinishSchemeId> {
    state
        .project()
        .finish_schemes
        .values()
        .min_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)))
        .map(|p| p.id)
}

/// Open the Finish Manager (as a new, undoable dialog session).
pub fn open(state: &mut AppState) {
    if state.dialogs.finishes.is_some() {
        return;
    }
    let edits = Edits::begin(state);
    state.dialogs.finishes = Some(FinishManagerDialog::new(state, edits));
}

/// Show the Finish Manager if it is open.
pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.finishes.take() else { return };
    if d.revision != state.session.doc.revision() {
        d.reload(state);
    }
    let (mut ok, mut measurements) = (0, 0);
    let response = Dialog::new("finish-manager", t!("cmd-finishes")).width(WIDTH).show(
        ctx,
        |ui| {
            crate::dialog::two_columns(ui, [270.0, 640.0], |ui, column| {
                if column == 0 {
                    list_pane(ui, state, &mut d);
                } else {
                    details_pane(ui, state, &mut d);
                }
            });
        },
        |f| {
            measurements = f.extra(t!("cmd-measurements"));
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if response.clicked == Some(measurements) {
        if commit_pending(state, &mut d) {
            state.dialogs.finishes = Some(d);
        } else {
            d.edits.finish(state, true);
            state.dialogs.finishes = None;
            crate::measurements_dialog::open(state);
        }
        return;
    }
    let mut keep = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if keep == Some(true) && commit_pending(state, &mut d) {
        // A refusal keeps the dialog open with its error shown.
        keep = None;
    }
    if let Some(keep) = keep {
        d.edits.finish(state, keep);
        state.dialogs.finishes = None;
    } else {
        state.dialogs.finishes = Some(d);
    }
}

/// Commit uncommitted finish/scheme drafts when OK is pressed. Returns
/// whether a refusal kept the dialog open.
fn commit_pending(state: &mut AppState, d: &mut FinishManagerDialog) -> bool {
    let finish_changed = d.finish_draft.as_ref().is_some_and(|def| state.project().finish_by_id(def.id) != Some(def));
    if finish_changed
        && let Some(def) = d.finish_draft.clone()
        && !commit_finish_def(state, d, &def, None)
    {
        return true;
    }
    let scheme_changed = d.scheme_draft.as_ref().is_some_and(|def| {
        if def.id.0 == 0 { !def.surfaces.is_empty() } else { state.project().finish_scheme_by_id(def.id) != Some(def) }
    });
    if scheme_changed
        && let Some(def) = d.scheme_draft.clone()
        && !commit_scheme(state, d, &def)
    {
        return true;
    }
    false
}

fn run<C: cc_engine::Command + serde::Serialize>(
    state: &mut AppState,
    error: &mut Option<String>,
    command: C,
) -> Option<serde_json::Value> {
    run_merged(state, error, command, None)
}

/// [`run`], merged into the previous edit of the same `merge` key.
fn run_merged<C: cc_engine::Command + serde::Serialize>(
    state: &mut AppState,
    error: &mut Option<String>,
    command: C,
    merge: Option<u64>,
) -> Option<serde_json::Value> {
    let result = match merge {
        Some(key) => state.session.run_merged(key, command),
        None => state.session.run(command),
    };
    match result {
        Ok(out) => {
            *error = None;
            Some(out)
        }
        Err(e) => {
            *error = Some(e.message);
            None
        }
    }
}

fn unit_arg(u: FinishUnit) -> cmd::UnitArg {
    match u {
        FinishUnit::SquareMetre => cmd::UnitArg::SquareMetre,
        FinishUnit::Metre => cmd::UnitArg::Metre,
        FinishUnit::Each => cmd::UnitArg::Each,
    }
}

fn finish_set_from(def: &FinishDef) -> cmd::FinishSet {
    cmd::FinishSet {
        finish: def.id.0,
        name: Some(def.name.clone()),
        description: Some(def.description.clone()),
        surface: Some(def.surface.as_str().to_string()),
        unit: Some(unit_arg(def.unit)),
        material: Some(def.material.as_ref().map(|m| Ref::Name(m.clone()))),
        attributes: Some(json!(def.attributes)),
        build_up: Some(Some(def.build_up.as_ref().map_or(serde_json::Value::Null, |b| json!({"layers": b.layers})))),
    }
}

/// Save `def` with `finish_set`; the edits of one `merge` key (a number being
/// dragged) are one undo step.
fn commit_finish_def(state: &mut AppState, d: &mut FinishManagerDialog, def: &FinishDef, merge: Option<u64>) -> bool {
    let command = finish_set_from(def);
    if run_merged(state, &mut d.error, command, merge).is_none() {
        return false;
    }
    d.revision = state.session.doc.revision();
    if let Some(saved) = state.project().finish_by_id(def.id) {
        d.finish_draft = Some(saved.clone());
    }
    d.clear_buffers();
    true
}

fn commit_scheme(state: &mut AppState, d: &mut FinishManagerDialog, def: &FinishScheme) -> bool {
    if def.id.0 == 0 {
        // An unsaved scheme is created by the engine once it has a surface;
        // an untouched default name gets the engine's unique "New scheme" name.
        let name = if def.name.trim().is_empty() || def.name == t!("finish-scheme-new-name") {
            None
        } else {
            Some(def.name.clone())
        };
        let command = cmd::FinishSchemeCreate { name, surfaces: json!(def.surfaces) };
        let Some(out) = run(state, &mut d.error, command) else { return false };
        let Some(id) = out["id"].as_u64() else { return false };
        let id = FinishSchemeId(id);
        d.revision = state.session.doc.revision();
        d.selected_scheme = Some(id);
        d.scheme_draft = state.project().finish_scheme_by_id(id).cloned();
        return true;
    }
    let command =
        cmd::FinishSchemeSet { scheme: def.id.0, name: Some(def.name.clone()), surfaces: Some(json!(def.surfaces)) };
    if run(state, &mut d.error, command).is_none() {
        return false;
    }
    d.revision = state.session.doc.revision();
    if let Some(saved) = state.project().finish_scheme_by_id(def.id) {
        d.scheme_draft = Some(saved.clone());
    }
    true
}

/// Commit pending edits of `page`'s selected item before navigating away or
/// running another action, so text fields that had focus are not lost when
/// their editor disappears. Returns false (with `d.error` set) when the
/// engine rejects the edit.
fn commit_draft(state: &mut AppState, d: &mut FinishManagerDialog, page: Page) -> bool {
    match page {
        Page::Finishes => {
            let Some(def) = d.finish_draft.clone() else { return true };
            if state.project().finish_by_id(def.id) == Some(&def) {
                return true;
            }
            commit_finish_def(state, d, &def, None)
        }
        Page::Schemes => {
            let Some(def) = d.scheme_draft.clone() else { return true };
            if def.id.0 == 0 {
                return def.surfaces.is_empty() || commit_scheme(state, d, &def);
            }
            if state.project().finish_scheme_by_id(def.id) == Some(&def) {
                return true;
            }
            commit_scheme(state, d, &def)
        }
    }
}

pub(crate) fn surface_label(surface: &SurfaceKind) -> String {
    match surface.as_str() {
        SurfaceKind::FLOOR => tr("fm-surface-floor"),
        SurfaceKind::WALL => tr("fm-surface-wall"),
        SurfaceKind::CEILING => tr("fm-surface-ceiling"),
        SurfaceKind::BASE => tr("fm-surface-base"),
        _ => surface.as_str().to_string(),
    }
}

fn unit_label(unit: FinishUnit, length_symbol: &str, area_symbol: &str) -> String {
    match unit {
        FinishUnit::SquareMetre => area_symbol.to_string(),
        FinishUnit::Metre => length_symbol.to_string(),
        FinishUnit::Each => tr("fm-unit-each"),
    }
}

/// Units that fit `surface`: length for base finishes, area or each for
/// floor/wall/ceiling, any way for custom surfaces.
fn surface_units(surface: &SurfaceKind) -> Vec<FinishUnit> {
    FinishUnit::ALL.into_iter().filter(|unit| unit.fits_surface(surface)).collect()
}

fn role_label(role: FinishLayerRole) -> String {
    let key = format!("fm-role-{}", role.code().replace('_', "-"));
    tr(&key)
}

fn surface_options() -> Vec<SurfaceKind> {
    [SurfaceKind::floor(), SurfaceKind::wall(), SurfaceKind::ceiling(), SurfaceKind::base()].into_iter().collect()
}

/// A field with a text, as wide as its column; whether it lost the focus is
/// noted in `changes`.
fn text_field(ui: &mut Ui, label: &str, text: &mut String, changes: &mut Changes) {
    settings::field(ui, label, None, |ui| changes.text(&ui.add(settings::text_edit(text, f32::INFINITY))));
}

/// A field with a combo box choosing among `items` (value and name), as wide
/// as its column; `empty` shows while the value is none of them. Returns
/// whether another one was picked.
fn combo_field<T: PartialEq + Clone>(
    ui: &mut Ui,
    label: &str,
    id: impl std::hash::Hash + std::fmt::Debug,
    value: &mut T,
    items: &[(T, String)],
    empty: &str,
) -> bool {
    let before = value.clone();
    settings::field(ui, label, None, |ui| {
        ui.spacing_mut().interact_size.y = 28.0;
        let shown = items.iter().find(|(v, _)| v == value).map_or(empty, |(_, name)| name.as_str());
        egui::ComboBox::from_id_salt(("fm-combo", id))
            .width(ui.available_width())
            .truncate()
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (v, name) in items {
                    ui.selectable_value(value, v.clone(), name);
                }
            });
    });
    *value != before
}

/// The project's materials as combo items, *Not set* (no name) first.
fn material_items(names: &[String]) -> Vec<(String, String)> {
    std::iter::once((String::new(), t!("fm-not-set"))).chain(names.iter().map(|n| (n.clone(), n.clone()))).collect()
}

/// A card with the fields of one item (an attribute, a layer).
fn item_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let spacing = ui.spacing().item_spacing;
    settings::card(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.spacing_mut().item_spacing = spacing;
            add(ui);
        });
    });
    ui.add_space(8.0);
}

/// A limit of a number attribute, typed in `buffer` until the field loses the
/// focus; empty is no limit. A text that is no number is an error, and the
/// limit stays.
fn limit_field(
    ui: &mut Ui,
    label: &str,
    limit: &mut Option<f64>,
    buffer: &mut BTreeMap<usize, String>,
    index: usize,
    error: &mut Option<String>,
    changes: &mut Changes,
) {
    let mut text = buffer.remove(&index).unwrap_or_else(|| limit.map(|v| v.to_string()).unwrap_or_default());
    let left =
        settings::field(ui, label, None, |ui| ui.add(settings::text_edit(&mut text, f32::INFINITY)).lost_focus());
    if !left {
        buffer.insert(index, text);
        return;
    }
    let typed = text.trim();
    let value =
        if typed.is_empty() { Some(None) } else { typed.parse::<f64>().ok().filter(|v| v.is_finite()).map(Some) };
    match value {
        Some(value) => {
            *limit = value;
            changes.set = true;
        }
        None => *error = Some(t!("fm-bad-number")),
    }
}

fn list_pane(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    let before = d.page;
    settings::tabs(
        ui,
        &mut d.page,
        &[(Page::Finishes, t!("fm-page-finishes")), (Page::Schemes, t!("fm-page-schemes"))],
    );
    if d.page != before && !commit_draft(state, d, before) {
        d.page = before;
    }
    match d.page {
        Page::Finishes => finishes_side(ui, state, d),
        Page::Schemes => schemes_side(ui, state, d),
    }
}

fn details_pane(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    egui::ScrollArea::vertical().id_salt("fm-details").max_height(DETAILS_HEIGHT).auto_shrink([false, false]).show(
        ui,
        |ui| match d.page {
            Page::Finishes => finishes_details(ui, state, d),
            Page::Schemes => schemes_details(ui, state, d),
        },
    );
}

fn material_names(state: &AppState) -> Vec<String> {
    let mut names: Vec<String> = state.project().materials.iter().map(|m| m.name.clone()).collect();
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b)));
    names
}

fn finishes_side(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    ui.add(TextEdit::singleline(&mut d.finish_search).hint_text(t!("fm-search")).desired_width(f32::INFINITY));
    ui.add_space(6.0);
    egui::Frame::new().stroke(egui::Stroke::new(1.0, PALETTE.border)).show(ui, |ui| {
        let search = d.finish_search.to_lowercase();
        let mut rows: Vec<FinishDef> = state
            .project()
            .finish_types
            .values()
            .filter(|f| {
                search.is_empty()
                    || f.name.to_lowercase().contains(&search)
                    || f.description.to_lowercase().contains(&search)
            })
            .cloned()
            .collect();
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        egui::ScrollArea::vertical()
            .id_salt("fm-finish-list")
            .max_height(LIST_HEIGHT)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if rows.is_empty() {
                    ui.label(crate::theme::muted(t!("fm-none")));
                }
                for row in rows {
                    let label = format!("{} — {}", row.name, surface_label(&row.surface));
                    if ui.selectable_label(d.selected_finish == Some(row.id), label).clicked()
                        && commit_draft(state, d, Page::Finishes)
                    {
                        d.selected_finish = Some(row.id);
                        d.finish_draft = Some(row.clone());
                        d.replace_pending = None;
                        d.status = None;
                        d.error = None;
                        d.clear_buffers();
                    }
                }
            });
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if settings::button(ui, true, &t!("fm-new")).clicked() && commit_draft(state, d, Page::Finishes) {
            let surface = SurfaceKind::floor();
            let command = cmd::FinishCreate {
                name: None,
                surface: surface.as_str().to_string(),
                unit: cmd::UnitArg::SquareMetre,
                material: None,
                description: None,
                attributes: None,
                build_up: None,
            };
            if let Some(out) = run(state, &mut d.error, command)
                && let Some(id) = out["id"].as_u64()
            {
                let id = FinishId(id);
                d.selected_finish = Some(id);
                d.finish_draft = state.project().finish_by_id(id).cloned();
                d.replace_pending = None;
                d.status = None;
                d.revision = state.session.doc.revision();
            }
        }
        let can_dup = d.finish_draft.is_some();
        if settings::button(ui, can_dup, &t!("fm-duplicate")).clicked()
            && commit_draft(state, d, Page::Finishes)
            && let Some(src) = d.finish_draft.clone()
        {
            let command = cmd::FinishDuplicate { finish: src.id.0, name: None };
            if let Some(out) = run(state, &mut d.error, command)
                && let Some(id) = out["id"].as_u64()
            {
                let id = FinishId(id);
                d.selected_finish = Some(id);
                d.finish_draft = state.project().finish_by_id(id).cloned();
                d.replace_pending = None;
                d.status = None;
                d.revision = state.session.doc.revision();
            }
        }
        let can_del = d.finish_draft.is_some();
        if settings::button(ui, can_del, &t!("action-delete")).clicked()
            && commit_draft(state, d, Page::Finishes)
            && let Some(def) = d.finish_draft.clone()
        {
            if run(state, &mut d.error, cmd::FinishDelete { finish: def.id.0, replace_with: None }).is_some() {
                d.revision = state.session.doc.revision();
                d.selected_finish = first_finish(state);
                d.finish_draft = d.selected_finish.and_then(|id| state.project().finish_by_id(id).cloned());
                d.replace_pending = None;
            } else if !state.project().finish_users(def.id).is_empty() {
                d.replace_pending = Some(def.id);
                d.replace_with = None;
                d.error = None;
            }
        }
    });
}

fn finishes_details(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    ui.set_width(ui.available_width());
    if let Some(pid) = d.replace_pending {
        let p = state.project();
        let name = p.finish_by_id(pid).map(|f| f.name.clone()).unwrap_or_default();
        let surface = p.finish_by_id(pid).map(|f| f.surface.clone());
        let users = p.finish_users(pid);
        let rooms: Vec<String> = users
            .rooms
            .iter()
            .filter_map(|id| p.element(*id))
            .map(|e| match &e.kind {
                cc_core::ElementKind::Room(r) => format!("{} — {}", r.number, r.name),
                _ => e.id.to_string(),
            })
            .collect();
        let schemes: Vec<String> =
            users.schemes.iter().filter_map(|id| p.finish_scheme_by_id(*id)).map(|x| x.name.clone()).collect();
        let mut candidates: Vec<(FinishId, String)> = p
            .finish_types
            .values()
            .filter(|f| f.id != pid && surface.as_ref() == Some(&f.surface))
            .map(|f| (f.id, f.name.clone()))
            .collect();
        candidates.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()).then(a.0.cmp(&b.0)));
        item_card(ui, |ui| {
            ui.label(RichText::new(t!("fm-delete-in-use", "name" => name)).size(13.0).color(PALETTE.danger));
            if !rooms.is_empty() {
                ui.label(
                    RichText::new(t!("fm-delete-in-use-rooms", "list" => rooms.join(", ")))
                        .size(12.0)
                        .color(PALETTE.text_muted),
                );
            }
            if !schemes.is_empty() {
                ui.label(
                    RichText::new(t!("fm-delete-in-use-schemes", "list" => schemes.join(", ")))
                        .size(12.0)
                        .color(PALETTE.text_muted),
                );
            }
            if !users.members.is_empty() {
                ui.label(
                    RichText::new(t!("fm-delete-in-use-members", "count" => users.members.len()))
                        .size(12.0)
                        .color(PALETTE.text_muted),
                );
            }
            if candidates.is_empty() {
                ui.label(t!("fm-no-replacement"));
            } else {
                let items: Vec<(Option<FinishId>, String)> =
                    candidates.iter().map(|(id, name)| (Some(*id), name.clone())).collect();
                combo_field(
                    ui,
                    &t!("fm-replace-with"),
                    "replace-with",
                    &mut d.replace_with,
                    &items,
                    &t!("fm-select-replacement"),
                );
            }
            ui.horizontal(|ui| {
                if settings::button(ui, d.replace_with.is_some(), &t!("fm-replace-delete")).clicked()
                    && let Some(rep) = d.replace_with
                    && run(state, &mut d.error, cmd::FinishDelete { finish: pid.0, replace_with: Some(rep.0) })
                        .is_some()
                {
                    d.revision = state.session.doc.revision();
                    d.replace_pending = None;
                    d.replace_with = None;
                    d.reload(state);
                    d.status = Some(t!("fm-finish-replaced"));
                }
                if settings::button(ui, true, &t!("fm-cancel-delete")).clicked() {
                    d.replace_pending = None;
                    d.replace_with = None;
                    d.error = None;
                }
            });
        });
        ui.add_space(6.0);
    }
    if let Some(message) = &d.error {
        ui.add_space(2.0);
        ui.label(RichText::new(message).size(12.0).color(PALETTE.danger));
    }
    if let Some(status) = &d.status {
        ui.label(RichText::new(status).size(12.0).color(PALETTE.text_muted));
    }
    if let Some(def) = d.finish_draft.take() {
        let mut def = def;
        let mut changes = Changes::default();
        finish_editor(ui, state, d, &mut def, &mut changes);
        let committed = changes.any() && commit_finish_def(state, d, &def, changes.merge());
        if !committed {
            d.finish_draft = Some(def);
        }
        if changes.drag_ended {
            state.session.doc.break_merge();
        }
    } else {
        settings::empty_state(ui, Icon::Finishes, &t!("fm-select-finish"));
    }
}

fn finish_editor(
    ui: &mut Ui,
    state: &mut AppState,
    d: &mut FinishManagerDialog,
    def: &mut FinishDef,
    changes: &mut Changes,
) {
    ui.set_width(ui.available_width());
    let materials = material_names(state);
    main_fields(ui, state, def, &materials, changes);
    ui.add_space(6.0);
    attributes(ui, d, def, changes);
    ui.add_space(6.0);
    build_up(ui, def, &materials, changes);
}

/// The finish's name, surface, unit, material and description.
fn main_fields(ui: &mut Ui, state: &AppState, def: &mut FinishDef, materials: &[String], changes: &mut Changes) {
    let units = &state.project().units;
    let length_symbol = cc_views::format::unit_symbol(units.length.unit.symbol()).to_string();
    let area_symbol = cc_views::format::unit_symbol(units.area.unit.symbol()).to_string();
    let mut material = def.material.clone().unwrap_or_default();
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            text_field(ui, &t!("fm-name"), &mut def.name, changes);
        } else if combo_field(
            ui,
            &t!("fm-material"),
            "material",
            &mut material,
            &material_items(materials),
            &material_name(def),
        ) {
            def.material = (!material.is_empty()).then(|| material.clone());
            changes.set = true;
        }
    });
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            let surfaces: Vec<_> = surface_options().into_iter().map(|s| (s.clone(), surface_label(&s))).collect();
            let shown = surface_label(&def.surface);
            if combo_field(ui, &t!("fm-surface"), "surface", &mut def.surface, &surfaces, &shown) {
                if !def.unit.fits_surface(&def.surface) {
                    def.unit = FinishUnit::for_surface(&def.surface);
                }
                changes.set = true;
            }
        } else {
            let label = |unit| unit_label(unit, &length_symbol, &area_symbol);
            let units: Vec<_> = surface_units(&def.surface).into_iter().map(|u| (u, label(u))).collect();
            let shown = label(def.unit);
            changes.set |= combo_field(ui, &t!("fm-measured-in"), "unit", &mut def.unit, &units, &shown);
        }
    });
    if materials.is_empty() {
        settings::note(ui, &t!("fm-no-materials"));
    }
    if let Some(m) = def.material.as_deref().and_then(|name| state.project().material(name)) {
        let details = format!(
            "{}: {}  •  {}: {}",
            t!("fm-material-class"),
            tr(m.identity.class.key()),
            t!("fm-appearance"),
            tr(m.appearance.finish.key())
        );
        settings::note(ui, &details);
        let product: Vec<&str> = [&m.identity.manufacturer, &m.identity.model, &m.identity.url]
            .into_iter()
            .map(String::as_str)
            .filter(|s| !s.is_empty())
            .collect();
        if !product.is_empty() {
            settings::note(ui, &product.join(" · "));
        }
    }
    settings::field(ui, &t!("fm-description"), None, |ui| {
        let text = TextEdit::multiline(&mut def.description)
            .margin(egui::Margin::symmetric(8, 6))
            .desired_rows(2)
            .desired_width(f32::INFINITY);
        changes.text(&ui.add(text));
    });
}

/// The name shown for a material the project no longer has.
fn material_name(def: &FinishDef) -> String {
    def.material.clone().unwrap_or_else(|| t!("fm-not-set"))
}

fn attributes(ui: &mut Ui, d: &mut FinishManagerDialog, def: &mut FinishDef, changes: &mut Changes) {
    let mut add = false;
    settings::list_title(ui, &t!("fm-attributes"), None, |ui| {
        add = settings::button(ui, true, &t!("fm-add-attribute")).clicked();
    });
    let finish = def.id;
    let mut removed = None;
    for (i, attr) in def.attributes.iter_mut().enumerate() {
        item_card(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if settings::icon_button(ui, Icon::Delete, &t!("action-delete"), true, true).clicked() {
                    removed = Some(i);
                }
            });
            attribute_fields(ui, d, finish, i, attr, changes);
        });
    }
    if add {
        // Saved once it has a name: the engine takes no attribute without one.
        def.attributes.push(FinishAttribute {
            name: String::new(),
            definition: String::new(),
            source: String::new(),
            value: FinishValue::Text { value: String::new() },
            allowed: Vec::new(),
            min: None,
            max: None,
        });
        d.clear_buffers();
    }
    if let Some(i) = removed {
        def.attributes.remove(i);
        d.clear_buffers();
        changes.set = true;
    }
}

fn attribute_fields(
    ui: &mut Ui,
    d: &mut FinishManagerDialog,
    finish: FinishId,
    i: usize,
    attr: &mut FinishAttribute,
    changes: &mut Changes,
) {
    let kinds: Vec<(u8, String)> = ["fm-kind-text", "fm-kind-number", "fm-kind-bool", "fm-kind-choice"]
        .into_iter()
        .zip(0..)
        .map(|(key, kind)| (kind, tr(key)))
        .collect();
    let mut kind = match attr.value {
        FinishValue::Text { .. } => 0,
        FinishValue::Number { .. } => 1,
        FinishValue::Bool { .. } => 2,
        FinishValue::Choice { .. } => 3,
    };
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            text_field(ui, &t!("fm-name"), &mut attr.name, changes);
        } else if combo_field(ui, &t!("fm-type"), ("kind", i), &mut kind, &kinds, "") {
            attr.allowed.clear();
            attr.min = None;
            attr.max = None;
            d.clear_buffers();
            attr.value = match kind {
                0 => FinishValue::Text { value: String::new() },
                1 => FinishValue::Number { value: 0.0, unit: String::new() },
                2 => FinishValue::Bool { value: false },
                _ => FinishValue::Choice { value: String::new() },
            };
            changes.set = true;
        }
    });
    match &mut attr.value {
        FinishValue::Text { value } => text_field(ui, &t!("fm-value"), value, changes),
        FinishValue::Number { value, unit } => {
            settings::columns(ui, COLUMN_GAP, |ui, column| {
                if column == 0 {
                    settings::field(ui, &t!("fm-value"), None, |ui| {
                        let r = settings::drag_wide(ui, properties::number_drag(value).speed(0.1));
                        changes.number(&r, ("finish-attribute", finish, i));
                    });
                } else {
                    text_field(ui, &t!("fm-unit"), unit, changes);
                }
            });
            settings::columns(ui, COLUMN_GAP, |ui, column| {
                let (label, limit, buffer) = if column == 0 {
                    (t!("fm-min"), &mut attr.min, &mut d.attr_min)
                } else {
                    (t!("fm-max"), &mut attr.max, &mut d.attr_max)
                };
                limit_field(ui, &label, limit, buffer, i, &mut d.error, changes);
            });
        }
        FinishValue::Bool { value } => {
            settings::field(ui, &t!("fm-value"), None, |ui| {
                changes.set |= crate::table::labeled_checkbox(ui, value, t!("fm-yes")).changed();
            });
        }
        FinishValue::Choice { value } => settings::columns(ui, COLUMN_GAP, |ui, column| {
            if column == 0 {
                let mut text = d.attr_allowed.remove(&i).unwrap_or_else(|| attr.allowed.join(", "));
                let left = settings::field(ui, &t!("fm-allowed"), None, |ui| {
                    ui.add(settings::text_edit(&mut text, f32::INFINITY)).lost_focus()
                });
                if left {
                    attr.allowed = text.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                    if !attr.allowed.contains(value) {
                        *value = attr.allowed.first().cloned().unwrap_or_default();
                    }
                    changes.set = true;
                } else {
                    d.attr_allowed.insert(i, text);
                }
            } else if attr.allowed.is_empty() {
                text_field(ui, &t!("fm-value"), value, changes);
            } else {
                let items: Vec<_> = attr.allowed.iter().map(|v| (v.clone(), v.clone())).collect();
                changes.set |= combo_field(ui, &t!("fm-value"), ("choice", i), value, &items, "");
            }
        }),
    }
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            text_field(ui, &t!("fm-attribute-definition"), &mut attr.definition, changes);
        } else {
            text_field(ui, &t!("fm-source"), &mut attr.source, changes);
        }
    });
}

fn build_up(ui: &mut Ui, def: &mut FinishDef, materials: &[String], changes: &mut Changes) {
    let finish = def.id;
    let mut add = false;
    let mut remove = false;
    settings::list_title(ui, &t!("fm-build-up"), None, |ui| {
        if def.build_up.is_none() {
            add = settings::button(ui, true, &t!("fm-add-build-up")).clicked();
        } else {
            remove = settings::button(ui, true, &t!("fm-remove-build-up")).clicked();
            add = settings::button(ui, true, &t!("fm-add-layer")).clicked();
        }
    });
    if let Some(build) = &mut def.build_up {
        let mut removed = None;
        let mut moved: Option<(usize, usize)> = None;
        let count = build.layers.len();
        for (i, layer) in build.layers.iter_mut().enumerate() {
            item_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} {}", t!("fm-layer"), i + 1)).size(12.0).color(PALETTE.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if settings::icon_button(ui, Icon::Delete, &t!("action-delete"), true, true).clicked() {
                            removed = Some(i);
                        }
                        if i + 1 < count && ui.small_button("↓").clicked() {
                            moved = Some((i, i + 1));
                        }
                        if i > 0 && ui.small_button("↑").clicked() {
                            moved = Some((i, i - 1));
                        }
                    });
                });
                layer_fields(ui, finish, i, layer, materials, changes);
            });
        }
        if let Some((a, b)) = moved {
            build.layers.swap(a, b);
            changes.set = true;
        }
        if let Some(i) = removed {
            build.layers.remove(i);
            changes.set = true;
            // A build-up has at least one layer.
            remove |= build.layers.is_empty();
        }
        if add {
            // Saved once it has a name: the engine takes no layer without one.
            build.layers.push(FinishLayer::default());
        }
    } else if add {
        def.build_up =
            Some(FinishBuildUp { id: BuildUpId(0), uid: Uid::default(), layers: vec![FinishLayer::default()] });
    }
    if remove {
        def.build_up = None;
        changes.set = true;
    }
}

fn layer_fields(
    ui: &mut Ui,
    finish: FinishId,
    i: usize,
    layer: &mut FinishLayer,
    materials: &[String],
    changes: &mut Changes,
) {
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            text_field(ui, &t!("fm-name"), &mut layer.name, changes);
        } else {
            let roles: Vec<_> = FinishLayerRole::ALL.into_iter().map(|r| (r, role_label(r))).collect();
            changes.set |= combo_field(ui, &t!("fm-role"), ("role", i), &mut layer.role, &roles, "");
        }
    });
    settings::columns(ui, COLUMN_GAP, |ui, column| {
        if column == 0 {
            settings::field(ui, &t!("fm-thickness"), None, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(28.0);
                    let mut has = layer.thickness.is_some();
                    if crate::table::labeled_checkbox(ui, &mut has, t!("fm-optional")).changed() {
                        layer.thickness = has.then_some(0.01);
                        changes.set = true;
                    }
                    if let Some(thickness) = &mut layer.thickness {
                        let range = MIN_LAYER_THICKNESS..=MAX_LAYER_THICKNESS;
                        let r = settings::drag(ui, properties::length_drag(thickness).speed(0.001).range(range));
                        changes.number(&r, ("finish-layer-thickness", finish, i));
                    }
                });
            });
        } else {
            let shown = layer.material.clone();
            changes.set |= combo_field(
                ui,
                &t!("fm-material"),
                ("layer-material", i),
                &mut layer.material,
                &material_items(materials),
                &shown,
            );
        }
    });
    text_field(ui, &t!("fm-note"), &mut layer.note, changes);
}

fn schemes_side(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    ui.add(TextEdit::singleline(&mut d.scheme_search).hint_text(t!("fm-search")).desired_width(f32::INFINITY));
    ui.add_space(6.0);
    egui::Frame::new().stroke(egui::Stroke::new(1.0, PALETTE.border)).show(ui, |ui| {
        let search = d.scheme_search.to_lowercase();
        let mut rows: Vec<FinishScheme> = state
            .project()
            .finish_schemes
            .values()
            .filter(|p| search.is_empty() || p.name.to_lowercase().contains(&search))
            .cloned()
            .collect();
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        egui::ScrollArea::vertical()
            .id_salt("fm-scheme-list")
            .max_height(LIST_HEIGHT)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if rows.is_empty() {
                    ui.label(crate::theme::muted(t!("fm-none")));
                }
                for row in rows {
                    let label = row.name.clone();
                    if ui.selectable_label(d.selected_scheme == Some(row.id), label).clicked()
                        && commit_draft(state, d, Page::Schemes)
                    {
                        d.selected_scheme = Some(row.id);
                        d.scheme_draft = Some(row.clone());
                        d.error = None;
                        d.status = None;
                    }
                }
            });
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if settings::button(ui, true, &t!("fm-new")).clicked() && commit_draft(state, d, Page::Schemes) {
            d.scheme_draft = Some(FinishScheme {
                id: FinishSchemeId(0),
                uid: Uid::default(),
                name: t!("finish-scheme-new-name"),
                surfaces: BTreeMap::new(),
            });
            d.selected_scheme = None;
            d.error = None;
            d.status = None;
        }
        let can_dup = d.scheme_draft.as_ref().is_some_and(|def| def.id.0 != 0);
        if settings::button(ui, can_dup, &t!("fm-duplicate")).clicked()
            && commit_draft(state, d, Page::Schemes)
            && let Some(src) = d.scheme_draft.clone()
        {
            let command = cmd::FinishSchemeDuplicate { scheme: src.id.0, name: None };
            if let Some(out) = run(state, &mut d.error, command)
                && let Some(id) = out["id"].as_u64()
            {
                let id = FinishSchemeId(id);
                d.selected_scheme = Some(id);
                d.scheme_draft = state.project().finish_scheme_by_id(id).cloned();
                d.status = None;
                d.revision = state.session.doc.revision();
            }
        }
        let can_del = d.scheme_draft.as_ref().is_some_and(|def| def.id.0 != 0);
        if settings::button(ui, can_del, &t!("action-delete")).clicked()
            && commit_draft(state, d, Page::Schemes)
            && let Some(def) = d.scheme_draft.clone()
        {
            let id = def.id;
            let detached = state.project().finish_scheme_rooms(id).len();
            if run(state, &mut d.error, cmd::FinishSchemeDelete { scheme: id.0 }).is_some() {
                d.revision = state.session.doc.revision();
                d.selected_scheme = first_scheme(state);
                d.scheme_draft = d.selected_scheme.and_then(|id| state.project().finish_scheme_by_id(id).cloned());
                d.status = Some(t!("fm-scheme-detached", "count" => detached.to_string()));
            }
        }
    });
}

fn schemes_details(ui: &mut Ui, state: &mut AppState, d: &mut FinishManagerDialog) {
    ui.set_width(ui.available_width());
    if let Some(message) = &d.error {
        ui.label(RichText::new(message).size(12.0).color(PALETTE.danger));
    }
    if let Some(status) = &d.status {
        ui.label(RichText::new(status).size(12.0).color(PALETTE.text_muted));
    }
    if let Some(def) = d.scheme_draft.take() {
        let mut def = def;
        let mut changes = Changes::default();
        scheme_editor(ui, state, &mut def, &mut changes);
        let committed = changes.any() && commit_scheme(state, d, &def);
        if !committed {
            d.scheme_draft = Some(def);
        }
    } else {
        settings::empty_state(ui, Icon::FinishScheme, &t!("fm-select-scheme"));
    }
}

fn scheme_editor(ui: &mut Ui, state: &AppState, def: &mut FinishScheme, changes: &mut Changes) {
    ui.set_width(ui.available_width());
    text_field(ui, &t!("fm-name"), &mut def.name, changes);
    let mut surfaces = surface_options();
    for key in def.surfaces.keys() {
        if !surfaces.contains(key) {
            surfaces.push(key.clone());
        }
    }
    let mut finishes: Vec<&FinishDef> = state.project().finish_types.values().collect();
    finishes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    for pair in surfaces.chunks(2) {
        settings::columns(ui, COLUMN_GAP, |ui, column| {
            let Some(surface) = pair.get(column) else { return };
            let current = def.surfaces.get(surface).copied();
            let mut chosen = current;
            let mut items: Vec<(Option<FinishId>, String)> = Vec::new();
            // A scheme needs a surface, so its only finish can be changed but not cleared.
            if current.is_none() || def.surfaces.len() > 1 {
                items.push((None, t!("fm-not-set")));
            }
            items.extend(finishes.iter().filter(|f| f.surface == *surface).map(|f| (Some(f.id), f.name.clone())));
            let id = ("scheme-surface", surface.as_str());
            if combo_field(ui, &surface_label(surface), id, &mut chosen, &items, &t!("fm-not-set")) {
                match chosen {
                    Some(finish) => def.surfaces.insert(surface.clone(), finish),
                    None => def.surfaces.remove(surface),
                };
                changes.set = true;
            }
        });
    }
    settings::note(ui, &t!("fm-scheme-needs-finish"));
    let rooms = if def.id.0 == 0 { 0 } else { state.project().finish_scheme_rooms(def.id).len() };
    settings::note(ui, &t!("fm-scheme-used-by", "count" => rooms.to_string()));
}
