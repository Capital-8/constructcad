//! Editing measured values in place. Clicking the text of a selected
//! dimension (or double-clicking a dimension) opens a small field over the
//! view; Enter applies the value, Esc or a click elsewhere cancels.
//!
//! Dimensions store points, not references, so a new value moves what the
//! dimension touches: the elements whose linework passes through its moving
//! end (`b`, or `a` when only that end touches something). Elements crossing
//! the move direction translate; walls, beams and grids along it stretch
//! their nearest end. This works in plans, where drawing coordinates are
//! model coordinates; elsewhere only free dimensions change.
//!
//! Dragging a dimension's line (or the text of a selected one) moves the
//! line away from or toward what it measures (issue #706).

use crate::paint::Xf;
use crate::state::AppState;
use crate::t;
use cc_core::{Category, Dimension, DimensionKind, ElementId, ElementKind, ViewId, ViewKind};
use cc_views::{Drawing2D, Prim, format};
use egui::{Painter, Pos2, Response, Ui};
use glam::DVec2;
use std::collections::BTreeSet;

/// What an edited value drives.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// The value of a dimension element.
    Dimension(ElementId),
    /// A temporary dimension of the selection: `ids` move along `dir` so
    /// that the measured `current` distance becomes the typed one.
    Offset { ids: Vec<ElementId>, dir: DVec2, current: f64 },
}

/// The open value field.
#[derive(Debug, Clone)]
pub struct ValueEdit {
    target: Target,
    view: ViewId,
    /// Screen point the field is centered on.
    at: Pos2,
    text: String,
    focus: bool,
}

/// Open the value field for `target` at the screen point `at`.
pub fn open(state: &mut AppState, view: ViewId, target: Target, at: Pos2) {
    let text = match &target {
        Target::Dimension(id) => match dimension(state, *id) {
            Some(d) if matches!(d.kind, DimensionKind::Angular { .. }) => format::number(d.value().to_degrees(), 2),
            Some(d) => format::meters(d.value()),
            None => return,
        },
        Target::Offset { current, .. } => format::meters(*current),
    };
    state.value_edit = Some(ValueEdit { target, view, at, text, focus: true });
}

fn dimension(state: &AppState, id: ElementId) -> Option<Dimension> {
    match state.project().element(id).map(|e| &e.kind) {
        Some(ElementKind::Dimension(d)) => Some((**d).clone()),
        _ => None,
    }
}

/// Clicks on dimension text with the Select tool open the value field.
/// Returns true when the pointer was used (the tools skip the frame).
#[allow(clippy::too_many_arguments)]
pub fn canvas(
    ui: &Ui,
    resp: &Response,
    painter: &Painter,
    state: &mut AppState,
    view: ViewId,
    xf: &Xf,
    px_per_mm: f64,
    drawing: &Drawing2D,
) -> bool {
    if state.tool != crate::tools::Tool::Select {
        return false;
    }
    if drag_line(ui, resp, painter, state, view, xf, px_per_mm, drawing) {
        return true;
    }
    if selection_temps(ui, resp, painter, state, view, xf, drawing) {
        return true;
    }
    let Some(pos) = resp.hover_pos() else { return false };
    // Double-click on any dimension.
    if resp.double_clicked()
        && let Some(hit) = drawing.hit_test(xf.to_world(pos), 5.0 / xf.scale)
        && dimension(state, hit).is_some()
    {
        state.selection = BTreeSet::from([hit]);
        open_at_text(state, view, hit, xf, px_per_mm, painter);
        return true;
    }
    // A click on the text of the selected dimension.
    let [id] = state.selection.iter().copied().collect::<Vec<_>>()[..] else { return false };
    let Some((center, size, angle)) = text_box(state, id, view, xf, px_per_mm, painter) else { return false };
    if lock_toggle(ui, resp, painter, state, id, (center, size, angle)) {
        return true;
    }
    let local = egui::emath::Rot2::from_angle(angle).inverse() * (pos - center);
    if local.x.abs() > size.x / 2.0 + 4.0 || local.y.abs() > size.y / 2.0 + 4.0 {
        return false;
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
        center + egui::emath::Rot2::from_angle(angle) * egui::vec2(x * (size.x / 2.0 + 3.0), y * (size.y / 2.0 + 2.0))
    });
    let accent = crate::theme::PALETTE.accent;
    painter.add(egui::Shape::convex_polygon(
        corners.to_vec(),
        accent.gamma_multiply(0.12),
        egui::Stroke::new(1.0, accent),
    ));
    if resp.clicked() {
        open(state, view, Target::Dimension(id), center);
        return true;
    }
    false
}

