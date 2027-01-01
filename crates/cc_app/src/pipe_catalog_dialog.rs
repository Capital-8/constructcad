//! The Pipe Catalog (*Systems → Plumbing → Pipe Catalog*, also *Manage →
//! Pipe Catalog*): the project's pipe series and the built-in ones, filtered
//! by region and use; the selected series' sizes (outside diameter, wall,
//! inside diameter) and the fittings sold for it. *Load series* copies a
//! built-in series in, *Create types* makes pipe types of the sizes
//! checked, *Import file…* and *Export…* read and write series files and
//! *Delete* removes a project series (its types become free). Every change
//! is a `pipe_*` command; OK keeps them, Cancel undoes them all
//! (`dialog::session`, through [`crate::graphics_dialog::Edits`]).
//!
//! Also here: the pipe tool's type list grouped by series
//! ([`grouped_types`]) and the fittings a new pipe makes, named in the status
//! bar ([`report_fittings`]).

use crate::dialog::Dialog;
use crate::graphics_dialog::Edits;
use crate::i18n::tr;
use crate::state::AppState;
use crate::t;
use crate::table;
use crate::theme::{self, PALETTE};
use cc_core::pipe_catalog::Region;
use cc_core::{ElementId, ElementTypeId, PipeSeriesId, Project, TypeData};
use cc_engine::Ref;
use cc_engine::commands::pipe_takeoff::PipeSeriesSet;
use cc_engine::commands::pipe_transition::{PipeTransitionDelete, PipeTransitionSet};
use cc_engine::commands::pipes as cmd;
use egui::{Context, RichText, Stroke, Ui};
use serde_json::Value;
use std::collections::BTreeSet;

/// A series in the list: one of the project's or a built-in one not yet loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Project(PipeSeriesId),
    BuiltIn(String),
}

/// One series of the list.
#[derive(Debug, Clone)]
struct ListRow {
    selection: Selection,
    code: String,
    name: String,
    /// The built-in region (a project series copied from the catalog has its region).
    region: Option<Region>,
    use_: String,
}

#[derive(Default)]
struct Cache {
    revision: Option<u64>,
    project: Vec<ListRow>,
    built_in: Vec<ListRow>,
    /// The selected series in the file form (millimeters).
    detail: Option<(Selection, Value)>,
}

/// The open Pipe Catalog.
pub struct PipeCatalogDialog {
    pub(crate) selected: Option<Selection>,
    region: Option<Region>,
    /// `supply`, `drain` or every use.
    use_: Option<&'static str>,
    /// The size labels checked for *Create types*.
    pub(crate) picked: BTreeSet<String>,
    error: Option<String>,
    /// The transition being added: the other series' code and the adapter's name.
    pub(crate) transition: (String, String),
    cache: Cache,
    edits: Edits,
}

/// Open the Pipe Catalog (on series `select`, when given).
pub fn open(state: &mut AppState) {
    open_on(state, None);
}

/// Open the Pipe Catalog with `select` selected.
pub fn open_on(state: &mut AppState, select: Option<Selection>) {
    if state.dialogs.pipe_catalog.is_some() {
        return;
    }
    let edits = Edits::begin(state);
    state.dialogs.pipe_catalog = Some(PipeCatalogDialog {
        selected: select,
        region: None,
        use_: None,
        picked: BTreeSet::new(),
        error: None,
        transition: Default::default(),
        cache: Cache::default(),
        edits,
    });
}

