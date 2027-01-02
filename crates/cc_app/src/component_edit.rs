//! Editing finished pieces in the component environment (issue #716): a
//! picked piece is dragged, its faces by their handles, and moved, copied or
//! mirrored by tools; and each view's visual style and section. The model is
//! changed by the engine's `component_piece_*` commands.

use crate::component_env::{EnvTool, Pick, component, set_tool, type_ref};
use crate::component_sketch::{coordinate, snap};
use crate::paint::Xf;
use crate::state::AppState;
use crate::t;
use crate::theme::PALETTE;
use cc_core::{ComponentDef, PlaneAxis, VisualStyle};
use cc_engine::commands::component_piece::ExprArg;
use cc_engine::commands::component_transform as cmd;
use cc_views::{ComponentLook, ComponentView, ComponentViewKind};
use egui::{Color32, Stroke, Ui};
use glam::DVec2;

/// Half the size of a face's handle, screen points.
const HANDLE: f32 = 6.0;

/// The styles a view of the environment takes.
const STYLES: [VisualStyle; 3] = [VisualStyle::Wireframe, VisualStyle::HiddenLine, VisualStyle::Shaded];

/// How one view shows the pieces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewLook {
    /// `None`: shaded in 3D, the wireframe elsewhere.
    pub style: Option<VisualStyle>,
    /// The reference plane the view is a section at.
    pub cut: Option<String>,
}

impl ViewLook {
    fn style(&self, kind: ComponentViewKind) -> VisualStyle {
        self.style.unwrap_or(match kind {
            ComponentViewKind::ThreeD => VisualStyle::Shaded,
            _ => VisualStyle::Wireframe,
        })
    }

    /// As the view draws it: the plane where `def` has it now (a plane
    /// deleted since cuts nothing).
    pub fn resolved(&self, def: &ComponentDef, kind: ComponentViewKind) -> ComponentLook {
        let cut = self
            .cut
            .as_ref()
            .filter(|name| cut_planes(def, kind).contains(name))
            .and_then(|name| def.scope(&Default::default(), &[]).get(name));
        ComponentLook { style: self.style(kind), cut }
    }
}

/// The planes a view can be a section at: those parallel to it.
fn cut_planes(def: &ComponentDef, kind: ComponentViewKind) -> Vec<String> {
    let Some(view) = kind.plane() else { return Vec::new() };
    def.all_ref_planes().into_iter().filter(|p| p.axis.in_view(view).is_none()).map(|p| p.name.clone()).collect()
}

/// What is being dragged in a view.
#[derive(Debug, Clone, PartialEq)]
pub struct Drag {
    view: ComponentViewKind,
    from: DVec2,
    /// A face of the piece, by its axis and where it stands; the whole piece without one.
    face: Option<(PlaneAxis, f64)>,
}

/// A handle of the picked piece: the face it drags, its place in the view
/// and the way out of the piece.
#[derive(Debug, Clone, PartialEq)]
pub struct Handle {
    pub face: (PlaneAxis, f64),
    pub at: DVec2,
    pub out: DVec2,
}

/// The handles of piece `index` in a view: one on each face seen edge-on.
pub fn handles(def: &ComponentDef, view: &ComponentView, kind: ComponentViewKind, index: usize) -> Vec<Handle> {
    let Some(plane) = kind.plane() else { return Vec::new() };
    let Some((_, edges)) = view.pieces.iter().find(|(i, _)| *i == index) else { return Vec::new() };
    let Some((lo, hi)) = bounds(edges) else { return Vec::new() };
    let middle = (lo + hi) / 2.0;
    cmd::piece_faces(def, index)
        .into_iter()
        .filter_map(|(axis, at)| {
            let vertical = axis.in_view(plane)?;
            let on = |p: DVec2| ((if vertical { p.x } else { p.y }) - at).abs() < 1e-5;
            let (a, b) = edges
                .iter()
                .filter(|(a, b)| on(*a) && on(*b))
                .max_by(|p, q| p.0.distance(p.1).total_cmp(&q.0.distance(q.1)))?;
            let place = (*a + *b) / 2.0;
            let out = if vertical {
                DVec2::new(if place.x < middle.x { -1.0 } else { 1.0 }, 0.0)
            } else {
                DVec2::new(0.0, if place.y < middle.y { -1.0 } else { 1.0 })
            };
            Some(Handle { face: (axis, at), at: place, out })
        })
        .collect()
}

