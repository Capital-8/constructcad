//! Trenches in the properties panel and in their type's dialog: pipes and
//! quantities of one, width, layers and sides of a type.

use crate::state::AppState;
use crate::t;
use crate::table::{readonly_row, row, section};
use cc_core::trench::{MAX_SIDE_ANGLE, MAX_SIZE, Trench, TrenchSpec};
use cc_core::{Element, ElementTypeId, TypeData};
use cc_views::format;
use egui::{DragValue, Ui};

/// A trench: how many pipes it holds, its size, its volumes and what is wrong with it.
pub fn props(ui: &mut Ui, state: &mut AppState, el: &Element, t: &Trench) {
    let geom = state.session.geom().trenches.get(&el.id).cloned();
    section(ui, "trench", t!("section-trench"), |ui| {
        readonly_row(ui, &t!("prop-level"), state.project().level_name(el.level).to_string());
        if !t.pipes.is_empty() {
            readonly_row(ui, &t!("prop-trench-pipes"), t.pipes.len().to_string());
        }
        let Some(g) = &geom else { return };
        readonly_row(ui, &t!("prop-length"), format::length(g.length));
        readonly_row(ui, &t!("prop-trench-width"), format::length(g.width));
        readonly_row(ui, &t!("prop-depth"), format::length(g.depth));
        readonly_row(ui, &t!("col-cut-volume"), format::volume(g.volumes.excavation));
        readonly_row(ui, &t!("col-bedding-volume"), format::volume(g.volumes.bedding));
        readonly_row(ui, &t!("col-surround-volume"), format::volume(g.volumes.surround));
        readonly_row(ui, &t!("col-fill-volume"), format::volume(g.volumes.backfill));
        for w in &g.warnings {
            readonly_row(ui, &t!("prop-warning"), crate::i18n::tr(&format!("trench-warning-{}", w.code())));
        }
    });
}

fn set(state: &mut AppState, tid: ElementTypeId, field: &str, f: impl FnOnce(&mut TrenchSpec)) {
    crate::type_dialog::update(state, tid, field, |t| {
        if let TypeData::Trench(spec) = &mut t.data {
            f(spec);
        }
    });
}

/// A length a trench type may leave to the pipes: a checkbox `by` turns it
/// off, and `start` is the value it gets when turned on.
fn optional_row(
    ui: &mut Ui,
    state: &mut AppState,
    tid: ElementTypeId,
    (label, by, field): (String, String, &str),
    (value, start): (Option<f64>, f64),
    write: fn(&mut TrenchSpec, Option<f64>),
) {
    let mut own = value.is_some();
    let mut v = value.unwrap_or(start);
    let (toggled, r) = row(ui, &label, |ui| {
        ui.horizontal(|ui| {
            let toggled = crate::table::labeled_checkbox(ui, &mut own, by).changed();
            let drag = crate::properties::length_drag(&mut v).speed(0.01).range(0.01..=MAX_SIZE);
            (toggled, ui.add_enabled(own, drag))
        })
        .inner
    });
    if toggled || r.changed() {
        set(state, tid, field, |s| write(s, own.then_some(v)));
    }
    if toggled || r.drag_stopped() || r.lost_focus() {
        state.session.doc.break_merge();
    }
}

/// The rows of a trench type.
pub fn type_section(ui: &mut Ui, state: &mut AppState, tid: ElementTypeId, spec: &TrenchSpec) {
    type Field = fn(&mut TrenchSpec) -> &mut f64;
    type Text = fn(&mut TrenchSpec) -> &mut String;
    section(ui, "type-trench", t!("section-trench"), |ui| {
        let width = (t!("prop-trench-width"), t!("prop-trench-pipe-depth"), "width");
        optional_row(ui, state, tid, width, (spec.width, spec.min_width), |s, v| s.width = v);
        let cover = (t!("prop-trench-min-cover"), t!("prop-trench-pipe-depth"), "min-cover");
        optional_row(ui, state, tid, cover, (spec.min_cover, 0.6), |s, v| s.min_cover = v);
        let lengths: [(String, &str, f64, Field); 5] = [
            (t!("prop-trench-min-width"), "min-width", spec.min_width, |s| &mut s.min_width),
            (t!("prop-trench-clearance"), "clearance", spec.side_clearance, |s| &mut s.side_clearance),
            (t!("prop-trench-spacing"), "spacing", spec.pipe_spacing, |s| &mut s.pipe_spacing),
            (t!("prop-trench-bedding"), "bedding", spec.bedding, |s| &mut s.bedding),
            (t!("prop-trench-surround"), "surround", spec.surround, |s| &mut s.surround),
        ];
        for (label, field, mut v, slot) in lengths {
            let least = if field == "min-width" { 0.01 } else { 0.0 };
            let drag = crate::properties::length_drag(&mut v).speed(0.005).range(least..=MAX_SIZE);
            let r = row(ui, &label, |ui| ui.add(drag));
            if r.changed() {
                set(state, tid, field, |s| *slot(s) = v);
            }
            if r.drag_stopped() || r.lost_focus() {
                state.session.doc.break_merge();
            }
        }
        let mut angle = spec.side_angle;
        let r = row(ui, &t!("prop-trench-side-angle"), |ui| {
            ui.add(DragValue::new(&mut angle).speed(0.5).range(0.0..=MAX_SIDE_ANGLE).suffix("°"))
        });
        if r.changed() {
            set(state, tid, "side-angle", |s| s.side_angle = angle);
        }
        if r.drag_stopped() || r.lost_focus() {
            state.session.doc.break_merge();
        }
        let materials: [(String, &str, &String, Text); 3] = [
            (t!("prop-trench-bedding-material"), "bedding-mat", &spec.bedding_material, |s| &mut s.bedding_material),
            (t!("prop-trench-surround-material"), "surround-mat", &spec.surround_material, |s| {
                &mut s.surround_material
            }),
            (t!("prop-trench-backfill-material"), "backfill-mat", &spec.backfill_material, |s| {
                &mut s.backfill_material
            }),
        ];
        for (label, field, material, slot) in materials {
            let mut m = material.clone();
            if row(ui, &label, |ui| crate::dialogs::material_combo(ui, state, (field, tid.0), &mut m)) {
                set(state, tid, field, |s| *slot(s) = m);
            }
        }
    });
}
