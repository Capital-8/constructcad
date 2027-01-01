//! The searchable finish picker shared by the room properties palette and the
//! finish cells of room schedules: a combo box with a search field over a
//! scrolled list, and entries that clear the assignment above its options.

use crate::actions;
use crate::state::AppState;
use crate::t;
use cc_core::finish::{FinishDef, FinishSource, SurfaceKind};
use cc_core::{ElementId, ElementKind, FinishId, Project};
use cc_engine::commands::finishes as cmd;

/// Height of the scrolled list of a picker. It is fixed: a ComboBox shrinks its
/// popup to the content once, and a filter that later finds more rows would
/// stay clipped.
const LIST_HEIGHT: f32 = 190.0;
/// Room for the search field above the list, so that only the list scrolls.
const SEARCH_HEIGHT: f32 = 50.0;

/// What was clicked in a picker.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pick<T> {
    /// The entry that clears the assignment.
    Clear,
    /// The entry that drops the overrides of the followed scheme.
    ClearOverrides,
    Value(T),
}

/// One choice in a picker: its value, displayed label and a tooltip shown on
/// hover, which the search also reads.
pub(crate) struct OptionRow<T> {
    pub value: T,
    pub label: String,
    pub tip: String,
}

/// A picker's texts and the entries above its options (label, selected).
pub(crate) struct Picker<'a, T> {
    /// Tells the pickers of a window apart.
    pub id: egui::Id,
    pub label: &'a str,
    pub shown: &'a str,
    pub hover: &'a str,
    /// Shown when there is nothing to pick.
    pub empty: String,
    pub entries: Vec<(Pick<T>, String, bool)>,
    pub current: Option<T>,
}

/// What happened to a picker in a frame.
pub(crate) struct Outcome<T> {
    pub pick: Option<Pick<T>>,
    /// The box itself was clicked, which opens or closes its list.
    pub clicked: bool,
}

pub(crate) fn room(project: &Project, id: u64) -> Option<&cc_core::Room> {
    match &project.element(ElementId(id))?.kind {
        ElementKind::Room(room) => Some(room),
        _ => None,
    }
}

pub(crate) fn rooms<'a>(project: &'a Project, ids: &[u64]) -> Vec<&'a cc_core::Room> {
    ids.iter().filter_map(|id| room(project, *id)).collect()
}

/// The value every item shares, or `None` when they differ.
pub(crate) fn shared<T: Copy + PartialEq>(values: &[T]) -> Option<T> {
    let first = *values.first()?;
    values.iter().all(|v| *v == first).then_some(first)
}

impl<T: Copy + PartialEq> Picker<'_, T> {
    /// The searchable combo box of a row, and what was clicked in it. `options`
    /// is only called while the picker is open.
    pub(crate) fn show(self, ui: &mut egui::Ui, options: impl FnOnce() -> Vec<OptionRow<T>>) -> Outcome<T> {
        let Self { id, label, shown, hover, empty, entries, current } = self;
        let search_id = id.with("search");
        let mut picked = None;
        let combo = egui::ComboBox::from_id_salt(id)
            .selected_text(shown)
            .width(ui.available_width())
            .truncate()
            .height(LIST_HEIGHT + SEARCH_HEIGHT)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                let mut search = ui.ctx().data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
                ui.add(
                    egui::TextEdit::singleline(&mut search)
                        .hint_text(t!("fm-search"))
                        .desired_width((ui.available_width() - 4.0).max(180.0)),
                );
                let needle = crate::palette::fold(search.trim());
                ui.ctx().data_mut(|d| d.insert_temp(search_id, search));
                egui::ScrollArea::vertical()
                    .id_salt("finish-palette-list")
                    .max_height(LIST_HEIGHT)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (pick, label, selected) in entries {
                            if ui.selectable_label(selected, label).clicked() {
                                picked = Some(pick);
                            }
                        }
                        let options = options();
                        let mut any_option = false;
                        for option in &options {
                            if !needle.is_empty()
                                && !crate::palette::fold(&format!("{} {}", option.label, option.tip)).contains(&needle)
                            {
                                continue;
                            }
                            any_option = true;
                            let mut response = ui.selectable_label(current == Some(option.value), &option.label);
                            if !option.tip.trim().is_empty() {
                                response = response.on_hover_text(&option.tip);
                            }
                            if response.clicked() {
                                picked = Some(Pick::Value(option.value));
                            }
                        }
                        if !any_option {
                            let text = if options.is_empty() { empty } else { t!("fm-palette-no-match") };
                            ui.label(crate::theme::muted(text));
                        }
                    });
                if picked.is_some() {
                    ui.close();
                }
            });
        // However it was closed (a pick, Esc, a click outside), it opens unfiltered the next time.
        if !egui::ComboBox::is_open(ui.ctx(), combo.response.id) {
            ui.ctx().data_mut(|d| d.remove::<String>(search_id));
        }
        let response = combo.response;
        let clicked = response.clicked();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::new(egui::WidgetType::ComboBox);
            info.enabled = ui.is_enabled();
            info.label = Some(label.to_string());
            info.current_text_value = Some(shown.to_string());
            info
        });
        if !hover.trim().is_empty() {
            response.on_hover_text(hover);
        }
        Outcome { pick: picked, clicked }
    }
}

