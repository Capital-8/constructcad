//! The Pipe Hydraulics window (*Systems*, issue #689): the places of the
//! selected pipe's network with what each takes, the pressures and limits
//! asked for, and the flow, speed, loss and pressure the engine works out
//! (`pipe_hydraulics`), with the pipe sizes it suggests
//! (`pipe_hydraulics_apply`). What is typed is kept while the app runs.

use crate::dialog::Dialog;
use crate::icons::Icon;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::{Category, ElementId};
use cc_engine::commands::hydraulics as cmd;
use egui::{Context, DragValue, RichText, Ui};
use serde_json::Value;

/// A place water can come in or go out at.
#[derive(Clone, PartialEq)]
struct Place {
    element: Option<u64>,
    /// The component's name, or that it is an open end.
    name: String,
    point: [f64; 3],
    /// What it takes, m³/h.
    flow: f64,
}

impl Place {
    fn same(&self, other: &Place) -> bool {
        self.element == other.element && (self.element.is_some() || self.point == other.point)
    }

    /// Where it is, as the engine takes it.
    fn at(&self) -> (Option<[f64; 2]>, Option<f64>) {
        match self.element {
            Some(_) => (None, None),
            None => (Some([self.point[0], self.point[1]]), Some(self.point[2])),
        }
    }
}

/// What the window asks the engine.
#[derive(Clone, PartialEq)]
pub struct Inputs {
    places: Vec<Place>,
    source: usize,
    /// The pipes selected when the window opened, and whether emitters run along them.
    pipes: Vec<u64>,
    drip: bool,
    spacing: f64,
    /// Each emitter's flow, l/h.
    emitter: f64,
    /// The source's pressure is given (else it is worked out).
    given: bool,
    source_pressure: f64,
    outlet_pressure: f64,
    max_speed: f64,
    darcy: bool,
    fittings: bool,
    downsize: bool,
}

/// What the engine answered: the network, and the sizes it suggests.
struct Answer {
    result: Value,
    changes: Vec<Value>,
}

/// The open Pipe Hydraulics window.
pub struct HydraulicsDialog {
    inputs: Inputs,
    /// The answer for these inputs and this document revision.
    answer: Option<(Inputs, u64, Result<Answer, String>)>,
}

/// The pipe or connected component the window opens on: of the selection, else any pipe.
fn start(state: &mut AppState) -> Option<(u64, Vec<Value>)> {
    let p = state.project();
    let pipe = |id: &&ElementId| p.element(**id).is_some_and(|e| e.category() == Category::Pipe);
    let selected = state.selection.iter().copied();
    let first = p.elements.keys().find(pipe).copied();
    let candidates: Vec<ElementId> = selected.chain(first).collect();
    candidates.into_iter().find_map(|id| {
        let places = state.session.run(cmd::PipeNetworkPlaces { element: id.0 }).ok()?;
        Some((id.0, places.as_array()?.clone()))
    })
}

pub fn open(state: &mut AppState) {
    let Some((element, found)) = start(state) else {
        state.message = t!("hydraulics-no-pipes");
        return;
    };
    let mut places: Vec<Place> = found
        .iter()
        .map(|v| {
            let at = |i: usize| v["point"][i].as_f64().unwrap_or(0.0);
            let name =
                if v["end"] == true { t!("hydraulics-open-end") } else { v["name"].as_str().unwrap_or("").into() };
            Place { element: v["element"].as_u64(), name, point: [at(0), at(1), at(2)], flow: 0.0 }
        })
        .collect();
    let last = state.dialogs.hydraulics_last.take();
    let p = state.project();
    let pipes: Vec<u64> = state
        .selection
        .iter()
        .filter(|id| p.element(**id).is_some_and(|e| e.category() == Category::Pipe))
        .map(|id| id.0)
        .collect();
    let mut inputs = last.unwrap_or_else(|| Inputs {
        places: Vec::new(),
        source: 0,
        pipes: Vec::new(),
        drip: false,
        spacing: 0.3,
        emitter: 2.0,
        given: false,
        source_pressure: 200.0,
        outlet_pressure: 100.0,
        max_speed: 3.0,
        darcy: false,
        fittings: true,
        downsize: false,
    });
    for x in &mut places {
        x.flow = inputs.places.iter().find(|o| o.same(x)).map_or(0.0, |o| o.flow);
    }
    let before = inputs.places.get(inputs.source).and_then(|s| places.iter().position(|x| x.same(s)));
    inputs.source = before.or_else(|| places.iter().position(|x| x.element == Some(element))).unwrap_or(0);
    // Emitters stay on the pipes they were given to until others are selected.
    if !pipes.is_empty() {
        inputs.drip &= pipes == inputs.pipes;
        inputs.pipes = pipes;
    }
    inputs.pipes.retain(|id| p.element(ElementId(*id)).is_some());
    inputs.places = places;
    state.dialogs.hydraulics = Some(HydraulicsDialog { inputs, answer: None });
}

