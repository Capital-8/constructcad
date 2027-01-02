//! The attributes of a component (issue #637): one table of all its pieces
//! in the component environment, where each position, size, condition and
//! material is an expression or a name typed in place, and a piece's click
//! is tied to one of the component's actions.

use crate::component_env::{component, draft_field, type_ref};
use crate::dialog::Dialog;
use crate::state::AppState;
use crate::theme::PALETTE;
use crate::{settings, t};
use cc_core::{ComponentDef, ComponentItem, ComponentShape};
use cc_engine::commands::component_piece::{ComponentPieceSet, ExprArg, depth_end};
use cc_engine::commands::component_script::ComponentActionSet;
use egui::{Context, RichText, Ui};

const ROW: f32 = 34.0;
const NAME: f32 = 110.0;
const WIDE: f32 = 120.0;
const VALUE: f32 = 84.0;

/// The columns of values: the fields of the pieces' shapes each one holds
/// (a cylinder's radius stands under the width).
const VALUES: [&[&str]; 9] =
    [&["x"], &["y"], &["z"], &["width", "radius"], &["depth"], &["height"], &["rotation"], &["start"], &["end"]];

fn heading(field: &str) -> String {
    match field {
        "x" => t!("comp-field-x"),
        "y" => t!("comp-field-y"),
        "z" => t!("comp-field-z"),
        "width" => format!("{} / {}", t!("comp-field-width"), t!("prop-radius")),
        "depth" => t!("col-depth"),
        "height" => t!("prop-height"),
        "rotation" => t!("prop-rotation"),
        "start" => t!("comp-env-start"),
        _ => t!("comp-env-end"),
    }
}

pub fn open(state: &mut AppState) {
    state.dialogs.component_table = state.component_env.is_some();
}

/// The values a piece has in the table, by field.
fn values(item: &ComponentItem) -> Vec<(&'static str, String)> {
    match &item.shape {
        ComponentShape::Profile { offset, depth, .. } | ComponentShape::Blend { offset, depth, .. } => {
            vec![("start", offset.clone()), ("end", depth_end(offset, depth))]
        }
        ComponentShape::Revolution { offset, .. } | ComponentShape::Sweep { offset, .. } => {
            vec![("start", offset.clone())]
        }
        shape => shape
            .expressions()
            .into_iter()
            .filter(|(field, _)| cc_engine::commands::component_piece::own_field(shape, field))
            .map(|(field, e)| (field, e.clone()))
            .collect(),
    }
}

pub fn show(ctx: &Context, state: &mut AppState) {
    if !state.dialogs.component_table {
        return;
    }
    let Some((_, def)) = component(state) else {
        state.dialogs.component_table = false;
        return;
    };
    let response = Dialog::new("component-table", t!("dlg-component-table")).width(900.0).show(
        ctx,
        |ui| body(ui, state, &def),
        |f| {
            f.secondary(t!("action-close"));
        },
    );
    if response.clicked.is_some() || response.dismissed {
        state.dialogs.component_table = false;
    }
}

fn body(ui: &mut Ui, state: &mut AppState, def: &ComponentDef) {
    if def.items.is_empty() {
        settings::empty_state(ui, crate::icons::Icon::Component, &t!("comp-table-empty"));
        return;
    }
    ui.label(RichText::new(t!("comp-table-hint")).size(12.0).color(PALETTE.text_muted));
    ui.add_space(6.0);
    // Only the columns some piece has.
    let rows: Vec<Vec<(&'static str, String)>> = def.items.iter().map(values).collect();
    let shown: Vec<&[&str]> =
        VALUES.into_iter().filter(|c| rows.iter().flatten().any(|(field, _)| c.contains(field))).collect();
    let heads = [(t!("prop-name"), NAME)]
        .into_iter()
        .chain(shown.iter().map(|c| (heading(c[0]), VALUE)))
        .chain([(t!("comp-env-visible"), WIDE), (t!("col-material"), WIDE), (t!("comp-table-click"), WIDE)])
        .collect::<Vec<_>>();
    let width = heads.iter().map(|(_, w)| w + settings::CELL_GAP).sum::<f32>() + 2.0 * settings::ROW_PAD_X;
    egui::ScrollArea::both().max_height(460.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.set_min_width(width);
        settings::card_row(ui, "heads", 26.0, false, false, |ui| {
            for (title, w) in &heads {
                settings::cell(ui, *w, |ui| {
                    let text = RichText::new(title).size(11.0).color(PALETTE.text_faint);
                    ui.add(egui::Label::new(text).truncate());
                });
            }
        });
        for (i, item) in def.items.iter().enumerate() {
            let last = i + 1 == def.items.len();
            settings::card_row(ui, ("piece", i), ROW, false, last, |ui| {
                piece(ui, state, def, i, item, &rows[i], &shown);
            });
        }
    });
}