/// The dimension a drag from `origin` takes by its line, and those that go
/// with it: the other dimensions selected, when it is one of them.
fn line_grabbed(
    state: &AppState,
    view: ViewId,
    xf: &Xf,
    px_per_mm: f64,
    painter: &Painter,
    drawing: &Drawing2D,
    origin: Pos2,
) -> Option<(ElementId, Vec<ElementId>)> {
    let p = state.project();
    let has_line = |id: ElementId| {
        dimension(state, id).is_some_and(|d| d.view == view && d.line_moved(DVec2::ZERO).is_some()) && !p.is_pinned(id)
    };
    // The end grips of selected walls, beams and grids come first.
    let on_grip = state.selection.iter().take(50).any(|id| {
        let ends = p.element(*id).and_then(cc_core::wall_ops::line_of);
        ends.is_some_and(|(a, b)| [a, b].iter().any(|e| xf.to_screen(*e).distance(origin) <= 7.0))
    });
    if on_grip {
        return None;
    }
    let on_text = |id: &ElementId| {
        has_line(*id)
            && text_box(state, *id, view, xf, px_per_mm, painter).is_some_and(|(center, size, angle)| {
                let local = egui::emath::Rot2::from_angle(angle).inverse() * (origin - center);
                local.x.abs() <= size.x / 2.0 + 4.0 && local.y.abs() <= size.y / 2.0 + 4.0
            })
    };
    let (w, tol) = (xf.to_world(origin), 5.0 / xf.scale);
    let lead = state
        .selection
        .iter()
        .take(200)
        .copied()
        .find(on_text)
        .or_else(|| drawing.hit_test_line(w, tol))
        .or_else(|| drawing.hit_test(w, tol))
        .filter(|id| has_line(*id))?;
    if !state.selection.contains(&lead) {
        return Some((lead, vec![lead]));
    }
    // With other elements selected too, the drag moves them all as always.
    let all = state.selection.iter().all(|id| dimension(state, *id).is_some());
    all.then(|| (lead, state.selection.iter().copied().collect()))
}

/// How far the lines go when `lead` is dragged by `raw`: its own line in
/// round steps, or onto the line of a parallel dimension nearby (with the
/// guide that shows it).
fn line_delta(
    state: &AppState,
    ids: &[ElementId],
    lead: &Dimension,
    raw: DVec2,
    scale: f64,
) -> (DVec2, Option<cc_core::dim_line::LineAlignment>) {
    let Some(n) = lead.direction().map(DVec2::perp) else { return (raw, None) };
    let Some(moved) = lead.line_moved(raw) else { return (DVec2::ZERO, None) };
    let others = state.project().elements.values().filter_map(|e| match &e.kind {
        ElementKind::Dimension(o) if o.view == lead.view && !ids.contains(&e.id) => Some(&**o),
        _ => None,
    });
    let line = cc_core::dim_line::align(&moved, others, crate::tools::SNAP_PX / scale);
    let step = crate::tools::round_step(scale);
    let offset = line.map_or((moved.offset / step).round() * step, |l| l.offset);
    (n * (offset - lead.offset), line)
}

/// Drag the line of dimensions (issue #706): what they measure stays, and
/// the preview shows them as they will be. Ctrl copies, as for any element.
/// Returns true while the drag goes on.
#[allow(clippy::too_many_arguments)]
fn drag_line(
    ui: &Ui,
    resp: &Response,
    painter: &Painter,
    state: &mut AppState,
    view: ViewId,
    xf: &Xf,
    px_per_mm: f64,
    drawing: &Drawing2D,
) -> bool {
    use crate::tools::Drag;
    if resp.drag_started_by(egui::PointerButton::Primary)
        && state.interaction.drag.is_none()
        && !ui.input(|i| i.modifiers.command)
        && let Some(origin) = ui.input(|i| i.pointer.press_origin())
        && let Some((lead, ids)) = line_grabbed(state, view, xf, px_per_mm, painter, drawing, origin)
    {
        state.selection = ids.iter().copied().collect();
        state.interaction.drag = Some(Drag::DimLine { ids, lead, start: xf.to_world(origin) });
    }
    let Some(Drag::DimLine { ids, lead, start }) = state.interaction.drag.clone() else { return false };
    let (Some(d), Some(pos)) = (dimension(state, lead), resp.interact_pointer_pos().or(resp.hover_pos())) else {
        state.interaction.drag = None;
        return false;
    };
    if d.view != view {
        return false;
    }
    let (delta, line) = line_delta(state, &ids, &d, xf.to_world(pos) - start, xf.scale);
    if let Some(line) = line {
        crate::tools::draw_line_guide(painter, xf, line.reference, line.point);
    }
    let scale = state.project().view(view).map_or(1, |v| v.scale.max(1));
    for id in &ids {
        let Some(moved) = dimension(state, *id).and_then(|d| d.line_moved(delta)) else { continue };
        let ty = state.project().element(*id).map(|e| e.type_id);
        let Some(style) = ty.map(|t| cc_views::dimension_type(state.project(), t).1) else { continue };
        crate::tools::paint_dimension(painter, xf, &moved, scale, &style);
    }
    if let Some(n) = d.direction().map(DVec2::perp) {
        ui.ctx().set_cursor_icon(crate::tools::resize_cursor(xf.to_screen(start + n) - xf.to_screen(start)));
    }
    if resp.drag_stopped() {
        state.interaction.drag = None;
        if delta.length() > 1e-6 {
            let command = cc_engine::commands::auto_dimension::DimensionLineMove {
                ids: ids.iter().map(|id| id.0).collect(),
                delta: delta.to_array(),
            };
            crate::actions::run_command(state, command);
        }
    }
    true
}

/// Dimension the selected walls and detail lines, whole or in segments
/// (`dimension_auto`); the new dimensions are selected, so that their line
/// can be dragged at once.
pub fn auto_dimension(state: &mut AppState, segments: bool) {
    let ids = measurable(state).into_iter().map(|id| id.0).collect();
    let view = state.active_view.map(|v| cc_engine::Ref::Id(v.0));
    let command =
        cc_engine::commands::auto_dimension::DimensionAuto { ids, view, segments, offset: None, type_ref: None };
    match state.session.run(command) {
        Ok(out) => {
            let ids = out["ids"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_u64);
            state.selection = ids.map(ElementId).collect();
        }
        Err(e) => state.message = e.message,
    }
}