impl Inputs {
    /// The engine's question, or `None` while nothing takes water.
    fn network(&self) -> Option<cmd::PipeHydraulics> {
        let source = self.places.get(self.source)?;
        let outlets: Vec<cmd::Outlet> = self
            .places
            .iter()
            .enumerate()
            .filter(|(i, x)| *i != self.source && x.flow > 0.0)
            .map(|(_, x)| {
                let (point, height) = x.at();
                cmd::Outlet { element: x.element, point, height, flow: x.flow }
            })
            .collect();
        let drip = self.drip && !self.pipes.is_empty() && self.spacing > 0.0 && self.emitter > 0.0;
        if outlets.is_empty() && !drip {
            return None;
        }
        let line = cmd::DripLine { pipes: self.pipes.clone(), spacing: self.spacing, flow: self.emitter };
        let (point, height) = source.at();
        Some(cmd::PipeHydraulics {
            source: cmd::NetworkPlace { element: source.element, point, height },
            source_pressure: self.given.then_some(self.source_pressure),
            outlet_pressure: Some(self.outlet_pressure),
            outlets,
            drip_lines: drip.then_some(line).into_iter().collect(),
            method: self.darcy.then(|| "darcy_weisbach".into()),
            fittings: Some(self.fittings),
            max_speed: Some(self.max_speed),
            ..Default::default()
        })
    }
}

/// Ask the engine again when something changed.
fn work_out(state: &mut AppState, d: &mut HydraulicsDialog) {
    let revision = state.session.doc.revision();
    if d.answer.as_ref().is_some_and(|(i, r, _)| *i == d.inputs && *r == revision) {
        return;
    }
    let Some(network) = d.inputs.network() else {
        d.answer = None;
        return;
    };
    let result = state.session.run(network.clone()).and_then(|result| {
        let suggest = cmd::PipeHydraulicsApply { network, downsize: d.inputs.downsize, preview: true };
        let sizes = state.session.run(suggest)?;
        Ok(Answer { result, changes: sizes["changes"].as_array().cloned().unwrap_or_default() })
    });
    d.answer = Some((d.inputs.clone(), revision, result.map_err(|e| e.message)));
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut d) = state.dialogs.hydraulics.take() else { return };
    work_out(state, &mut d);
    let changes = match &d.answer {
        Some((_, _, Ok(a))) => a.changes.len(),
        _ => 0,
    };
    let mut apply = 0;
    let response = Dialog::new("pipe-hydraulics", t!("dlg-hydraulics")).width(900.0).show(
        ctx,
        |ui| body(ui, &mut d),
        |f| {
            apply = f.primary(t!("hydraulics-apply", "count" => changes));
            if changes == 0 {
                f.disable(apply);
            }
            f.secondary(t!("action-close"));
        },
    );
    if response.clicked == Some(apply) {
        if let Some(network) = d.inputs.network() {
            let command = cmd::PipeHydraulicsApply { network, downsize: d.inputs.downsize, preview: false };
            if let Some(out) = crate::actions::run_command(state, command) {
                state.message = t!("msg-sized", "count" => out["changes"].as_array().map_or(0, Vec::len));
            }
        }
    } else if response.clicked.is_some() || response.dismissed {
        state.dialogs.hydraulics_last = Some(d.inputs);
        return;
    }
    state.dialogs.hydraulics = Some(d);
}

fn kpa(value: &mut f64) -> DragValue<'_> {
    DragValue::new(value).speed(1.0).range(0.0..=100_000.0).max_decimals(1).suffix(" kPa")
}

fn body(ui: &mut Ui, d: &mut HydraulicsDialog) {
    egui::ScrollArea::vertical().max_height(600.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        limits(ui, &mut d.inputs);
        ui.add_space(8.0);
        places(ui, &mut d.inputs);
        ui.add_space(8.0);
        match &d.answer {
            None => settings::empty_state(ui, Icon::Sizing, &t!("hydraulics-no-flow")),
            Some((_, _, Err(e))) => settings::callout(ui, PALETTE.warning, e),
            Some((_, _, Ok(a))) => results(ui, a),
        }
    });
}