fn finish_options(p: &Project, surface: &SurfaceKind) -> Vec<OptionRow<FinishId>> {
    let mut list: Vec<&FinishDef> = p.finish_types.values().filter(|d| d.surface == *surface).collect();
    list.sort_by_cached_key(|d| (d.name.to_lowercase(), d.id));
    list.into_iter().map(|d| OptionRow { value: d.id, label: d.name.clone(), tip: d.description.clone() }).collect()
}

/// Where a surface's picker is.
#[derive(Clone, Copy)]
pub(crate) struct SurfacePicker<'a> {
    pub id: egui::Id,
    pub label: &'a str,
    /// Whether the box marks an override; its tooltip always does.
    pub mark: bool,
}

/// The picker of the finish `ids` have on `surface`. A pick sets it (an
/// override where the room follows a scheme), the entry above the finishes
/// clears it; one undo step for all the rooms. Returns whether it was clicked.
pub(crate) fn surface_picker(
    ui: &mut egui::Ui,
    state: &mut AppState,
    ids: &[u64],
    surface: &SurfaceKind,
    at: SurfacePicker<'_>,
) -> bool {
    let p = state.project();
    let selected = rooms(p, ids);
    let resolved: Vec<_> = selected.iter().map(|r| r.finishes.resolved(p, surface)).collect();
    // `None`: the rooms differ; `Some(None)`: no room has a finish here.
    let common = shared(&resolved.iter().map(|r| r.map(|(id, _)| id)).collect::<Vec<_>>());
    let current = common.flatten();
    let overridden = resolved.iter().flatten().any(|(_, source)| *source == FinishSource::Override);
    let def = current.and_then(|id| p.finish_by_id(id));
    let mut hover = def.map(|d| d.description.trim().to_string()).unwrap_or_default();
    let mut shown = match (common, def) {
        (None, _) => t!("props-varies"),
        (_, None) => t!("fm-not-set"),
        (_, Some(def)) => def.name.clone(),
    };
    if let Some(def) = def.filter(|_| overridden) {
        // The name is there too: a long one hides the mark in a narrow palette.
        let marked = t!("fm-palette-override", "name" => def.name.clone());
        hover = format!("{marked}\n{hover}").trim().to_string();
        if at.mark {
            shown = marked;
        }
    }
    let mut entries = Vec::new();
    if selected.iter().any(|r| r.finishes.surfaces.contains_key(surface)) {
        let follows = selected.iter().any(|r| r.finishes.scheme.is_some());
        let text = if follows { t!("fm-palette-use-scheme") } else { t!("fm-not-set") };
        entries.push((Pick::Clear, text, false));
    }
    let picker = Picker {
        id: at.id,
        label: at.label,
        shown: &shown,
        hover: &hover,
        empty: t!("fm-palette-no-finishes"),
        entries,
        current,
    };
    let outcome = picker.show(ui, || finish_options(p, surface));
    let (rooms, surface) = (ids.to_vec(), Some(surface.as_str().to_string()));
    match outcome.pick {
        Some(Pick::Value(id)) if current != Some(id) => {
            actions::run_command(state, cmd::RoomFinishSet { rooms, surface, finish: Some(id.0), scheme: None });
        }
        Some(Pick::Clear) => {
            actions::run_command(state, cmd::RoomFinishClear { rooms, surface });
        }
        _ => {}
    }
    outcome.clicked || outcome.pick.is_some()
}