fn bounds(edges: &[(DVec2, DVec2)]) -> Option<(DVec2, DVec2)> {
    edges
        .iter()
        .flat_map(|(a, b)| [*a, *b])
        .fold(None, |b: Option<(DVec2, DVec2)>, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))
}

/// The piece picked, if it is one.
pub fn picked(state: &AppState) -> Option<usize> {
    match state.component_env.as_ref()?.pick {
        Some(Pick::Piece(i)) => Some(i),
        _ => None,
    }
}

/// Move piece `index` by `by` in a view, or add a copy there, which is then picked.
fn move_piece(state: &mut AppState, index: usize, kind: ComponentViewKind, by: DVec2, copy: bool) {
    let Some(plane) = kind.plane() else { return };
    let d = plane.point(by.x, by.y, 0.0);
    let command = cmd::ComponentPieceMove {
        type_ref: type_ref(state),
        pieces: vec![index],
        dx: crate::tools::round_fine(d.x),
        dy: crate::tools::round_fine(d.y),
        dz: crate::tools::round_fine(d.z),
        copy,
    };
    let done = crate::actions::run_command(state, command);
    pick_made(state, done);
}

/// Pick the piece a command made or changed.
fn pick_made(state: &mut AppState, done: Option<serde_json::Value>) {
    if let Some(i) = done.and_then(|v| v["pieces"][0].as_u64())
        && let Some(env) = state.component_env.as_mut()
    {
        env.pick = Some(Pick::Piece(i as usize));
    }
}

/// The dragging of the picked piece and the tools that change it in one
/// view. `true` when the view's pointer is theirs.
#[allow(clippy::too_many_arguments)]
pub fn canvas(
    ui: &Ui,
    resp: &egui::Response,
    painter: &egui::Painter,
    state: &mut AppState,
    view: &ComponentView,
    kind: ComponentViewKind,
    xf: &Xf,
    tol: f64,
) -> bool {
    let Some(env) = state.component_env.as_ref() else { return false };
    let hover = resp.hover_pos().map(|p| xf.to_world(p));
    let clicked = resp.clicked_by(egui::PointerButton::Primary);
    let tool = env.tool.clone();
    match tool {
        EnvTool::Select => drag(ui, resp, painter, state, view, kind, xf),
        EnvTool::MovePiece { copy, first } => {
            let Some(index) = picked(state) else {
                set_tool(state, EnvTool::Select);
                return true;
            };
            let Some(p) = hover.filter(|_| kind.plane().is_some()).map(|p| snap(view, p, tol).0) else { return true };
            match first {
                Some((k, from)) if k == kind => {
                    ghost(painter, view, index, xf, p - from);
                    painter.line_segment([xf.to_screen(from), xf.to_screen(p)], Stroke::new(1.0, PALETTE.accent));
                    if clicked {
                        move_piece(state, index, kind, p - from, copy);
                        set_tool(state, EnvTool::Select);
                    }
                }
                _ if clicked => set_tool(state, EnvTool::MovePiece { copy, first: Some((kind, p)) }),
                _ => {}
            }
            true
        }
        EnvTool::MirrorPiece { copy } => {
            let Some(index) = picked(state) else {
                set_tool(state, EnvTool::Select);
                return true;
            };
            let plane = hover.and_then(|p| crate::component_env::plane_at(view, p, tol));
            if let (true, Some(plane)) = (clicked, plane) {
                let command = cmd::ComponentPieceMirror {
                    type_ref: type_ref(state),
                    pieces: vec![index],
                    plane: Some(plane),
                    copy,
                    ..Default::default()
                };
                let done = crate::actions::run_command(state, command);
                if done.is_some() {
                    set_tool(state, EnvTool::Select);
                }
                pick_made(state, done);
            }
            true
        }
        _ => false,
    }
}