/// Run an edit; a refusal goes to the dialog's error line.
fn run<C: cc_engine::Command + serde::Serialize>(
    state: &mut AppState,
    error: &mut Option<String>,
    command: C,
) -> Option<Value> {
    match state.session.run(command) {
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

fn region_of(code: &str) -> Option<Region> {
    cc_core::pipe_catalog::built_in_of(code).map(|b| b.region)
}

/// Read the lists and the selected series again when the model changed.
fn refresh(state: &mut AppState, d: &mut PipeCatalogDialog) {
    let revision = state.session.doc.revision();
    if d.cache.revision != Some(revision) {
        let out = state.session.run(cmd::PipeSeriesList::default()).unwrap_or_default();
        let project: Vec<ListRow> = out["series"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                let code = s["code"].as_str()?.to_string();
                Some(ListRow {
                    selection: Selection::Project(PipeSeriesId(s["id"].as_u64()?)),
                    name: s["name"].as_str().unwrap_or(&code).to_string(),
                    region: region_of(&code),
                    use_: s["use"].as_str().unwrap_or("any").to_string(),
                    code,
                })
            })
            .collect();
        if d.cache.built_in.is_empty() {
            let out = state.session.run(cmd::PipeCatalog::default()).unwrap_or_default();
            d.cache.built_in = out["series"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| {
                    let code = s["code"].as_str()?.to_string();
                    Some(ListRow {
                        selection: Selection::BuiltIn(code.clone()),
                        name: s["name"].as_str().unwrap_or(&code).to_string(),
                        region: region_of(&code),
                        use_: s["use"].as_str().unwrap_or("any").to_string(),
                        code,
                    })
                })
                .collect();
        }
        d.cache.project = project;
        d.cache.revision = Some(revision);
        d.cache.detail = None;
        // A built-in series just loaded: select the project's copy.
        if let Some(Selection::BuiltIn(code)) = &d.selected
            && let Some(row) = d.cache.project.iter().find(|r| r.code == *code)
        {
            d.selected = Some(row.selection.clone());
        }
    }
    let exists = |s: &Selection| d.cache.project.iter().chain(&d.cache.built_in).any(|r| r.selection == *s);
    if d.selected.as_ref().is_none_or(|s| !exists(s)) {
        d.selected = d.cache.project.first().or(d.cache.built_in.first()).map(|r| r.selection.clone());
    }
    if d.cache.detail.as_ref().map(|(s, _)| s) != d.selected.as_ref() {
        d.picked.clear();
        d.cache.detail = d.selected.clone().and_then(|s| {
            let out = match &s {
                Selection::Project(id) => state.session.run(cmd::PipeSeriesGet { series: Ref::Id(id.0) }).ok()?,
                Selection::BuiltIn(code) => {
                    let out = state.session.run(cmd::PipeCatalog { series: Some(code.clone()) }).ok()?;
                    out["series"][0].clone()
                }
            };
            Some((s, out))
        });
    }
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.pipe_catalog.take() else { return };
    refresh(state, &mut d);
    let mut ok = 0;
    let response = Dialog::new("pipe-catalog", t!("pipe-catalog-title")).width(940.0).show(
        ctx,
        |ui| {
            crate::dialog::two_columns(ui, [280.0, 650.0], |ui, column| {
                if column == 0 {
                    list(ui, state, &mut d);
                } else {
                    details(ui, state, &mut d);
                }
            });
        },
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
        None => state.dialogs.pipe_catalog = Some(d),
    }
}

// ---------------------------------------------------------------- the list

fn use_label(code: &str) -> String {
    tr(&format!("pipe-use-{code}"))
}

fn list(ui: &mut Ui, state: &mut AppState, d: &mut PipeCatalogDialog) {
    egui::Grid::new("pipe-catalog-filters").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label(theme::muted(t!("pipe-catalog-region")));
        let shown = d.region.map_or_else(|| t!("pipe-catalog-all"), |r| tr(r.key()));
        egui::ComboBox::from_id_salt("pipe-catalog-region").selected_text(shown).width(170.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut d.region, None, t!("pipe-catalog-all"));
            for r in Region::ALL {
                ui.selectable_value(&mut d.region, Some(r), tr(r.key()));
            }
        });
        ui.end_row();
        ui.label(theme::muted(t!("pipe-catalog-use")));
        let shown = d.use_.map_or_else(|| t!("pipe-catalog-all"), use_label);
        egui::ComboBox::from_id_salt("pipe-catalog-use").selected_text(shown).width(170.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut d.use_, None, t!("pipe-catalog-all"));
            for u in ["supply", "drain"] {
                ui.selectable_value(&mut d.use_, Some(u), use_label(u));
            }
        });
        ui.end_row();
    });
    ui.add_space(4.0);
    let keep = |r: &&ListRow| {
        d.region.is_none_or(|g| r.region == Some(g)) && d.use_.is_none_or(|u| r.use_ == u || r.use_ == "any")
    };
    let project: Vec<ListRow> = d.cache.project.iter().filter(keep).cloned().collect();
    let loaded: BTreeSet<&str> = d.cache.project.iter().map(|r| r.code.as_str()).collect();
    let built_in: Vec<ListRow> =
        d.cache.built_in.iter().filter(keep).filter(|r| !loaded.contains(r.code.as_str())).cloned().collect();
    egui::Frame::new().stroke(Stroke::new(1.0, PALETTE.border)).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("pipe-catalog-list").max_height(420.0).auto_shrink([false, false]).show(
            ui,
            |ui| {
                for (id, title, rows) in [
                    ("pipe-catalog-project", t!("pipe-catalog-in-project"), project),
                    ("pipe-catalog-built-in", t!("pipe-catalog-built-in"), built_in),
                ] {
                    if rows.is_empty() {
                        continue;
                    }
                    table::section(ui, id, title, |ui| {
                        for r in rows {
                            let on = d.selected.as_ref() == Some(&r.selection);
                            if ui.selectable_label(on, &r.name).on_hover_text(&r.code).clicked() {
                                d.selected = Some(r.selection.clone());
                                d.error = None;
                            }
                        }
                    });
                }
            },
        );
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t!("pipe-catalog-import-file")).clicked() {
            import_file(state, d);
        }
        let project = match &d.selected {
            Some(Selection::Project(id)) => Some(*id),
            _ => None,
        };
        if ui.add_enabled(project.is_some(), egui::Button::new(t!("pipe-catalog-export"))).clicked()
            && let Some(id) = project
        {
            export_file(state, d, id);
        }
        let delete = ui
            .add_enabled(project.is_some(), egui::Button::new(t!("pipe-catalog-delete")))
            .on_hover_text(t!("pipe-catalog-delete-tip"));
        if delete.clicked()
            && let Some(id) = project
            && run(state, &mut d.error, cmd::PipeSeriesDelete { series: Ref::Id(id.0), detach: true }).is_some()
        {
            d.selected = None;
        }
    });
}