fn limits(ui: &mut Ui, i: &mut Inputs) {
    settings::columns(ui, 16.0, |ui, column| {
        if column == 0 {
            settings::field(ui, &t!("hydraulics-source"), None, |ui| {
                let names: Vec<String> = i.places.iter().map(label).collect();
                let name = |n: usize| names.get(n).cloned().unwrap_or_default();
                let width = ui.available_width() - 8.0;
                settings::combo(ui, "hydraulics-source", width, &mut i.source, 0..names.len(), name);
            });
            settings::switch_setting(ui, &t!("hydraulics-given"), Some(&t!("hydraulics-given-hint")), &mut i.given);
            if i.given {
                settings::setting(ui, &t!("hydraulics-source-pressure"), None, |ui| {
                    settings::drag(ui, kpa(&mut i.source_pressure))
                });
            }
            settings::setting(ui, &t!("hydraulics-outlet-pressure"), None, |ui| {
                settings::drag(ui, kpa(&mut i.outlet_pressure))
            });
        } else {
            settings::setting(ui, &t!("hydraulics-max-speed"), None, |ui| {
                let speed = DragValue::new(&mut i.max_speed).speed(0.05).range(0.1..=20.0).max_decimals(2);
                settings::drag(ui, speed.suffix(" m/s"))
            });
            settings::switch_setting(ui, &t!("hydraulics-darcy"), Some(&t!("hydraulics-darcy-hint")), &mut i.darcy);
            settings::switch_setting(ui, &t!("hydraulics-fittings"), None, &mut i.fittings);
            settings::switch_setting(ui, &t!("hydraulics-downsize"), None, &mut i.downsize);
        }
    });
}

/// A place by its name and, for an open end, its point.
fn label(x: &Place) -> String {
    match x.element {
        Some(id) => format!("{} (E{id})", x.name),
        None => {
            let n = |v: f64| cc_views::format::length(v);
            format!("{} ({}; {}; {})", x.name, n(x.point[0]), n(x.point[1]), n(x.point[2]))
        }
    }
}

fn places(ui: &mut Ui, i: &mut Inputs) {
    settings::list_title(ui, &t!("hydraulics-outlets"), Some(i.places.len().saturating_sub(1)), |_| {});
    settings::card(ui, |ui| {
        let name = (ui.available_width() - 2.0 * settings::ROW_PAD_X - 130.0 - settings::CELL_GAP).max(150.0);
        settings::card_header(ui, &[(0.0, t!("hydraulics-place")), (name + settings::CELL_GAP, t!("sizing-flow"))]);
        egui::ScrollArea::vertical().id_salt("hydraulics-places").max_height(170.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let n = i.places.len();
            for (k, x) in i.places.iter_mut().enumerate().filter(|(k, _)| *k != i.source) {
                settings::card_row(ui, ("hydraulics-place", k), 34.0, false, k + 1 == n, |ui| {
                    let text = label(x);
                    settings::cell(ui, name, |ui| ui.add(egui::Label::new(&text).truncate()));
                    settings::cell(ui, 130.0, |ui| {
                        let flow = DragValue::new(&mut x.flow).speed(0.01).range(0.0..=100_000.0).max_decimals(3);
                        let r = settings::drag(ui, flow.suffix(" m³/h"));
                        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::DragValue, true, &text));
                    });
                });
            }
        });
    });
    if i.pipes.is_empty() {
        settings::note(ui, &t!("hydraulics-drip-hint"));
        return;
    }
    settings::switch_setting(ui, &t!("hydraulics-drip", "count" => i.pipes.len()), None, &mut i.drip);
    if i.drip {
        settings::setting(ui, &t!("hydraulics-spacing"), None, |ui| {
            settings::drag(ui, crate::properties::length_drag(&mut i.spacing).speed(0.01).range(0.01..=100.0))
        });
        settings::setting(ui, &t!("hydraulics-emitter"), None, |ui| {
            let flow = DragValue::new(&mut i.emitter).speed(0.1).range(0.01..=10_000.0).max_decimals(2);
            settings::drag(ui, flow.suffix(" l/h"))
        });
    }
}

/// Kilopascals in a meter of water.
const KPA: f64 = cc_geom::hydraulics::DENSITY * cc_geom::hydraulics::GRAVITY / 1000.0;