/// Piece `index` as it would stand moved `by`.
fn ghost(painter: &egui::Painter, view: &ComponentView, index: usize, xf: &Xf, by: DVec2) {
    for (a, b) in view.pieces.iter().filter(|(i, _)| *i == index).flat_map(|(_, edges)| edges) {
        let stroke = Stroke::new(1.5, PALETTE.accent.gamma_multiply(0.7));
        painter.line_segment([xf.to_screen(*a + by), xf.to_screen(*b + by)], stroke);
    }
}

/// How far a drag went, written by the pointer.
fn measure(painter: &egui::Painter, at: egui::Pos2, text: String) {
    let font = egui::FontId::proportional(12.0);
    painter.text(at + egui::vec2(12.0, -12.0), egui::Align2::LEFT_BOTTOM, text, font, PALETTE.accent);
}

fn drag(
    ui: &Ui,
    resp: &egui::Response,
    painter: &egui::Painter,
    state: &mut AppState,
    view: &ComponentView,
    kind: ComponentViewKind,
    xf: &Xf,
) -> bool {
    let (Some(index), Some((_, def)), true) = (picked(state), component(state), kind.plane().is_some()) else {
        return false;
    };
    let handles = handles(&def, view, kind, index);
    let shown = |h: &Handle| xf.to_screen(h.at) + egui::vec2(h.out.x as f32, -h.out.y as f32) * (HANDLE + 3.0);
    #[cfg(test)]
    ui.ctx().data_mut(|d| {
        let places: Vec<(PlaneAxis, f64, egui::Pos2)> =
            handles.iter().map(|h| (h.face.0, h.face.1, shown(h))).collect();
        d.insert_temp(egui::Id::new(("comp-handles", kind as u8)), places);
    });
    let under = |p: egui::Pos2| {
        let near = |h: &&Handle| shown(h).distance(p) <= HANDLE + 3.0;
        handles.iter().filter(near).min_by(|a, b| shown(a).distance(p).total_cmp(&shown(b).distance(p)))
    };
    let current = state.component_env.as_ref().and_then(|e| e.drag.clone()).filter(|d| d.view == kind);
    let hovered = resp.hover_pos().and_then(under);
    for h in &handles {
        let on = hovered == Some(h) || current.as_ref().is_some_and(|d| d.face == Some(h.face));
        paint_handle(painter, shown(h), h.out, if on { PALETTE.accent } else { PALETTE.paper });
    }
    let inside = |p: DVec2| {
        let edges = view.pieces.iter().find(|(i, _)| *i == index).map(|(_, e)| e.as_slice()).unwrap_or_default();
        let margin = DVec2::splat(6.0 / xf.scale);
        bounds(edges).is_some_and(|(lo, hi)| p.cmpge(lo - margin).all() && p.cmple(hi + margin).all())
    };
    let Some(current) = current else {
        if let Some(h) = hovered {
            ui.ctx().set_cursor_icon(match h.out.x.abs() > 0.5 {
                true => egui::CursorIcon::ResizeHorizontal,
                false => egui::CursorIcon::ResizeVertical,
            });
        }
        let start =
            ui.input(|i| i.pointer.press_origin()).filter(|_| resp.drag_started_by(egui::PointerButton::Primary));
        if let Some(start) = start {
            let from = xf.to_world(start);
            let face = under(start).map(|h| h.face);
            if (face.is_some() || inside(from))
                && let Some(env) = state.component_env.as_mut()
            {
                env.drag = Some(Drag { view: kind, from, face });
                ui.ctx().request_repaint();
                return true;
            }
        }
        // A click on a handle is not a pick of what lies under it.
        return hovered.is_some();
    };
    let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) else { return true };
    let tol = 6.0 / xf.scale;
    let to = xf.to_world(pointer);
    let released = resp.drag_stopped_by(egui::PointerButton::Primary);
    if !released && !resp.dragged_by(egui::PointerButton::Primary) {
        // The button was let go elsewhere.
        if let Some(env) = state.component_env.as_mut() {
            env.drag = None;
        }
        return true;
    }
    match current.face {
        Some((axis, at)) => {
            let along_u = kind.plane().and_then(|p| axis.in_view(p)).unwrap_or(true);
            let pos = snap(view, to, tol).0;
            let value = if along_u { pos.x } else { pos.y };
            let edges = view.pieces.iter().find(|(i, _)| *i == index).map(|(_, e)| e.as_slice()).unwrap_or_default();
            if let Some((lo, hi)) = bounds(edges) {
                let line = if along_u {
                    [DVec2::new(value, lo.y), DVec2::new(value, hi.y)]
                } else {
                    [DVec2::new(lo.x, value), DVec2::new(hi.x, value)]
                };
                painter.line_segment(line.map(|p| xf.to_screen(p)), Stroke::new(2.0, PALETTE.accent));
            }
            measure(painter, pointer, cc_views::format::length(value - at));
            if released && (value - at).abs() > 1e-9 {
                let command = cmd::ComponentPieceStretch {
                    type_ref: type_ref(state),
                    index,
                    axis: cmd::axis_name(axis).into(),
                    from: at,
                    to: ExprArg::Text(coordinate(view, value, along_u)),
                };
                crate::actions::run_command(state, command);
            }
        }
        None => {
            let round = |v: f64| crate::tools::round_fine(v);
            let by = to - current.from;
            let by = DVec2::new(round(by.x), round(by.y));
            let copy = ui.input(|i| i.modifiers.command);
            ghost(painter, view, index, xf, by);
            ui.ctx().set_cursor_icon(if copy { egui::CursorIcon::Copy } else { egui::CursorIcon::Move });
            measure(
                painter,
                pointer,
                format!("{}; {}", cc_views::format::length(by.x), cc_views::format::length(by.y)),
            );
            if released && by.length() > 1e-9 {
                move_piece(state, index, kind, by, copy);
            }
        }
    }
    if released && let Some(env) = state.component_env.as_mut() {
        env.drag = None;
    }
    true
}