fn import_file(state: &mut AppState, d: &mut PipeCatalogDialog) {
    let dialog = rfd::FileDialog::new().add_filter(t!("file-filter-pipe-series"), &["json"]);
    let Some(path) = dialog.pick_file() else { return };
    let command = cmd::PipeSeriesImport { path: Some(path), on_clash: cmd::SeriesClash::Rename, ..Default::default() };
    if let Some(out) = run(state, &mut d.error, command)
        && let Some(id) = out["series"].as_u64()
    {
        d.selected = Some(Selection::Project(PipeSeriesId(id)));
    }
}

fn export_file(state: &mut AppState, d: &mut PipeCatalogDialog, id: PipeSeriesId) {
    let code = d.cache.project.iter().find(|r| r.selection == Selection::Project(id)).map(|r| r.code.clone());
    let dialog = rfd::FileDialog::new()
        .add_filter(t!("file-filter-pipe-series"), &["json"])
        .set_file_name(format!("{}.json", code.unwrap_or_else(|| "series".into()).to_lowercase()));
    let Some(path) = dialog.save_file() else { return };
    if run(state, &mut d.error, cmd::PipeSeriesExport { series: Ref::Id(id.0), path: Some(path.clone()) }).is_some() {
        state.message = t!("msg-exported", "path" => path.display());
    }
}

// ---------------------------------------------------------------- the selected series

/// A length of the file form (millimeters) as shown: millimeters, or inches
/// in imperial projects.
fn dim(v: &Value) -> String {
    match v.as_f64() {
        Some(mm) if cc_views::format::imperial() => format!("{:.3}\"", mm / 25.4),
        Some(mm) => format!("{}", (mm * 100.0).round() / 100.0),
        None => "—".into(),
    }
}

fn unit() -> &'static str {
    cc_views::format::unit_symbol(if cc_views::format::imperial() { "in" } else { "mm" })
}

