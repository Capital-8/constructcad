//! Grids in elevations and sections on the canvas and in the palette (issue
//! #774), like the levels of `level_head_ui`: a bubble dragged up or down
//! stretches its line's end, and the ends of the grids aligned with it go
//! along (Shift moves the one end alone); dragged sideways, it leaves its
//! line with an elbow (dropped near the line, it goes back onto it). The
//! palette types the line's ends and picks the ends with a bubble. Every
//! change is one `grid_head_set`.

use crate::dim_type_ui::{Edits, optional_row};
use crate::paint::{PREVIEW, Xf};
use crate::state::AppState;
use crate::t;
use crate::table::row;
use cc_core::grid::BubbleEnds;
use cc_core::{ElementId, ViewId};
use cc_engine::Ref;
use cc_engine::commands::grid_heads::GridHeadSet;
use cc_views::{BubbleHandle, Drawing2D, LineStyle, Prim};
use egui::{Painter, Stroke, Ui};
use glam::DVec2;

/// Screen points within which a bubble dragged sideways goes back onto its line.
const SNAP_PX: f64 = 6.0;

fn set(view: ViewId, grid: ElementId) -> GridHeadSet {
    GridHeadSet { view: Ref::Id(view.0), grids: vec![Ref::Id(grid.0)], ..Default::default() }
}

/// Whether `view` shows its grids as vertical lines `grid_head_set` adjusts.
pub fn applies(state: &AppState, view: ViewId) -> bool {
    state.project().view(view).is_some_and(|v| cc_core::tag::is_projected(&v.kind))
}

/// Put the grid back in `view` as it draws it by default.
pub fn reset(state: &mut AppState, view: ViewId, grid: ElementId) {
    crate::actions::run_command(state, GridHeadSet { reset: true, ..set(view, grid) });
}

/// Hide the grid in `view`.
pub fn hide(state: &mut AppState, view: ViewId, grid: ElementId) {
    crate::actions::run_command(state, GridHeadSet { hidden: Some(true), ..set(view, grid) });
}

/// The height of the line's end `bubble` stands at.
fn line_end(bubble: &BubbleHandle) -> f64 {
    let past = if bubble.start { -bubble.radius } else { bubble.radius };
    bubble.center.y - past - bubble.offset.y
}

/// The bubbles whose line ends where `bubble`'s does, on the same side
/// (within a screen point): the ones that stretch with it.
fn aligned<'a>(drawing: &'a Drawing2D, bubble: &BubbleHandle, xf: &Xf) -> impl Iterator<Item = &'a BubbleHandle> {
    let (tol, y, start) = (1.0 / xf.scale.max(1e-9), line_end(bubble), bubble.start);
    drawing.bubbles.iter().filter(move |b| b.start == start && (line_end(b) - y).abs() <= tol)
}

/// How far aside `bubble` stands once dragged `dx`: back on its line when
/// dropped within a few points of it.
fn elbow(bubble: &BubbleHandle, dx: f64, xf: &Xf) -> f64 {
    let x = bubble.offset.x + dx;
    if x.abs() * xf.scale <= SNAP_PX { 0.0 } else { x }
}