/// A triangle pointing out of the piece.
fn paint_handle(painter: &egui::Painter, at: egui::Pos2, out: DVec2, fill: Color32) {
    let out = egui::vec2(out.x as f32, -out.y as f32);
    let side = out.rot90() * HANDLE;
    let points = vec![at + out * HANDLE, at + side - out * (HANDLE * 0.5), at - side - out * (HANDLE * 0.5)];
    painter.add(egui::Shape::convex_polygon(points, fill, Stroke::new(1.5, PALETTE.accent)));
}

/// The visual style of a view and the plane it is a section at, over its corner.
pub fn view_controls(ui: &mut Ui, state: &mut AppState, kind: ComponentViewKind, rect: egui::Rect) {
    let Some((_, def)) = component(state) else { return };
    let Some(env) = state.component_env.as_mut() else { return };
    let look = env.looks.entry(kind as u8).or_default();
    let area = egui::Rect::from_min_size(rect.min + egui::vec2(6.0, 6.0), egui::vec2(rect.width() - 12.0, 24.0));
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(area).layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            // Over the drawing: what lies under them does not show through.
            let widgets = &mut ui.visuals_mut().widgets;
            for w in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
                w.weak_bg_fill = PALETTE.paper;
                w.fg_stroke.color = Color32::BLACK;
            }
            let mut style = look.style(kind);
            egui::ComboBox::from_id_salt(("comp-view-style", kind as u8))
                .width(110.0)
                .selected_text(crate::i18n::tr(style.key()))
                .show_ui(ui, |ui| {
                    for s in STYLES {
                        ui.selectable_value(&mut style, s, crate::i18n::tr(s.key()));
                    }
                })
                .response
                .on_hover_text(t!("prop-visual-style"));
            if style != look.style(kind) {
                look.style = Some(style);
            }
            let planes = cut_planes(&def, kind);
            if planes.is_empty() {
                return;
            }
            let shown = match look.cut.as_ref().filter(|c| planes.contains(c)) {
                Some(name) => t!("comp-view-cut", "plane" => name.as_str()),
                None => t!("comp-view-uncut"),
            };
            egui::ComboBox::from_id_salt(("comp-view-cut", kind as u8))
                .width(130.0)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut look.cut, None, t!("comp-view-uncut"));
                    for name in planes {
                        let label = t!("comp-view-cut", "plane" => name.as_str());
                        ui.selectable_value(&mut look.cut, Some(name), label);
                    }
                })
                .response
                .on_hover_text(t!("comp-view-cut-tip"));
        },
    );
}