/// A field for a stock length (the file form, millimeters), in the project's
/// units: the meters typed (0 when emptied), once Enter is pressed or the
/// field loses the focus.
fn stock_field(ui: &mut Ui, salt: &str, value: &Value, hint: &str) -> Option<f64> {
    let shown = value.as_f64().map_or_else(String::new, |mm| cc_views::format::length(mm / 1000.0));
    let mut text = shown.clone();
    let r = table::live_text(ui, ("pipe-stock", salt), &mut text, |ui, t| {
        ui.add(egui::TextEdit::singleline(t).desired_width(70.0).hint_text(hint))
    });
    r.widget_info(|| {
        let mut info = egui::WidgetInfo::text_edit(true, &shown, &text, hint);
        info.label = Some(format!("{} {salt}", t!("takeoff-stock")).trim_end().to_string());
        info
    });
    if !r.lost_focus() || text.trim() == shown {
        return None;
    }
    if text.trim().is_empty() { Some(0.0) } else { cc_views::format::parse_length(&text) }
}

/// What the pipes of a project series are bought in: the stock length and
/// the waste (issue #696).
fn stock(ui: &mut Ui, state: &mut AppState, d: &mut PipeCatalogDialog, id: PipeSeriesId, detail: &Value) {
    let mut set =
        PipeSeriesSet { series: Ref::Id(id.0), stock_length: None, sizes: Default::default(), waste_percent: None };
    ui.horizontal(|ui| {
        ui.label(t!("takeoff-stock")).on_hover_text(t!("takeoff-stock-hint"));
        set.stock_length = stock_field(ui, "", &detail["stock"], "—");
        ui.add_space(12.0);
        ui.label(t!("takeoff-waste"));
        let mut waste = detail["waste"].as_f64().unwrap_or(0.0);
        let drag = egui::DragValue::new(&mut waste).range(0.0..=100.0).speed(0.5).suffix(" %");
        if ui.add(drag.update_while_editing(false)).changed() {
            set.waste_percent = Some(waste);
        }
    });
    if set.waste_percent.is_some() {
        // A drag is one undo step.
        let key = crate::properties::key((id, "pipe-waste"));
        if let Err(e) = state.session.run_merged(key, set) {
            d.error = Some(e.message);
        }
    } else if set.stock_length.is_some() {
        run(state, &mut d.error, set);
    }
}

/// The adapters from series `id` to other ones (`pipe_transition_set`,
/// `pipe_transition_delete`).
fn transitions(ui: &mut Ui, state: &mut AppState, d: &mut PipeCatalogDialog, id: PipeSeriesId) {
    let Some(series) = state.project().pipe_series_by_id(id) else { return };
    let own = series.code.clone();
    let listed: Vec<(String, String)> = series.transitions.iter().map(|x| (x.to.clone(), x.name.clone())).collect();
    let rows = || d.cache.project.iter().chain(&d.cache.built_in);
    let name_of = |code: &str| rows().find(|r| r.code == code).map_or_else(|| code.to_string(), |r| r.name.clone());
    let mut options: Vec<(String, String)> = Vec::new();
    for r in rows() {
        let used = r.code == own || listed.iter().any(|(to, _)| *to == r.code);
        if !used && !options.iter().any(|(code, _)| *code == r.code) {
            options.push((r.code.clone(), r.name.clone()));
        }
    }
    let names: Vec<String> = listed.iter().map(|(to, _)| name_of(to)).collect();
    if !options.iter().any(|(code, _)| *code == d.transition.0) {
        d.transition.0.clear();
    }
    let chosen = options.iter().find(|(code, _)| *code == d.transition.0).map_or("—", |(_, name)| name.as_str());
    let (mut remove, mut add) = (None, false);
    let title = format!("{} ({})", t!("pipe-transitions"), listed.len());
    table::section_closed(ui, "pipe-catalog-transitions", title, |ui| {
        ui.add(egui::Label::new(theme::muted(t!("pipe-transitions-hint"))).wrap());
        for ((to, adapter), name) in listed.iter().zip(&names) {
            ui.horizontal(|ui| {
                let label = format!("{} {name}", t!("action-remove"));
                let r = ui.button("×").on_hover_text(&label);
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
                if r.clicked() {
                    remove = Some(to.clone());
                }
                let text = if adapter.is_empty() { name.clone() } else { format!("{name} · {adapter}") };
                ui.add(egui::Label::new(text).truncate());
            });
        }
        egui::Grid::new("pipe-transition-new").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
            ui.label(t!("pipe-transition-to"));
            egui::ComboBox::from_id_salt("pipe-transition-to").width(300.0).truncate().selected_text(chosen).show_ui(
                ui,
                |ui| {
                    for (code, name) in &options {
                        ui.selectable_value(&mut d.transition.0, code.clone(), name);
                    }
                },
            );
            ui.end_row();
            let label = ui.label(t!("pipe-transition-name"));
            ui.add(egui::TextEdit::singleline(&mut d.transition.1).desired_width(300.0)).labelled_by(label.id);
            ui.end_row();
        });
        table::button_row(ui, |ui| {
            let button = egui::Button::new(t!("pipe-transition-add"));
            add = ui.add_enabled(!d.transition.0.is_empty(), button).clicked();
        });
    });
    let series = Ref::Id(id.0);
    if let Some(to) = remove {
        run(state, &mut d.error, PipeTransitionDelete { series, to: Ref::Name(to) });
    } else if add {
        let (to, name) = d.transition.clone();
        let name = Some(name.trim().to_string()).filter(|n| !n.is_empty());
        let command = PipeTransitionSet { series, to: Ref::Name(to), name, length: None, sizes: Vec::new() };
        if run(state, &mut d.error, command).is_some() {
            d.transition = Default::default();
        }
    }
}