/// The selected walls and detail lines.
pub fn measurable(state: &AppState) -> Vec<ElementId> {
    let kind = |id: &ElementId| state.project().element(*id).map(|e| &e.kind);
    let fits = |id: &ElementId| matches!(kind(id), Some(ElementKind::Wall(_) | ElementKind::DetailLine(_)));
    state.selection.iter().copied().filter(fits).collect()
}

/// The selected dimensions, and whether all of them show only their text.
pub fn selected_text_only(state: &AppState) -> (Vec<ElementId>, bool) {
    let found: Vec<(ElementId, bool)> =
        state.selection.iter().filter_map(|id| Some((*id, dimension(state, *id)?.text_only))).collect();
    let all = !found.is_empty() && found.iter().all(|f| f.1);
    (found.into_iter().map(|f| f.0).collect(), all)
}

/// Show only the text of dimensions, or all of them (`dimension_text_only`).
pub fn set_text_only(state: &mut AppState, ids: &[ElementId], text_only: bool) {
    let ids = ids.iter().map(|id| id.0).collect();
    crate::actions::run_command(state, cc_engine::commands::auto_dimension::DimensionTextOnly { ids, text_only });
}

/// Lock or unlock a dimension with `dimension_lock`; errors go to the status bar.
pub fn set_locked(state: &mut AppState, id: ElementId, locked: bool) {
    let command = cc_engine::commands::annotate::DimensionLock { ids: vec![id.0], locked };
    crate::actions::run_command(state, command);
}

/// A padlock in `rect` (about 14 points square): closed when `locked`, its
/// shackle lifted to one side when not.
pub(crate) fn paint_padlock(painter: &Painter, rect: egui::Rect, locked: bool, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.5, color);
    let body = egui::Rect::from_min_max(egui::pos2(rect.left() + 2.0, rect.center().y - 1.0), rect.right_bottom());
    painter.rect(body, 1.5, color.gamma_multiply(if locked { 0.9 } else { 0.15 }), stroke, egui::StrokeKind::Inside);
    let (left, right) = (body.left() + 2.5, body.right() - 2.5);
    let lift = if locked { 0.0 } else { 3.0 };
    let top = rect.top() + 1.0 - lift;
    let shackle = vec![
        egui::pos2(left, body.top()),
        egui::pos2(left, top + 3.0),
        egui::pos2((left + right) / 2.0, top),
        egui::pos2(right, top + 3.0),
        egui::pos2(right, body.top() - lift),
    ];
    painter.add(egui::Shape::line(shackle, stroke));
}

/// The padlock beside the text of a selected dimension that can be locked
/// (#447): closed when locked; a click locks or unlocks it. Returns true
/// when the click was used.
fn lock_toggle(
    ui: &Ui,
    resp: &Response,
    painter: &Painter,
    state: &mut AppState,
    id: ElementId,
    (center, size, angle): (Pos2, egui::Vec2, f32),
) -> bool {
    let Some(d) = dimension(state, id) else { return false };
    let plan = state.project().view(d.view).is_some_and(|v| v.is_plan());
    if !(plan && d.can_lock()) && d.locked.is_none() {
        return false;
    }
    let locked = d.locked.is_some();
    // Past the end of the text, along it.
    let rot = egui::emath::Rot2::from_angle(angle);
    let at = center + rot * egui::vec2(size.x / 2.0 + 12.0, 0.0);
    let rect = egui::Rect::from_center_size(at, egui::vec2(14.0, 14.0));
    let hovered = resp.hover_pos().is_some_and(|p| rect.expand(2.0).contains(p));
    let color = if hovered || locked { crate::theme::PALETTE.accent } else { crate::theme::PALETTE.text_muted };
    paint_padlock(painter, rect, locked, color);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::new(("dim-lock", id.0)), rect)
            .show(|ui| ui.label(crate::t!("hint-dim-lock")));
        if resp.clicked() {
            set_locked(state, id, !locked);
            return true;
        }
    }
    false
}

fn open_at_text(state: &mut AppState, view: ViewId, id: ElementId, xf: &Xf, px_per_mm: f64, painter: &Painter) {
    let at = text_box(state, id, view, xf, px_per_mm, painter).map(|t| t.0);
    if let Some(at) = at {
        open(state, view, Target::Dimension(id), at);
    }
}

/// Screen center, size and screen rotation of a dimension's text in `view`.
fn text_box(
    state: &AppState,
    id: ElementId,
    view: ViewId,
    xf: &Xf,
    px_per_mm: f64,
    painter: &Painter,
) -> Option<(Pos2, egui::Vec2, f32)> {
    let el = state.project().element(id)?;
    let ElementKind::Dimension(d) = &el.kind else { return None };
    if d.view != view {
        return None;
    }
    let scale = state.project().view(view)?.scale.max(1);
    let (text_size, style) = cc_views::dimension_type(state.project(), el.type_id);
    let layout = cc_views::dimension_layout(d, scale, &style)?;
    let px = (text_size * px_per_mm).max(9.0) as f32;
    let size = painter.layout_no_wrap(layout.text, egui::FontId::proportional(px), egui::Color32::BLACK).size();
    // The text sits on its anchor (bottom center); screen Y points down.
    let angle = -layout.text_angle as f32;
    let center = xf.to_screen(layout.text_pos) + egui::emath::Rot2::from_angle(angle) * egui::vec2(0.0, -size.y / 2.0);
    Some((center, size, angle))
}