/// A bubble being dragged from `start`: its preview while `raw` is under
/// the pointer, and the line's new end or the elbow once the drag `stopped`
/// at `end` (`alone`: Shift, the aligned ends stay).
#[allow(clippy::too_many_arguments)]
pub fn drag(
    painter: &Painter,
    xf: &Xf,
    state: &mut AppState,
    drawing: &Drawing2D,
    (view, bubble): (ViewId, BubbleHandle),
    start: DVec2,
    (raw, end): (Option<DVec2>, Option<DVec2>),
    (stopped, alone): (bool, bool),
) {
    let sideways = |by: DVec2| by.x.abs() > by.y.abs();
    let moved = |by: DVec2| -> Vec<BubbleHandle> {
        if alone || sideways(by) { vec![bubble] } else { aligned(drawing, &bubble, xf).copied().collect() }
    };
    if let Some(by) = raw.map(|p| p - start) {
        let stroke = Stroke::new(1.5, PREVIEW);
        let by = if sideways(by) {
            DVec2::new(elbow(&bubble, by.x, xf) - bubble.offset.x, 0.0)
        } else {
            DVec2::new(0.0, by.y)
        };
        for b in moved(by) {
            let c = xf.to_screen(b.center + by);
            painter.circle_stroke(c, (b.radius * xf.scale) as f32, stroke);
            let tip = DVec2::new(b.center.x - b.offset.x, line_end(&b));
            painter.line_segment([xf.to_screen(tip), c], Stroke::new(1.0, PREVIEW));
        }
    }
    if !stopped {
        return;
    }
    state.interaction.drag = None;
    let Some(by) = end.map(|p| p - start).filter(|by| by.length() > 1e-6) else { return };
    let grids = moved(by).iter().map(|b| Ref::Id(b.element.0)).collect();
    let base = GridHeadSet { grids, ..set(view, bubble.element) };
    let command = if sideways(by) {
        let x = Some(elbow(&bubble, by.x, xf));
        if bubble.start { GridHeadSet { bottom_elbow: x, ..base } } else { GridHeadSet { top_elbow: x, ..base } }
    } else {
        let y = Some(Some(line_end(&bubble) + by.y));
        if bubble.start { GridHeadSet { bottom: y, ..base } } else { GridHeadSet { top: y, ..base } }
    };
    crate::actions::run_command(state, command);
}

/// The lowest and highest point of the grid's line as `view` draws it.
fn drawn_line(state: &mut AppState, view: ViewId, grid: ElementId) -> Option<(f64, f64)> {
    let drawing = state.drawing(view)?;
    let ends = drawing.prims.iter().filter_map(|p| match p {
        Prim::Line { a, b, style: LineStyle::Center, element: Some(e), .. } if *e == grid => Some((a.y, b.y)),
        _ => None,
    });
    ends.map(|(a, b)| (a.min(b), a.max(b))).reduce(|x, y| (x.0.min(y.0), x.1.max(y.1)))
}

/// The rows of a selected grid in an elevation or a section: the ends with
/// a bubble there and where its line ends.
pub fn rows(ui: &mut Ui, state: &mut AppState, view: ViewId, grid: ElementId) {
    let head = state.project().view(view).and_then(|v| v.grid_heads.get(&grid).copied()).unwrap_or_default();
    let options = [
        (None, t!("grid-ends-type"), None),
        (Some(BubbleEnds::End), t!("grid-ends-top"), Some("top")),
        (Some(BubbleEnds::Start), t!("grid-ends-bottom"), Some("bottom")),
        (Some(BubbleEnds::Both), t!("bubble-ends-both"), Some("both")),
        (Some(BubbleEnds::None), t!("bubble-ends-none"), Some("none")),
    ];
    let mut heads = head.heads;
    let shown = options.iter().find(|(v, ..)| *v == heads).map(|(_, l, _)| l.clone()).unwrap_or_default();
    row(ui, &t!("grid-ends"), |ui| {
        egui::ComboBox::from_id_salt(("grid-head-ends", grid.0)).selected_text(shown).show_ui(ui, |ui| {
            for (v, l, _) in &options {
                ui.selectable_value(&mut heads, *v, l.as_str());
            }
        });
    });
    if heads != head.heads {
        let code = options.iter().find(|(v, ..)| *v == heads).and_then(|(_, _, c)| c.map(str::to_string));
        crate::actions::run_command(state, GridHeadSet { heads: Some(code), ..set(view, grid) });
    }
    let (low, high) = drawn_line(state, view, grid).unwrap_or((0.0, 3.0));
    let mut edits = Edits::default();
    let (mut top, mut bottom) = (head.top, head.bottom);
    for (label, value, now) in [(t!("grid-line-top"), &mut top, high), (t!("grid-line-bottom"), &mut bottom, low)] {
        optional_row(ui, &mut edits, &label, value, now, |ui, v| ui.add(crate::properties::length_drag(v)));
    }
    if (top, bottom) != (head.top, head.bottom) {
        let key = crate::properties::key((view, grid, "grid-head"));
        let command = GridHeadSet {
            top: (top != head.top).then_some(top),
            bottom: (bottom != head.bottom).then_some(bottom),
            ..set(view, grid)
        };
        crate::graphics_dialog::run(state, Some(key), command);
    }
    if edits.done {
        state.session.doc.break_merge();
    }
}