/// The pipe types of the project that are sizes of series `id`: size label → type id.
fn types_of(project: &Project, id: PipeSeriesId) -> Vec<(String, ElementTypeId)> {
    project
        .types
        .values()
        .filter_map(|t| match &t.data {
            TypeData::Pipe { series: Some(s), size, .. } if *s == id => Some((size.clone(), t.id)),
            _ => None,
        })
        .collect()
}

fn details(ui: &mut Ui, state: &mut AppState, d: &mut PipeCatalogDialog) {
    let Some((selection, detail)) = d.cache.detail.clone() else {
        ui.label(theme::muted(t!("pipe-catalog-empty")));
        return;
    };
    let name = detail["name"].as_str().unwrap_or_default();
    ui.label(RichText::new(name).strong().size(15.0));
    let facts: Vec<String> = [
        detail["standard"].as_str().map(str::to_string),
        detail["material"].as_str().map(str::to_string),
        detail["pressure"].as_str().map(str::to_string),
        detail["use"].as_str().map(use_label),
        detail["code"].as_str().map(str::to_string),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .collect();
    ui.label(theme::muted(facts.join(" · ")));
    ui.add_space(4.0);
    let typed: Vec<(String, ElementTypeId)> = match &selection {
        Selection::Project(id) => types_of(state.project(), *id),
        Selection::BuiltIn(_) => Vec::new(),
    };
    let pipes: Vec<Value> = detail["pipes"].as_array().cloned().unwrap_or_default();
    let project_series = match &selection {
        Selection::Project(id) => Some(*id),
        Selection::BuiltIn(_) => None,
    };
    if let Some(id) = project_series {
        stock(ui, state, d, id, &detail);
        ui.add_space(4.0);
    }
    let series_stock = detail["stock"].as_f64().map_or("—".to_string(), |mm| cc_views::format::length(mm / 1000.0));
    let mut own_stock = None;
    table::section(ui, "pipe-catalog-sizes", t!("pipe-catalog-sizes"), |ui| {
        egui::ScrollArea::vertical().id_salt("pipe-catalog-sizes-rows").max_height(220.0).show(ui, |ui| {
            egui::Grid::new("pipe-catalog-sizes-grid").num_columns(7).striped(true).spacing([14.0, 3.0]).show(
                ui,
                |ui| {
                    let u = unit();
                    for h in [
                        String::new(),
                        t!("col-pipe-size"),
                        format!("de ({u})"),
                        format!("e ({u})"),
                        format!("di ({u})"),
                        t!("pipe-catalog-type"),
                        if project_series.is_some() { t!("takeoff-stock") } else { String::new() },
                    ] {
                        ui.label(theme::muted(h));
                    }
                    ui.end_row();
                    for p in &pipes {
                        let size = p["size"].as_str().unwrap_or_default().to_string();
                        let has_type = typed.iter().any(|(s, _)| *s == size);
                        let mut on = d.picked.contains(&size);
                        let r = ui.add_enabled(!has_type, egui::Checkbox::without_text(&mut on));
                        if r.changed() {
                            if on {
                                d.picked.insert(size.clone());
                            } else {
                                d.picked.remove(&size);
                            }
                        }
                        ui.label(&size);
                        ui.label(dim(&p["de"]));
                        ui.label(dim(&p["e"]));
                        ui.label(dim(&p["di"]));
                        ui.label(if has_type { "✔" } else { "" });
                        if project_series.is_some()
                            && let Some(v) = stock_field(ui, &size, &p["stock"], &series_stock)
                        {
                            own_stock = Some((size.clone(), v));
                        }
                        ui.end_row();
                    }
                },
            );
        });
        table::button_row(ui, |ui| {
            let loaded = matches!(selection, Selection::Project(_));
            if !loaded && ui.button(t!("pipe-catalog-load")).clicked() {
                load(state, d, &selection, None);
            }
            let create = ui
                .add_enabled(!d.picked.is_empty(), egui::Button::new(t!("pipe-catalog-create-types")))
                .on_disabled_hover_text(t!("pipe-catalog-pick-sizes"));
            if create.clicked() {
                let sizes: Vec<String> = d.picked.iter().cloned().collect();
                load(state, d, &selection, Some(sizes));
            }
        });
    });
    if let (Some(id), Some(own)) = (project_series, own_stock) {
        let sizes = [own].into();
        let series = Ref::Id(id.0);
        let command = PipeSeriesSet { series, stock_length: None, sizes, waste_percent: None };
        run(state, &mut d.error, command);
    }
    if let Some(e) = &d.error {
        ui.label(RichText::new(e).color(PALETTE.danger));
    }
    ui.add_space(4.0);
    let fittings: Vec<Value> = detail["fittings"].as_array().cloned().unwrap_or_default();
    let title = format!("{} ({})", t!("pipe-catalog-fittings"), fittings.len());
    table::section_closed(ui, "pipe-catalog-fittings", title, |ui| {
        egui::ScrollArea::vertical().id_salt("pipe-catalog-fitting-rows").max_height(220.0).show(ui, |ui| {
            egui::Grid::new("pipe-catalog-fittings-grid").num_columns(6).striped(true).spacing([14.0, 3.0]).show(
                ui,
                |ui| {
                    let u = unit();
                    for h in [
                        t!("col-fitting"),
                        t!("col-pipe-size"),
                        format!("{} ({u})", t!("pipe-catalog-socket")),
                        format!("z ({u})"),
                        format!("z2 ({u})"),
                        format!("{} ({u})", t!("pipe-catalog-body")),
                    ] {
                        ui.label(theme::muted(h));
                    }
                    ui.end_row();
                    for f in &fittings {
                        let kind = tr(&format!("fitting-{}", f["kind"].as_str().unwrap_or_default()));
                        let angle = f["angle"].as_f64().map_or(String::new(), |a| format!(" {a}°"));
                        let size = f["size"].as_str().unwrap_or_default();
                        let sizes = match f["size2"].as_str() {
                            Some(s2) if s2 != size => format!("{size} × {s2}"),
                            _ => size.to_string(),
                        };
                        let derived = f["derived"].as_str().filter(|s| !s.is_empty());
                        let r = ui.label(format!("{kind}{angle}"));
                        if let Some(text) = derived {
                            r.on_hover_text(text);
                        }
                        ui.label(sizes);
                        ui.label(dim(&f["socket"]));
                        ui.label(dim(&f["z"]));
                        ui.label(dim(&f["z2"]));
                        ui.label(dim(&f["od"]));
                        ui.end_row();
                    }
                },
            );
        });
    });
    if let Some(id) = project_series {
        supports(ui, state, d, id);
        transitions(ui, state, d, id);
    }
}

/// How far apart the supports of each size of series `id` stand
/// (`pipe_series_supports_set`): its table, or for the sizes without a row
/// the indicative distances, in gray, which editing turns into one.
fn supports(ui: &mut Ui, state: &mut AppState, d: &mut PipeCatalogDialog, id: PipeSeriesId) {
    use cc_core::pipe_support::{COLD, HOT, MAX_SPACING, MIN_SPACING, default_spacing};
    use cc_engine::commands::pipe_supports::{PipeSeriesSupportsSet, SupportSpacing};
    let Some(series) = state.project().pipe_series_by_id(id) else { return };
    let mut rows: Vec<SupportSpacing> = Vec::new();
    // Each row with whether the series has it.
    let mut own: Vec<bool> = Vec::new();
    for size in &series.pipes {
        let first = rows.len();
        for r in series.supports.iter().filter(|r| r.size == size.size) {
            let (horizontal, vertical, temperature) = (r.horizontal, r.vertical, r.temperature);
            rows.push(SupportSpacing { size: size.size.clone(), horizontal, vertical, temperature });
            own.push(true);
        }
        if rows.len() == first {
            let hot = series.material == cc_core::PipeMaterial::Cpvc;
            let drain = series.use_ == cc_core::PipeUse::Drain;
            let s = default_spacing(series.material, drain, size.de, if hot { HOT } else { COLD });
            let (horizontal, vertical) = (s.horizontal, s.vertical);
            rows.push(SupportSpacing { size: size.size.clone(), horizontal, vertical, temperature: None });
            own.push(false);
        }
    }
    let (mut changed, mut reset, mut done) = (None, false, false);
    table::section_closed(ui, "pipe-catalog-supports", t!("pipe-supports-title"), |ui| {
        ui.add(egui::Label::new(theme::muted(t!("pipe-supports-hint"))).wrap());
        egui::Grid::new("pipe-supports-grid").num_columns(4).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
            for h in [t!("col-pipe-size"), t!("pipe-supports-horizontal"), t!("pipe-supports-vertical")] {
                ui.label(theme::muted(h));
            }
            ui.end_row();
            for (i, r) in rows.iter_mut().enumerate() {
                let up_to = r.temperature.map_or_else(String::new, |t| format!(" ≤ {t} °C"));
                ui.label(format!("{}{up_to}", r.size));
                let given = own.get(i).copied().unwrap_or(false);
                ui.scope(|ui| {
                    if !given {
                        ui.visuals_mut().override_text_color = Some(theme::PALETTE.text_muted);
                    }
                    let mut field = |ui: &mut Ui, v: &mut f64| {
                        let drag = crate::properties::length_drag(v).speed(0.01).range(MIN_SPACING..=MAX_SPACING);
                        let response = ui.add(drag.update_while_editing(false));
                        if response.changed() {
                            changed = Some(i);
                        }
                        done |= response.drag_stopped() || response.lost_focus();
                    };
                    field(ui, &mut r.horizontal);
                    field(ui, &mut r.vertical);
                });
                ui.end_row();
            }
        });
        table::button_row(ui, |ui| {
            let button = egui::Button::new(t!("pipe-supports-reset"));
            reset = ui.add_enabled(own.contains(&true), button).clicked();
        });
    });
    let series = Ref::Id(id.0);
    if reset {
        run(state, &mut d.error, PipeSeriesSupportsSet { series, rows: Vec::new() });
    } else if let Some(i) = changed {
        let mut keep = own.into_iter().enumerate().map(|(k, given)| given || k == i);
        rows.retain(|_| keep.next().unwrap_or(false));
        // A drag is one undo step.
        let key = crate::properties::key((id, "pipe-supports", i));
        if let Err(e) = state.session.run_merged(key, PipeSeriesSupportsSet { series, rows }) {
            d.error = Some(e.message);
        }
    }
    if done {
        state.session.doc.break_merge();
    }
}

