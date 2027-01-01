//! Area plans in the application: the Area Plan command, the Area Boundary
//! and Area tools (they work in the scheme of the active area plan), and the
//! properties of areas and their lines. Every change goes through the
//! engine's commands (see `cc_engine::commands::areas`).

use crate::paint::{PREVIEW, Xf};
use crate::properties::{field_label, key};
use crate::state::AppState;
use crate::t;
use crate::table::{readonly_row, row, section};
use crate::tools::run_create;
use cc_core::area::{Area, AreaBoundary};
use cc_core::{AreaSchemeId, ElementId, ElementKind, LevelId, ScheduleField, ViewId};
use cc_engine::Ref;
use cc_engine::commands::areas as cmd;
use cc_views::format;
use egui::{Painter, Pos2, Response, Stroke, Ui};
use glam::DVec2;

/// The scheme of the active view, when it is an area plan.
pub fn active_scheme(state: &AppState) -> Option<AreaSchemeId> {
    let view = state.active_view?;
    state.project().view(view)?.kind.area_scheme()
}

/// Make an area plan of the active plan's level (or the lowest level) in
/// the first scheme (the default ones when the project has none) and open it.
pub fn create_plan(state: &mut AppState) {
    let level = state.active_level().map(|l| Ref::Id(l.0));
    let command = cmd::AreaPlanCreate { level, ..Default::default() };
    if let Some(out) = crate::actions::run_command(state, command)
        && let Some(view) = out["id"].as_u64()
    {
        state.open_view(cc_core::ViewId(view));
    }
}

/// Two clicks per line, chained: area boundary lines of the active area plan's scheme.
pub fn boundary_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf) {
    let Some(scheme) = active_scheme(state) else {
        if resp.clicked() {
            state.message = t!("why-area-plan");
        }
        return;
    };
    let Some((a, b)) = crate::tools::chained_segment(ui, resp, painter, state, level, xf) else { return };
    let command = cmd::AreaBoundaryCreate {
        start: a.to_array(),
        end: b.to_array(),
        scheme: Ref::Id(scheme.0),
        level: Some(Ref::Id(level.0)),
    };
    run_create(state, command);
}

/// A click inside the lines of the active area plan's scheme places an area.
pub fn area_tool(resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf) {
    let Some(scheme) = active_scheme(state) else {
        if resp.clicked() {
            state.message = t!("why-area-plan");
        }
        return;
    };
    let Some(p) = resp.hover_pos().map(|p| xf.to_world(p)) else { return };
    let boundary = cc_geom::ModelGeometry::area_at(state.project(), level, scheme, p);
    if let Some(b) = &boundary {
        let pts: Vec<Pos2> = b.iter().map(|q| xf.to_screen(*q)).collect();
        crate::paint::fill_polygon(painter, pts.clone(), PREVIEW.gamma_multiply(0.18));
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.5, PREVIEW)));
    }
    if resp.clicked() {
        if boundary.is_none() {
            state.message = t!("msg-area-not-enclosed");
            return;
        }
        let command = cmd::AreaCreate {
            point: p.to_array(),
            scheme: Ref::Id(scheme.0),
            level: Some(Ref::Id(level.0)),
            name: None,
            number: None,
        };
        run_create(state, command);
    }
}

/// The scheme's name, or nothing when it is gone.
fn scheme_name(state: &AppState, scheme: AreaSchemeId) -> String {
    state.project().area_scheme(scheme).map(|s| s.name.clone()).unwrap_or_default()
}

/// The corners of the area legend of `drawing` when `w` is on it.
pub fn legend_at(drawing: &cc_views::Drawing2D, w: DVec2) -> Option<(DVec2, DVec2)> {
    drawing.area_legend.filter(|(lo, hi)| w.cmpge(*lo).all() && w.cmple(*hi).all())
}

/// Put the legend's top left corner at `at`, or back beside the areas.
pub fn place_legend(state: &mut AppState, view: ViewId, at: Option<DVec2>) {
    let at = Some(at.map(|p| p.to_array()));
    crate::actions::run_command(state, cmd::AreaLegendSet { view: Ref::Id(view.0), at, ..Default::default() });
}

/// Show or hide the legend; whether it was done.
fn show_legend(state: &mut AppState, view: ViewId, show: bool) -> bool {
    let command = cmd::AreaLegendSet { view: Ref::Id(view.0), show: Some(show), ..Default::default() };
    crate::actions::run_command(state, command).is_some()
}

/// The context menu of the legend a right click picked
/// (`Interaction::legend_menu`), on the canvas's response.
pub fn legend_menu(resp: &Response, state: &mut AppState) {
    let Some(view) = state.interaction.legend_menu else { return };
    let placed = state.project().view(view).is_some_and(|v| v.area_legend.at.is_some());
    let (mut hide, mut reset) = (false, false);
    let open = resp.context_menu(|ui| {
        if ui.button(t!("menu-hide-legend")).clicked() {
            hide = true;
            ui.close();
        }
        if ui.add_enabled(placed, egui::Button::new(t!("area-legend-beside"))).clicked() {
            reset = true;
            ui.close();
        }
    });
    if open.is_none() && !resp.secondary_clicked() {
        state.interaction.legend_menu = None;
    }
    if hide && show_legend(state, view, false) {
        state.message = t!("msg-area-legend-hidden");
    }
    if reset {
        place_legend(state, view, None);
    }
}