/// The value field over `view`, when open there.
pub fn show(ui: &Ui, state: &mut AppState, view: ViewId) {
    let Some(edit) = state.value_edit.as_mut().filter(|e| e.view == view) else { return };
    let (mut apply, mut cancel) = (false, false);
    egui::Area::new(egui::Id::new("value-edit"))
        .fixed_pos(edit.at - egui::vec2(48.0, 13.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut edit.text).desired_width(90.0));
                if edit.focus {
                    // Focused with the whole value selected, so typing replaces it.
                    r.request_focus();
                    if let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), r.id) {
                        let all = egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            egui::text::CCursor::new(edit.text.chars().count()),
                        );
                        st.cursor.set_char_range(Some(all));
                        st.store(ui.ctx(), r.id);
                        edit.focus = false;
                    }
                }
                if r.lost_focus() {
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        apply = true;
                    } else {
                        cancel = true;
                    }
                }
            });
        });
    if !(apply || cancel) {
        return;
    }
    let Some(edit) = state.value_edit.take() else { return };
    if apply && let Err(message) = apply_text(state, &edit.target, &edit.text) {
        state.message = message;
    }
}

/// Parse `text` for `target` and apply it.
pub fn apply_text(state: &mut AppState, target: &Target, text: &str) -> Result<(), String> {
    match target {
        Target::Dimension(id) => {
            let angular = dimension(state, *id).is_some_and(|d| matches!(d.kind, DimensionKind::Angular { .. }));
            let value =
                if angular { format::parse_number(text).map(f64::to_radians) } else { format::parse_length(text) };
            set_dimension_value(state, *id, value.ok_or_else(|| t!("msg-invalid-value"))?)
        }
        Target::Offset { ids, dir, current } => {
            let value = format::parse_length(text).filter(|v| v.is_finite() && *v >= 0.0);
            let value = value.ok_or_else(|| t!("msg-invalid-value"))?;
            crate::tools::move_elements(state, ids, *dir * (value - current));
            Ok(())
        }
    }
}

/// Give dimension `id` the measured `value` (meters, or radians for angles)
/// through the engine's `dimension_set_value`.
pub fn set_dimension_value(state: &mut AppState, id: ElementId, value: f64) -> Result<(), String> {
    let angular = dimension(state, id).is_some_and(|d| matches!(d.kind, DimensionKind::Angular { .. }));
    let value = if angular { value.to_degrees() } else { value };
    let command = cc_engine::commands::annotate::DimensionSetValue { id: id.0, value };
    state.session.run(command).map(|_| ()).map_err(|e| e.message)
}

/// A temporary dimension of the selected element: from a point of it to
/// the nearest reference linework, editable to move the element.
#[derive(Debug, Clone, PartialEq)]
pub struct Temp {
    pub from: DVec2,
    pub to: DVec2,
    /// Unit direction the element moves for a larger value (away from `to`).
    pub away: DVec2,
}

/// Nearest reference linework (walls, grids, columns and elements of the
/// category `like`, other than `skip`) from `p` along `dir`, crossing the ray
/// at a right angle, no nearer than `from`: the element's own face there.
/// `None` when it touches that face.
fn nearest_along(
    state: &AppState,
    drawing: &Drawing2D,
    (skip, like): (&BTreeSet<ElementId>, Category),
    p: DVec2,
    dir: DVec2,
    from: f64,
) -> Option<DVec2> {
    let reference = |e: &ElementId| {
        let category = state.project().element(*e).map(|x| x.category());
        matches!(category, Some(Category::Wall | Category::Grid | Category::Column)) || category == Some(like)
    };
    let mut best: Option<f64> = None;
    for prim in &drawing.prims {
        let Prim::Line { a, b, style, element: Some(e), .. } = prim else { continue };
        // Faces, and the lines of grids; the axis of anything else is no face of it.
        let grid = *style == cc_views::LineStyle::Center
            && state.project().element(*e).is_some_and(|x| x.category() == Category::Grid);
        let style_ok = grid || matches!(style, cc_views::LineStyle::Cut | cc_views::LineStyle::Projection);
        if skip.contains(e) || !style_ok || !reference(e) {
            continue;
        }
        let Some(u) = (*b - *a).try_normalize() else { continue };
        // Lines across the ray only (parallel to the element's side).
        if u.dot(dir).abs() > 0.02 {
            continue;
        }
        let t = (*a - p).dot(dir);
        if t <= 1e-6 || t < from - 1e-6 || t > from + 50.0 {
            continue;
        }
        // The ray must hit the segment.
        let hit = p + dir * t;
        if !crate::tools::point_on_segment(*a, *b, hit, 1e-6) {
            continue;
        }
        if best.is_none_or(|d| t < d) {
            best = Some(t);
        }
    }
    best.filter(|t| t - from > 1e-6).map(|t| p + dir * t)
}