/// Load the selected built-in series (and make types of `sizes`), or make
/// types of `sizes` of a project series.
fn load(state: &mut AppState, d: &mut PipeCatalogDialog, selection: &Selection, sizes: Option<Vec<String>>) {
    match selection {
        Selection::BuiltIn(code) => {
            let command = cmd::PipeSeriesImport { code: Some(code.clone()), sizes, ..Default::default() };
            if let Some(out) = run(state, &mut d.error, command)
                && let Some(id) = out["series"].as_u64()
            {
                d.selected = Some(Selection::Project(PipeSeriesId(id)));
            }
        }
        Selection::Project(id) => {
            for size in sizes.unwrap_or_default() {
                let command = cmd::PipeTypeCreate { series: Ref::Id(id.0), size, name: None, material: None };
                if run(state, &mut d.error, command).is_none() {
                    break;
                }
            }
        }
    }
    d.picked.clear();
}

// ---------------------------------------------------------------- the pipe tool

/// A type of the tool's list: id and name.
type TypeItem = (ElementTypeId, String);
/// A group of the tool's list: the series' name (None for the free types) and its types.
type TypeGroup = (Option<String>, Vec<TypeItem>);

/// The pipe types of `types` grouped by their series, in the series' order
/// (by name), each group headed by the series' name; free types last, with
/// no heading.
pub fn grouped_types(project: &Project, types: Vec<TypeItem>) -> Vec<TypeGroup> {
    let mut groups: Vec<TypeGroup> = Vec::new();
    let mut free = Vec::new();
    for (id, name) in types {
        let series = project.element_type(id).and_then(|t| project.pipe_row(&t.data)).map(|(s, row)| (s, row.de));
        match series {
            Some((s, _)) => match groups.iter_mut().find(|(g, _)| g.as_deref() == Some(s.name.as_str())) {
                Some((_, list)) => list.push((id, name)),
                None => groups.push((Some(s.name.clone()), vec![(id, name)])),
            },
            None => free.push((id, name)),
        }
    }
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    // Sizes from the smallest up within a series.
    let de = |id: ElementTypeId| {
        project.element_type(id).and_then(|t| project.pipe_row(&t.data)).map_or(0.0, |(_, row)| row.de)
    };
    for (_, list) in &mut groups {
        list.sort_by(|a, b| de(a.0).total_cmp(&de(b.0)));
    }
    if !free.is_empty() {
        groups.push((None, free));
    }
    groups
}