fn results(ui: &mut Ui, a: &Answer) {
    let n = |v: &Value, d: usize| v.as_f64().map_or(String::from("–"), |x| cc_views::format::number(x, d));
    let out = &a.result;
    let (flow, source) = (n(&out["flow_m3_h"], 3), n(&out["source_pressure_kpa"], 1));
    let text = t!("hydraulics-summary", "flow" => flow, "source" => source, "required" => n(&out["required_kpa"], 1));
    let color = if out["ok"] == true { PALETTE.success } else { PALETTE.warning };
    settings::callout(ui, color, &text);
    let status = |ui: &mut Ui, ok: &Value| {
        let (text, color) = if *ok == true {
            (t!("sizing-ok"), PALETTE.text_muted)
        } else {
            (t!("hydraulics-not-ok"), PALETTE.warning)
        };
        ui.label(RichText::new(text).color(color));
    };
    let none = Vec::new();
    let table = |ui: &mut Ui, id: &str, title: String, heads: Vec<String>, rows: Vec<(Vec<String>, &Value)>| {
        settings::list_title(ui, &title, Some(rows.len()), |_| {});
        settings::card(ui, |ui| {
            let wide = ui.available_width() - 2.0 * settings::ROW_PAD_X;
            let count = heads.len() as f32 + 1.0;
            // The inside diameter's name is the longest.
            let share = |i: usize| if id == "hydraulics-pipes" && i == 2 { 1.35 } else { 1.0 };
            let shares: f32 = (0..=heads.len()).map(share).sum();
            let unit = ((wide - settings::CELL_GAP * (count - 1.0)) / shares).max(40.0);
            let width = |i: usize| unit * share(i);
            let left = |i: usize| (0..i).map(|k| width(k) + settings::CELL_GAP).sum::<f32>();
            let header: Vec<(f32, String)> = heads.into_iter().enumerate().map(|(i, h)| (left(i), h)).collect();
            settings::card_header(ui, &header);
            egui::ScrollArea::vertical().id_salt(id).max_height(200.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let last = rows.len();
                for (i, (cells, ok)) in rows.into_iter().enumerate() {
                    settings::card_row(ui, (id, i), 28.0, false, i + 1 == last, |ui| {
                        let end = cells.len();
                        for (k, text) in cells.into_iter().enumerate() {
                            settings::cell(ui, width(k), |ui| ui.add(egui::Label::new(text).truncate()));
                        }
                        settings::cell(ui, width(end), |ui| status(ui, ok));
                    });
                }
            });
        });
    };
    let pipes = out["pipes"].as_array().unwrap_or(&none);
    let rows = pipes
        .iter()
        .map(|x| {
            let loss = (x["friction_m"].as_f64().unwrap_or(0.0) + x["fittings_m"].as_f64().unwrap_or(0.0)) * KPA;
            let change = a.changes.iter().find(|c| c["id"] == x["id"]).and_then(|c| c["to"].as_str());
            let cells = vec![
                format!("E{}", x["id"]),
                cc_views::format::length(x["length_m"].as_f64().unwrap_or(0.0)),
                format!("{} mm", n(&x["inside_mm"], 1)),
                format!("{} m³/h", n(&x["flow_m3_h"], 3)),
                format!("{} m/s", n(&x["speed_m_s"], 2)),
                format!("{} kPa", cc_views::format::number(loss, 2)),
                change.unwrap_or("–").to_string(),
            ];
            (cells, &x["ok"])
        })
        .collect();
    let heads = vec![
        t!("sizing-element"),
        t!("prop-length"),
        t!("col-inside-diameter"),
        t!("sizing-flow"),
        t!("hydraulics-speed"),
        t!("hydraulics-loss"),
        t!("hydraulics-suggested"),
    ];
    table(ui, "hydraulics-pipes", t!("sizing-pipes"), heads, rows);
    let outlets = out["outlets"].as_array().unwrap_or(&none);
    let rows = outlets
        .iter()
        .map(|x| {
            let at = |i: usize| cc_views::format::length(x["point"][i].as_f64().unwrap_or(0.0));
            let cells = vec![
                format!("{}; {}; {}", at(0), at(1), at(2)),
                format!("{} m³/h", n(&x["flow_m3_h"], 3)),
                format!("{} kPa", n(&x["pressure_kpa"], 1)),
            ];
            (cells, &x["ok"])
        })
        .collect();
    let heads = vec![t!("hydraulics-place"), t!("sizing-flow"), t!("hydraulics-pressure")];
    table(ui, "hydraulics-pressures", t!("hydraulics-pressures"), heads, rows);
    for x in out["drip_lines"].as_array().unwrap_or(&none) {
        let (first, last) = (n(&x["first_kpa"], 1), n(&x["last_kpa"], 1));
        let (id, varies) = (x["id"].to_string(), n(&x["variation_pct"], 1));
        settings::note(
            ui,
            &t!("hydraulics-drip-line", "id" => id, "first" => first, "last" => last, "varies" => varies),
        );
    }
}

/// Type the flow of the `n`th outlet, as its field does.
#[cfg(test)]
pub fn set_flow(state: &mut AppState, n: usize, flow: f64) {
    if let Some(i) = state.dialogs.hydraulics.as_mut().map(|d| &mut d.inputs)
        && let Some(x) = i.places.iter_mut().enumerate().filter(|(k, _)| *k != i.source).map(|(_, x)| x).nth(n)
    {
        x.flow = flow;
    }
}