/// How far the element `id` reaches from `p`, a point of its axis or its
/// center, along the unit `dir`: to its face there. Walls and beams by their
/// outline, what else by its linework in `drawing`; 0 for a grid.
fn face_along(state: &AppState, drawing: &Drawing2D, id: ElementId, p: DVec2, dir: DVec2) -> f64 {
    let geom = state.session.geom();
    let outline = match (geom.walls.get(&id), geom.beams.get(&id)) {
        (Some(w), _) => Some(w.footprint()),
        (_, Some(b)) => Some(b.outline()),
        _ => None,
    };
    if let Some(outline) = outline {
        // The farthest side the ray crosses.
        let sides = outline.iter().zip(outline.iter().cycle().skip(1));
        return sides
            .filter_map(|(a, b)| {
                let (side, to) = (*b - *a, *a - p);
                let cross = dir.perp_dot(side);
                if cross.abs() < 1e-12 {
                    return None;
                }
                let (t, u) = (to.perp_dot(side) / cross, to.perp_dot(dir) / cross);
                (0.0..=1.0).contains(&u).then_some(t)
            })
            .fold(0.0, f64::max);
    }
    let own = drawing.prims.iter().filter_map(|prim| match prim {
        Prim::Line { a, b, style: cc_views::LineStyle::Cut | cc_views::LineStyle::Projection, element, .. }
            if *element == Some(id) =>
        {
            Some((*a - p).dot(dir).max((*b - p).dot(dir)))
        }
        _ => None,
    });
    if matches!(state.project().element(id).map(|e| e.category()), Some(Category::Grid)) {
        return 0.0;
    }
    own.filter(|t| t.is_finite()).fold(0.0, f64::max)
}

/// Temporary dimensions of the single selected element in a plan, from its
/// faces to the faces beside it (#791): walls, beams and grids (from their
/// line) to the nearest parallel linework on each side; columns and
/// components along X and Y; doors and windows along their wall, from
/// their edges.
pub fn temps(state: &AppState, drawing: &Drawing2D) -> Vec<Temp> {
    let [id] = state.selection.iter().copied().collect::<Vec<_>>()[..] else { return Vec::new() };
    let project = state.project();
    let Some(el) = project.element(id) else { return Vec::new() };
    if project.is_pinned(id) {
        return Vec::new();
    }
    // The element's own linework (and its openings') is not a reference.
    let mut skip: BTreeSet<ElementId> = project.hosted_by(id).map(|h| h.id).collect();
    skip.insert(id);
    let mut out = Vec::new();
    // From the face `from` meters along `dir` from `p`.
    let mut probe = |p: DVec2, dir: DVec2, from: f64, skip: &BTreeSet<ElementId>| {
        if let Some(q) = nearest_along(state, drawing, (skip, el.category()), p, dir, from) {
            out.push(Temp { from: p + dir * from, to: q, away: -dir });
        }
    };
    let face = |p: DVec2, dir: DVec2| face_along(state, drawing, id, p, dir);
    match &el.kind {
        ElementKind::Wall(_) | ElementKind::Beam(_) | ElementKind::Grid(_) => {
            let Some((a, b)) = cc_core::wall_ops::line_of(el) else { return out };
            let Some(u) = (b - a).try_normalize() else { return out };
            let mid = (a + b) / 2.0;
            for n in [u.perp(), -u.perp()] {
                probe(mid, n, face(mid, n), &skip);
            }
        }
        ElementKind::Column(c) => {
            for d in [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y] {
                probe(c.position, d, face(c.position, d), &skip);
            }
        }
        ElementKind::Component(c) => {
            for d in [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y] {
                probe(c.position, d, face(c.position, d), &skip);
            }
        }
        ElementKind::Door(h) | ElementKind::Window(h) | ElementKind::Niche(h) | ElementKind::WallOpening(h) => {
            let Some(w) = project.element(h.host).and_then(|e| e.as_wall()) else { return out };
            let Some(u) = (w.end - w.start).try_normalize() else { return out };
            let center = w.start + u * h.offset;
            let half = project.element_type(el.type_id).and_then(|t| t.opening_size()).map_or(0.0, |s| s.0 * 0.5);
            // The host's own faces run along the move; other walls cross it.
            skip.insert(h.host);
            for d in [u, -u] {
                probe(center + d * half, d, 0.0, &skip);
            }
        }
        _ => {}
    }
    // Points: keep the nearest on each axis (left or right, below or above).
    if matches!(el.kind, ElementKind::Column(_) | ElementKind::Component(_)) {
        let mut kept: Vec<Temp> = Vec::new();
        for axis in [DVec2::X, DVec2::Y] {
            let nearest = out
                .iter()
                .filter(|t| t.away.dot(axis).abs() > 0.5)
                .min_by(|x, y| x.from.distance(x.to).total_cmp(&y.from.distance(y.to)));
            kept.extend(nearest.cloned());
        }
        return kept;
    }
    out
}