fn piece(
    ui: &mut Ui,
    state: &mut AppState,
    def: &ComponentDef,
    index: usize,
    item: &ComponentItem,
    values: &[(&'static str, String)],
    shown: &[&[&str]],
) {
    let mut set = ComponentPieceSet { type_ref: type_ref(state), index, ..Default::default() };
    let mut changed = false;
    let mut field = |ui: &mut Ui, state: &mut AppState, key: &str, now: &str, width: f32| {
        let typed =
            settings::cell(ui, width, |ui| draft_field(ui, state, &format!("table-{key}:{index}"), now, width - 10.0));
        changed |= typed.is_some();
        typed
    };
    set.name = field(ui, state, "name", &item.name, NAME);
    for column in shown {
        match values.iter().find(|(f, _)| column.contains(f)) {
            Some((name, now)) => {
                let Some(typed) = field(ui, state, name, now, VALUE).map(ExprArg::Text) else { continue };
                match *name {
                    "start" => set.start = Some(typed),
                    "end" => set.end = Some(typed),
                    _ => {
                        set.values.insert(name.to_string(), typed);
                    }
                }
            }
            None => settings::cell(ui, VALUE, |ui| {
                ui.label(RichText::new("–").color(PALETTE.text_faint));
            }),
        }
    }
    set.visible = field(ui, state, "visible", &item.visible, WIDE);
    settings::cell(ui, WIDE, |ui| {
        let mut material = item.material.clone();
        let none = t!("comp-env-no-label");
        egui::ComboBox::from_id_salt(("table-material", index))
            .width(WIDE - 10.0)
            .truncate()
            .selected_text(if material.is_empty() { none.clone() } else { material.clone() })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut material, String::new(), none);
                for m in state.project().materials.iter().map(|m| m.name.clone()) {
                    ui.selectable_value(&mut material, m.clone(), m);
                }
            });
        if material != item.material {
            set.material = Some(material);
            changed = true;
        }
    });
    let now = def.actions.iter().find(|a| a.piece == item.name).map(|a| a.name.clone());
    let mut picked = now.clone();
    settings::cell(ui, WIDE, |ui| {
        ui.add_enabled_ui(!def.actions.is_empty(), |ui| {
            let label = |name: &Option<String>| {
                let action = def.actions.iter().find(|a| Some(&a.name) == name.as_ref());
                action.map_or_else(|| t!("comp-table-no-click"), |a| a.display().to_string())
            };
            egui::ComboBox::from_id_salt(("table-click", index))
                .width(WIDE - 10.0)
                .truncate()
                .selected_text(label(&now))
                .show_ui(ui, |ui| {
                    for name in std::iter::once(None).chain(def.actions.iter().map(|a| Some(a.name.clone()))) {
                        let text = label(&name);
                        ui.selectable_value(&mut picked, name, text);
                    }
                })
                .response
                .on_disabled_hover_text(t!("msg-no-actions"));
        });
    });
    if changed {
        crate::actions::run_command(state, set);
    }
    if picked != now {
        let tie = |state: &mut AppState, name: String, piece: &str| {
            let command = ComponentActionSet {
                type_ref: type_ref(state),
                name,
                piece: Some(piece.to_string()),
                ..Default::default()
            };
            crate::actions::run_command(state, command);
        };
        if let Some(old) = now {
            tie(state, old, "");
        }
        if let Some(new) = picked {
            tie(state, new, &item.name);
        }
    }
}
