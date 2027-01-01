//! The section box of a 3D view on screen: its edges drawn over the image
//! and, with the Select tool, a grip in the middle of each side that a drag
//! moves along the side's normal (see [`cc_core::section_box`]). The cut
//! follows the drag live; the box is set when the drag ends, one undo step.

use crate::modify3d::Frame;
use crate::paint::{HIGHLIGHT, PREVIEW};
use cc_core::ViewId;
use cc_core::section_box::{BoxSide, SectionBox};
use egui::{Color32, Painter, Pos2, Response, Stroke, Ui};

/// The box's edges.
const INK: Color32 = Color32::from_rgb(70, 110, 170);
/// How near a grip the pointer picks it, points.
const GRIP_PX: f32 = 9.0;
/// The grips' radius, points.
const GRIP_RADIUS: f32 = 5.0;

/// A side being dragged: which, the box when the drag started, and where
/// the pointer pressed.
#[derive(Debug, Clone, Copy)]
struct Held {
    side: BoxSide,
    start: SectionBox,
    origin: Pos2,
}

/// What the pointer did with the box this frame.
#[derive(Default)]
pub struct Input {
    /// A grip is dragged: no orbit, pick or selection box.
    pub taking: bool,
    /// The box as dragged, for the renderer and the outline.
    pub preview: Option<SectionBox>,
    /// The drag ended: the side moved and how far (meters, out of the box).
    pub set: Option<(BoxSide, f64)>,
}

/// A side's name, as `section_box_set` takes it.
pub fn side_name(side: BoxSide) -> &'static str {
    match side {
        BoxSide::Left => "left",
        BoxSide::Right => "right",
        BoxSide::Front => "front",
        BoxSide::Back => "back",
        BoxSide::Bottom => "bottom",
        BoxSide::Top => "top",
    }
}

fn drag_id(view: ViewId) -> egui::Id {
    egui::Id::new(("section_box_grip", view.0))
}

/// The grips on screen: the middle of each side in front of the camera.
fn grips(b: &SectionBox, frame: &Frame) -> Vec<(BoxSide, Pos2)> {
    BoxSide::ALL.iter().filter_map(|s| frame.screen(b.side_center(*s)).map(|p| (*s, p))).collect()
}

/// The side whose grip is nearest `p`, within reach.
fn grip_at(grips: &[(BoxSide, Pos2)], p: Pos2) -> Option<BoxSide> {
    grips
        .iter()
        .map(|(s, g)| (*s, g.distance(p)))
        .filter(|(_, d)| *d <= GRIP_PX)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s)
}

/// How far, in meters along the side's outward normal, the pointer moved
/// from `origin` to `at`: the screen motion projected on the normal as the
/// side's middle shows it.
fn offset_on_screen(b: &SectionBox, side: BoxSide, frame: &Frame, origin: Pos2, at: Pos2) -> Option<f64> {
    let c = b.side_center(side);
    let (s0, s1) = (frame.screen(c)?, frame.screen(c + b.side_normal(side))?);
    let per_meter = s1 - s0;
    let len2 = per_meter.length_sq();
    // A side seen edge-on along its normal gives no direction to drag in.
    if len2 < 1.0 {
        return None;
    }
    let moved = at - origin;
    let meters = f64::from(moved.dot(per_meter) / len2);
    meters.is_finite().then_some(meters)
}

/// Read the pointer over the box of 3D view `view` (active, with the
/// Select tool `select`): a grip pressed starts a drag, held it previews
/// the box, released it sets it.
pub fn input(ui: &Ui, resp: &Response, view: ViewId, b: &SectionBox, frame: &Frame, select: bool) -> Input {
    let mut out = Input::default();
    if !select {
        return out;
    }
    let id = drag_id(view);
    let mut held: Option<Held> = ui.data(|d| d.get_temp(id));
    if held.is_none()
        && resp.drag_started_by(egui::PointerButton::Primary)
        && let Some(origin) = ui.input(|i| i.pointer.press_origin())
        && let Some(side) = grip_at(&grips(b, frame), origin)
    {
        let h = Held { side, start: *b, origin };
        ui.data_mut(|d| d.insert_temp(id, h));
        held = Some(h);
    }
    if let Some(h) = held {
        out.taking = true;
        let at = resp.interact_pointer_pos().or(resp.hover_pos()).unwrap_or(h.origin);
        let offset = offset_on_screen(&h.start, h.side, frame, h.origin, at).unwrap_or(0.0);
        let next = h.start.with_side_moved(h.side, offset);
        out.preview = Some(next).filter(SectionBox::is_valid);
        let done = resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down());
        if done {
            ui.data_mut(|d| d.remove::<Held>(id));
            if offset.abs() > 1e-6 && out.preview.is_some() {
                out.set = Some((h.side, offset));
            }
        }
        return out;
    }
    if resp.hover_pos().and_then(|p| grip_at(&grips(b, frame), p)).is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    out
}

/// Draw the box over the 3D image: its twelve edges and, with the Select
/// tool, its grips (the one dragged highlighted, with its offset).
pub fn paint(painter: &Painter, view: ViewId, b: &SectionBox, frame: &Frame, select: bool, input: &Input) {
    let shown = input.preview.unwrap_or(*b);
    let corners = shown.corners();
    let stroke = if input.preview.is_some() { Stroke::new(1.5, PREVIEW) } else { Stroke::new(1.2, INK) };
    for (i, j) in SectionBox::EDGES {
        if let Some((a, c)) = frame.segment(corners[i], corners[j]) {
            painter.line_segment([a, c], stroke);
        }
    }
    if !select {
        return;
    }
    let dragged = painter.ctx().data(|d| d.get_temp::<Held>(drag_id(view)));
    for (side, p) in grips(&shown, frame) {
        let active = dragged.is_some_and(|h| h.side == side);
        let fill = if active { HIGHLIGHT } else { Color32::WHITE };
        painter.circle(p, GRIP_RADIUS, fill, Stroke::new(1.2, INK));
    }
    if let (Some(next), Some(p)) = (input.preview, painter.ctx().pointer_hover_pos()) {
        let size = next.half * 2.0;
        crate::tools::label(painter, p, format!("{:.2} × {:.2} × {:.2} m", size.x, size.y, size.z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::CameraState;
    use glam::DVec3;

    #[test]
    fn dragging_along_a_side_moves_it_by_the_meters_shown() {
        let b = SectionBox::from_corners(DVec3::ZERO, DVec3::new(4.0, 4.0, 3.0));
        let camera =
            CameraState { target: b.center, yaw_deg: 0.0, pitch_deg: 0.0, distance: 20.0, ..Default::default() };
        let frame = Frame::new(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0)), camera);
        let top = b.side_center(BoxSide::Top);
        let (s0, s1) = (frame.screen(top).unwrap(), frame.screen(top + DVec3::Z).unwrap());
        let offset = offset_on_screen(&b, BoxSide::Top, &frame, s0, s1).unwrap();
        assert!((offset - 1.0).abs() < 1e-3, "{offset}");
        // Looking straight along +Y, the back side is seen edge-on along its normal.
        assert!(offset_on_screen(&b, BoxSide::Back, &frame, s0, s1).is_none());
        assert_eq!(grip_at(&grips(&b, &frame), s0), Some(BoxSide::Top));
    }
}