/// Draw the selection's temporary dimensions and open one for editing
/// when its value is clicked. Returns true when the click was used.
fn selection_temps(
    ui: &Ui,
    resp: &Response,
    painter: &Painter,
    state: &mut AppState,
    view: ViewId,
    xf: &Xf,
    drawing: &Drawing2D,
) -> bool {
    let plan = state
        .project()
        .view(view)
        .is_some_and(|v| matches!(v.kind, ViewKind::FloorPlan { .. } | ViewKind::CeilingPlan { .. }));
    if !plan || state.interaction.drag.is_some() || resp.dragged() {
        return false;
    }
    let ids: Vec<ElementId> = state.selection.iter().copied().collect();
    let pointer = resp.hover_pos();
    let mut clicked = None;
    for t in temps(state, drawing) {
        let (center, size, angle) = crate::tools::temp_measure(painter, xf, t.from, t.to);
        let local = pointer.map(|p| egui::emath::Rot2::from_angle(angle).inverse() * (p - center));
        let over = local.is_some_and(|l| l.x.abs() <= size.x / 2.0 + 4.0 && l.y.abs() <= size.y / 2.0 + 4.0);
        if over {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            painter.rect_stroke(
                egui::Rect::from_center_size(center, size + egui::vec2(8.0, 6.0)),
                3.0,
                egui::Stroke::new(1.0, crate::theme::PALETTE.accent),
                egui::StrokeKind::Middle,
            );
            if resp.clicked() {
                clicked = Some((t, center));
            }
        }
    }
    let Some((t, center)) = clicked else { return false };
    let current = t.from.distance(t.to);
    open(state, view, Target::Offset { ids, dir: t.away, current }, center);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::Document;

    fn sample() -> AppState {
        AppState::new(Document::new(crate::home::sample_project("casa_simples").unwrap()))
    }

    /// A plan view of the sample and a dimension across the first wall that
    /// runs along X, from its start face line to a point 2 m beyond.
    fn plan(state: &AppState) -> ViewId {
        state.project().views.values().find(|v| matches!(v.kind, ViewKind::FloorPlan { .. })).map(|v| v.id).unwrap()
    }

    #[test]
    fn a_free_dimension_just_takes_its_new_value() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id;
        let ty = state.project().default_type(Category::Dimension).unwrap();
        // Far from any linework: nothing is attached.
        let dim = Dimension {
            view,
            a: DVec2::new(100.0, 100.0),
            b: DVec2::new(103.0, 100.0),
            offset: 1.0,
            kind: Default::default(),
            refs: Default::default(),
            locked: None,
            text_only: false,
        };
        let id = state.create_element("dim".into(), level, ty, ElementKind::Dimension(Box::new(dim)));
        state.sync();
        set_dimension_value(&mut state, id, 5.0).unwrap();
        assert!((dimension(&state, id).unwrap().value() - 5.0).abs() < 1e-9);
        assert!(set_dimension_value(&mut state, id, -1.0).is_err());
        assert!(apply_text(&mut state, &Target::Dimension(id), "abc").is_err());
    }

    #[test]
    fn editing_a_dimension_moves_the_column_it_touches() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id;
        let col_ty = state.project().default_type(Category::Column).unwrap();
        let col = cc_core::Column {
            position: DVec2::new(50.0, 50.0),
            rotation_deg: 0.0,
            base_offset: 0.0,
            height: 3.0,
            top: cc_core::WallTop::Unconnected,
            structural: true,
            base_support: Default::default(),
        };
        let cid = state.create_element("col".into(), level, col_ty, ElementKind::Column(col));
        state.sync();
        // The column's plan outline: find a vertical edge of it to measure to.
        let drawing = state.drawing(view).unwrap();
        let edge = drawing
            .prims
            .iter()
            .find_map(|p| match p {
                Prim::Line { a, b, element: Some(e), .. } if *e == cid && (a.x - b.x).abs() < 1e-9 => {
                    Some((*a + *b) / 2.0)
                }
                _ => None,
            })
            .unwrap();
        let ty = state.project().default_type(Category::Dimension).unwrap();
        let a = DVec2::new(edge.x - 4.0, edge.y);
        let dim = Dimension {
            view,
            a,
            b: edge,
            offset: 1.0,
            kind: DimensionKind::Linear { dir: DVec2::X },
            refs: Default::default(),
            locked: None,
            text_only: false,
        };
        let id = state.create_element("dim".into(), level, ty, ElementKind::Dimension(Box::new(dim)));
        state.sync();
        set_dimension_value(&mut state, id, 6.0).unwrap();
        let moved = match &state.project().element(cid).unwrap().kind {
            ElementKind::Column(c) => c.position,
            other => panic!("{other:?}"),
        };
        assert!((moved - DVec2::new(52.0, 50.0)).length() < 1e-9, "{moved}");
        assert!((dimension(&state, id).unwrap().value() - 6.0).abs() < 1e-9);
        // One undo step.
        state.session.doc.undo();
        assert!(
            matches!(&state.project().element(cid).unwrap().kind, ElementKind::Column(c) if c.position == DVec2::new(50.0, 50.0))
        );
    }

    #[test]
    fn placed_dimensions_follow_the_column_they_measure() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id;
        let col_ty = state.project().default_type(Category::Column).unwrap();
        let col = cc_core::Column {
            position: DVec2::new(50.0, 50.0),
            rotation_deg: 0.0,
            base_offset: 0.0,
            height: 3.0,
            top: cc_core::WallTop::Unconnected,
            structural: true,
            base_support: Default::default(),
        };
        let cid = state.create_element("col".into(), level, col_ty, ElementKind::Column(col));
        state.sync();
        let drawing = state.drawing(view).unwrap();
        let edge = drawing
            .prims
            .iter()
            .find_map(|p| match p {
                Prim::Line { a, b, element: Some(e), .. } if *e == cid && (a.x - b.x).abs() < 1e-9 => {
                    Some((*a + *b) / 2.0)
                }
                _ => None,
            })
            .unwrap();
        let dim = Dimension {
            view,
            a: edge - DVec2::new(4.0, 0.0),
            b: edge,
            offset: 1.0,
            kind: DimensionKind::Linear { dir: DVec2::X },
            refs: Default::default(),
            locked: None,
            text_only: false,
        };
        let refs = cc_engine::dimensions::associate(state.project(), &drawing, &dim).refs;
        assert!(refs[0].is_none() && refs[1].is_some_and(|r| r.element() == Some(cid)));
        let ty = state.project().default_type(Category::Dimension).unwrap();
        let id =
            state.create_element("dim".into(), level, ty, ElementKind::Dimension(Box::new(Dimension { refs, ..dim })));
        crate::tools::move_elements(&mut state, &[cid], DVec2::new(1.5, 0.0));
        assert!((dimension(&state, id).unwrap().value() - 5.5).abs() < 1e-9);
        // Editing the value moves the referenced column back.
        set_dimension_value(&mut state, id, 4.0).unwrap();
        assert!(
            matches!(&state.project().element(cid).unwrap().kind, ElementKind::Column(c) if (c.position.x - 50.0).abs() < 1e-9)
        );
    }

    #[test]
    fn angular_dimensions_follow_the_walls_they_measure() {
        let mut state = sample();
        let view = plan(&state);
        let walls: Vec<_> = state.project().walls().map(|(e, w)| (e.id, w.start, w.end)).collect();
        // The wall along y = 0 and the one along x = 0.
        let wx = walls.iter().find(|(_, s, e)| s.y.abs() < 1e-9 && e.y.abs() < 1e-9).unwrap().0;
        let wy = walls.iter().find(|(_, s, e)| s.x.abs() < 1e-9 && e.x.abs() < 1e-9).unwrap().0;
        let drawing = state.drawing(view).unwrap();
        // One cut face line of each.
        let face = |id: ElementId, horizontal: bool| {
            drawing
                .prims
                .iter()
                .find_map(|p| match p {
                    Prim::Line { a, b, element: Some(e), style: cc_views::LineStyle::Cut, .. }
                        if *e == id && ((a.y - b.y).abs() < 1e-9) == horizontal && a.distance(*b) > 1.0 =>
                    {
                        Some((*a, *b))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let (fx, fy) = (face(wx, true), face(wy, false));
        let vertex = DVec2::new(fy.0.x, fx.0.y);
        let a = DVec2::new(vertex.x + 2.0, vertex.y);
        let b = DVec2::new(vertex.x, vertex.y + 2.0);
        let dim = Dimension {
            view,
            a,
            b,
            offset: 1.0,
            kind: DimensionKind::Angular { vertex, rays: Default::default() },
            refs: Default::default(),
            locked: None,
            text_only: false,
        };
        let dim = cc_engine::dimensions::associate(state.project(), &drawing, &dim);
        assert!(dim.refs.iter().all(Option::is_some), "{:?}", dim.refs);
        assert!(matches!(dim.kind, DimensionKind::Angular { rays: [Some(_), Some(_)], .. }));
        let level = state.project().levels[0].id;
        let ty = state.project().default_type(Category::Dimension).unwrap();
        let id = state.create_element("dim".into(), level, ty, ElementKind::Dimension(Box::new(dim)));
        // Move the Y wall (and its face) half a meter along X: the vertex follows.
        crate::tools::move_elements(&mut state, &[wy], DVec2::new(0.5, 0.0));
        let d = dimension(&state, id).unwrap();
        let DimensionKind::Angular { vertex: moved, .. } = d.kind else { panic!("{:?}", d.kind) };
        assert!((moved - vertex - DVec2::new(0.5, 0.0)).length() < 1e-9, "{moved}");
        assert!((d.value().to_degrees() - 90.0).abs() < 1e-9);
    }

    #[test]
    fn elevation_dimensions_between_levels_drive_the_upper_level() {
        let mut state = sample();
        let elevation = state.project().views.values().find(|v| v.projection().is_some()).map(|v| v.id).unwrap();
        let levels: Vec<_> = state.project().levels.iter().map(|l| (l.id, l.elevation)).collect();
        let [(low, z0), (high, z1), ..] = levels[..] else { panic!("the sample has two levels") };
        let drawing = state.drawing(elevation).unwrap();
        // Left of everything drawn, where only the level lines reach.
        let (lo, _) = drawing.bounds().unwrap();
        let x = lo.x + 0.2;
        let dim = Dimension {
            view: elevation,
            // Picked from the upper level down: the upper one still moves.
            a: DVec2::new(x, z1),
            b: DVec2::new(x, z0),
            offset: 0.5,
            kind: DimensionKind::Linear { dir: DVec2::Y },
            refs: Default::default(),
            locked: None,
            text_only: false,
        };
        let dim = cc_engine::dimensions::associate(state.project(), &drawing, &dim);
        let targets: Vec<_> = dim.refs.iter().map(|r| r.map(|r| r.target)).collect();
        assert_eq!(targets, vec![Some(cc_core::RefTarget::Level(high)), Some(cc_core::RefTarget::Level(low))]);
        let ty = state.project().default_type(Category::Dimension).unwrap();
        let id = state.create_element("dim".into(), low, ty, ElementKind::Dimension(Box::new(dim)));
        set_dimension_value(&mut state, id, 3.5).unwrap();
        let upper = state.project().level(high).unwrap().elevation;
        assert!((upper - (z0 + 3.5)).abs() < 1e-9, "{upper}");
        assert_eq!(state.project().level(low).unwrap().elevation, z0);
        assert!((dimension(&state, id).unwrap().value() - 3.5).abs() < 1e-9);
    }

    /// Issue #713: a selected door is measured from its edges, and a typed
    /// value puts that edge at that distance.
    #[test]
    fn a_selected_opening_is_measured_from_its_edges() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id.0;
        let mut wall = |start: [f64; 2], end: [f64; 2]| {
            let args = serde_json::json!({"level": level, "start": start, "end": end, "height": 3.0});
            state.session.execute("wall_create", args).unwrap()["id"].as_u64().unwrap()
        };
        let host = wall([100.0, 100.0], [106.0, 100.0]);
        wall([100.0, 98.0], [100.0, 102.0]);
        wall([106.0, 98.0], [106.0, 102.0]);
        let args = serde_json::json!({"wall": host, "offset": 2.0});
        let door = ElementId(state.session.execute("door_create", args).unwrap()["id"].as_u64().unwrap());
        state.sync();
        state.selection = BTreeSet::from([door]);
        let ty = state.project().element(door).unwrap().type_id;
        let half = state.project().element_type(ty).unwrap().opening_size().unwrap().0 / 2.0;
        let drawing = state.drawing(view).unwrap();
        let found = temps(&state, &drawing);
        assert_eq!(found.len(), 2, "{found:?}");
        let to_start = found.iter().find(|t| t.away.x > 0.5).cloned().unwrap();
        let to_end = found.iter().find(|t| t.away.x < -0.5).unwrap();
        assert!((to_start.from.x - (102.0 - half)).abs() < 1e-9, "{to_start:?}");
        assert!((to_end.from.x - (102.0 + half)).abs() < 1e-9, "{to_end:?}");
        let current = to_start.from.distance(to_start.to);
        let target = Target::Offset { ids: vec![door], dir: to_start.away, current };
        apply_text(&mut state, &target, "1").unwrap();
        let offset = state.project().element(door).and_then(|e| e.as_hosted()).unwrap().offset;
        let edge = 100.0 + offset - half;
        assert!((edge - to_start.to.x - 1.0).abs() < 1e-6, "{edge}");
    }

    #[test]
    fn a_selected_column_shows_editable_distances() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id;
        let col_ty = state.project().default_type(Category::Column).unwrap();
        // Inside the house, away from its walls.
        let walls: Vec<_> = state.project().walls().map(|(_, w)| (w.start, w.end)).collect();
        let lo = walls.iter().fold(DVec2::splat(f64::MAX), |m, (a, b)| m.min(*a).min(*b));
        let at = lo + DVec2::new(1.3, 1.7);
        let col = cc_core::Column {
            position: at,
            rotation_deg: 0.0,
            base_offset: 0.0,
            height: 3.0,
            top: cc_core::WallTop::Unconnected,
            structural: true,
            base_support: Default::default(),
        };
        let cid = state.create_element("col".into(), level, col_ty, ElementKind::Column(col));
        state.sync();
        state.selection = BTreeSet::from([cid]);
        let drawing = state.drawing(view).unwrap();
        let temps = temps(&state, &drawing);
        assert_eq!(temps.len(), 2, "{temps:?}");
        let along_x = temps.iter().find(|t| t.away.x.abs() > 0.5).cloned().unwrap();
        let current = along_x.from.distance(along_x.to);
        let target = Target::Offset { ids: vec![cid], dir: along_x.away, current };
        apply_text(&mut state, &target, "2").unwrap();
        state.sync();
        let moved = match &state.project().element(cid).unwrap().kind {
            ElementKind::Column(c) => c.position,
            other => panic!("{other:?}"),
        };
        // Its face stands there, half its width before its center.
        let half = (at - along_x.from).dot(along_x.away);
        assert!(half > 0.05, "{along_x:?}");
        assert!(((moved - along_x.to).dot(along_x.away) - half - 2.0).abs() < 1e-9, "{moved}");
    }

    /// Issue #791: both ends of a selected element's distances are faces,
    /// not its axis at one end and a face at the other.
    #[test]
    fn a_selected_element_is_measured_from_its_faces() {
        let mut state = sample();
        let view = plan(&state);
        let level = state.project().levels[0].id.0;
        let mut wall = |x: f64| {
            let args = serde_json::json!({"level": level, "start": [x, 100.0], "end": [x, 106.0], "height": 3.0});
            ElementId(state.session.execute("wall_create", args).unwrap()["id"].as_u64().unwrap())
        };
        let (left, middle, right) = (wall(100.0), wall(103.0), wall(107.0));
        state.sync();
        let x_faces = |state: &AppState, id: ElementId| {
            let xs: Vec<f64> = state.session.geom().walls[&id].footprint().iter().map(|p| p.x).collect();
            (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max))
        };
        let (l, m, r) = (x_faces(&state, left), x_faces(&state, middle), x_faces(&state, right));
        assert!(m.1 - m.0 > 0.05);
        state.selection = BTreeSet::from([middle]);
        let drawing = state.drawing(view).unwrap();
        let found = temps(&state, &drawing);
        assert_eq!(found.len(), 2, "{found:?}");
        let to_left = found.iter().find(|t| t.away.x > 0.5).cloned().unwrap();
        let to_right = found.iter().find(|t| t.away.x < -0.5).unwrap();
        for (got, face) in [(to_left.from, m.0), (to_left.to, l.1), (to_right.from, m.1), (to_right.to, r.0)] {
            assert!((got.x - face).abs() < 1e-6, "{found:?} {face}");
        }
        // The value typed is the clear distance between the faces.
        let current = to_left.from.distance(to_left.to);
        let target = Target::Offset { ids: vec![middle], dir: to_left.away, current };
        apply_text(&mut state, &target, "2").unwrap();
        state.sync();
        assert!((x_faces(&state, middle).0 - l.1 - 2.0).abs() < 1e-6);
    }
}