/// What the status bar says of the fittings at the ends of pipe `id`: the
/// catalog ones by name, and the first one the series does not sell with
/// the reason (None when the pipe meets no catalog fitting).
pub fn fittings_message(state: &mut AppState, id: ElementId) -> Option<(String, bool)> {
    use cc_geom::fitting_catalog::MatchStatus;
    let fittings: Vec<cc_geom::mep_net::Fitting> =
        state.session.geometry().mep.fittings.iter().filter(|f| f.branch_runs.contains(&id)).cloned().collect();
    let project = state.project();
    let mut names = Vec::new();
    let mut missing = None;
    for f in &fittings {
        let Some(m) = &f.catalog else { continue };
        let Some(series) = project.pipe_series.get(&m.series) else { continue };
        match m.status {
            MatchStatus::Missing(reason) if missing.is_none() => {
                missing = Some(format!("{}: {}", tr(f.kind.key()), tr(reason.key())));
            }
            MatchStatus::Missing(_) => {}
            _ => {
                for piece in &m.pieces {
                    if let Some(info) = piece.part.info(series, tr) {
                        names.push(info.name);
                    }
                }
            }
        }
    }
    if let Some(m) = missing {
        return Some((t!("pipe-fitting-missing", "fitting" => m), true));
    }
    (!names.is_empty()).then(|| (t!("pipe-fittings-placed", "names" => names.join(", ")), false))
}

/// Name in the status bar the fittings pipe `id` meets (a missing one first, as a warning).
pub fn report_fittings(state: &mut AppState, id: ElementId) {
    if let Some((text, _warning)) = fittings_message(state, id) {
        state.message = text;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_pipe_types_group_by_series_from_the_smallest() {
        let project = cc_engine::new_project_with(cc_core::MeasurementSystem::Metric);
        let types: Vec<(ElementTypeId, String)> =
            project.types_of(cc_core::Category::Pipe).map(|t| (t.id, t.name.clone())).collect();
        let groups = grouped_types(&project, types.clone());
        assert_eq!(groups.iter().map(|g| g.1.len()).sum::<usize>(), types.len());
        assert!(groups.len() >= 2, "{groups:?}");
        for (series, list) in &groups {
            assert!(series.is_some(), "the template's types are all sizes of series");
            let de: Vec<f64> =
                list.iter().filter_map(|(id, _)| project.element_type(*id).and_then(|t| t.diameter())).collect();
            assert!(de.windows(2).all(|w| w[0] <= w[1]), "{de:?}");
        }
    }
}