/// The rows of an area plan's properties about its legend: shown or not,
/// its title, and the button that puts a moved one back beside the areas.
pub fn legend_rows(ui: &mut Ui, state: &mut AppState, id: ViewId) {
    let Some(view) = state.project().view(id).filter(|v| v.kind.area_scheme().is_some()) else { return };
    let legend = view.area_legend.clone();
    let mut show = legend.show;
    if row(ui, &t!("prop-area-legend"), |ui| crate::table::checkbox(ui, &mut show)).changed() {
        show_legend(state, id, show);
    }
    if !legend.show {
        return;
    }
    let title = row(ui, &t!("prop-area-legend-title"), |ui| {
        let width = ui.available_width();
        crate::table::commit_text(ui, ("area-legend-title", id.0), &legend.title, width, "")
    });
    if title.is_some() {
        let command = cmd::AreaLegendSet { view: Ref::Id(id.0), title, ..Default::default() };
        crate::actions::run_command(state, command);
    }
    if legend.at.is_some() {
        row(ui, "", |ui| {
            if ui.button(t!("area-legend-beside")).clicked() {
                place_legend(state, id, None);
            }
        });
    }
}

/// An area boundary line: its scheme and length.
pub fn boundary_props(ui: &mut Ui, state: &mut AppState, l: &AreaBoundary) {
    section(ui, "dimensions", t!("section-dimensions"), |ui| {
        readonly_row(ui, &t!("col-area-scheme"), scheme_name(state, l.scheme));
        readonly_row(ui, &t!("prop-length"), format::length(l.length()));
    });
}

/// An area: its number and name (edited), scheme, area and perimeter.
pub fn area_props(ui: &mut Ui, state: &mut AppState, id: ElementId, a: &Area) {
    section(ui, "identity-area", t!("section-identity"), |ui| {
        for (label, field, value) in
            [(t!("col-number"), "number", a.number.clone()), (t!("col-name"), "name", a.name.clone())]
        {
            let mut text = value;
            let r = row(ui, &label, |ui| {
                crate::table::live_text(ui, ("area-text", id.0, field), &mut text, |ui, t| ui.text_edit_singleline(t))
            });
            if r.changed() {
                crate::engine_edit::element(state, id, Some(key((id, field))), |e| {
                    if let ElementKind::Area(a) = &mut e.kind {
                        if field == "number" {
                            a.number = text;
                        } else {
                            a.name = text;
                        }
                    }
                });
            }
            if r.lost_focus() {
                state.session.doc.break_merge();
            }
        }
        readonly_row(ui, &t!("col-area-scheme"), scheme_name(state, a.scheme));
    });
    section(ui, "dimensions", t!("section-dimensions"), |ui| match state.session.geom().areas.get(&id).cloned() {
        Some(boundary) => {
            readonly_row(ui, &field_label(ScheduleField::Area), format::area(cc_geom::polygon::area(&boundary)));
            readonly_row(
                ui,
                &field_label(ScheduleField::Perimeter),
                format::length(cc_geom::polygon::perimeter(&boundary)),
            );
        }
        None => readonly_row(ui, &field_label(ScheduleField::Area), t!("area-not-enclosed")),
    });
}

/// A scheme text being typed, sent when its field loses focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Draft {
    Name(AreaSchemeId),
    Description(AreaSchemeId),
}

/// The open Area Schemes dialog: its schemes, the one picked and the
/// texts being typed. OK keeps its changes, Cancel undoes them.
pub struct SchemesDialog {
    selected: Option<AreaSchemeId>,
    drafts: std::collections::BTreeMap<Draft, String>,
    edits: crate::graphics_dialog::Edits,
}

pub fn open_schemes(state: &mut AppState) {
    let selected = state.project().area_schemes.first().map(|s| s.id);
    let edits = crate::graphics_dialog::Edits::begin(state);
    state.dialogs.area_schemes = Some(SchemesDialog { selected, drafts: Default::default(), edits });
}

/// A text field that keeps a draft while focused; the text to send when
/// it loses focus changed.
fn draft_field(
    ui: &mut Ui,
    drafts: &mut std::collections::BTreeMap<Draft, String>,
    which: Draft,
    current: &str,
    width: f32,
) -> Option<String> {
    let mut text = drafts.get(&which).cloned().unwrap_or_else(|| current.to_string());
    crate::settings::framed(ui);
    let r = ui.add(crate::settings::text_edit(&mut text, width));
    if r.changed() {
        drafts.insert(which, text);
    }
    if r.lost_focus() {
        return drafts.remove(&which).filter(|t| t.trim() != current.trim() && !t.trim().is_empty());
    }
    None
}

pub fn show_schemes(ctx: &egui::Context, state: &mut AppState) {
    use crate::graphics_dialog::run;
    use crate::settings;
    use crate::theme::PALETTE;
    let Some(d) = state.dialogs.area_schemes.as_mut() else { return };
    let mut selected = d.selected;
    let mut drafts = std::mem::take(&mut d.drafts);
    let schemes = state.project().area_schemes.clone();
    selected = selected.filter(|id| schemes.iter().any(|s| s.id == *id));
    // Areas, lines and plans of each scheme.
    let counts: Vec<[usize; 3]> = {
        let p = state.project();
        schemes
            .iter()
            .map(|s| {
                let of = |c| p.elements_of(c).filter(|e| cc_core::Project::scheme_of(e) == Some(s.id)).count();
                let plans = p.views.values().filter(|v| v.kind.area_scheme() == Some(s.id)).count();
                [of(cc_core::Category::Area), of(cc_core::Category::AreaBoundary), plans]
            })
            .collect()
    };
    let mut ok = 0;
    let response = crate::dialog::Dialog::new("area-schemes", t!("dlg-area-schemes")).width(760.0).show(
        ctx,
        |ui| {
            ui.label(egui::RichText::new(t!("as-hint")).size(12.0).color(PALETTE.text_muted));
            ui.add_space(10.0);
            settings::list_title(ui, &t!("dlg-area-schemes"), Some(schemes.len()), |ui| {
                if settings::button(ui, true, &t!("as-add")).clicked() {
                    let names: Vec<String> = schemes.iter().map(|s| s.name.to_lowercase()).collect();
                    let name = (1..1000)
                        .map(|n| t!("as-default-name", "n" => n))
                        .find(|n| !names.contains(&n.to_lowercase()))
                        .unwrap_or_default();
                    let command = cmd::AreaSchemeCreate { name, description: String::new() };
                    if let Some(out) = crate::actions::run_command(state, command) {
                        selected = out["id"].as_u64().map(AreaSchemeId);
                    }
                }
            });
            let widths = [180.0, 290.0, 64.0, 64.0, 64.0];
            settings::card(ui, |ui| {
                let names = [t!("prop-name"), t!("ph-description"), t!("tool-area"), t!("as-lines"), t!("as-plans")];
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
                let count = schemes.len();
                for (i, s) in schemes.iter().enumerate() {
                    let on = selected == Some(s.id);
                    let (_, row) = settings::card_row(ui, s.id.0, 40.0, on, i + 1 == count, |ui| {
                        settings::cell(ui, widths[0], |ui| {
                            if let Some(name) = draft_field(ui, &mut drafts, Draft::Name(s.id), &s.name, widths[0]) {
                                let command =
                                    cmd::AreaSchemeSet { scheme: Ref::Id(s.id.0), name: Some(name), description: None };
                                run(state, None, command);
                            }
                        });
                        settings::cell(ui, widths[1], |ui| {
                            let current = &s.description;
                            if let Some(text) =
                                draft_field(ui, &mut drafts, Draft::Description(s.id), current, widths[1])
                            {
                                let command =
                                    cmd::AreaSchemeSet { scheme: Ref::Id(s.id.0), name: None, description: Some(text) };
                                run(state, None, command);
                            }
                        });
                        for (k, n) in counts.get(i).copied().unwrap_or_default().into_iter().enumerate() {
                            settings::cell(ui, widths[k + 2], |ui| {
                                let color = if n > 0 { PALETTE.text } else { PALETTE.text_faint };
                                settings::badge(ui, &n.to_string(), color);
                            });
                        }
                    });
                    if row.clicked() {
                        selected = Some(s.id);
                    }
                }
            });
            // Deleting a scheme takes its areas, lines and plans.
            let Some(s) = selected.and_then(|id| schemes.iter().find(|s| s.id == id)) else { return };
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(t!("as-delete-note")).size(12.0).color(PALETTE.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = t!("as-delete", "name" => s.name.clone());
                    if crate::dialog::styled_button(ui, &label, crate::dialog::Style::Danger).clicked()
                        && run(state, None, cmd::AreaSchemeDelete { scheme: Ref::Id(s.id.0) })
                    {
                        selected = None;
                    }
                });
            });
        },
        |f| {
            ok = f.primary(t!("action-ok"));
            f.secondary(t!("action-cancel"));
        },
    );
    if let Some(d) = state.dialogs.area_schemes.as_mut() {
        (d.selected, d.drafts) = (selected, drafts);
    }
    let close = match response.clicked {
        Some(i) => Some(i == ok),
        None if response.dismissed => Some(false),
        None => None,
    };
    if let Some(keep) = close
        && let Some(d) = state.dialogs.area_schemes.take()
    {
        d.edits.finish(state, keep);
    }
}
