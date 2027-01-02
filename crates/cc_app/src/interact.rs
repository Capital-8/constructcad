//! The Interact tool: a click on a placed component runs its default action
//! (the engine's `component_interact`), so a door swings, a drawer slides or
//! a light turns on where it stands, in a 2D view or a 3D view, without its
//! properties being edited. A component's actions are made in its editor
//! (see [`crate::component_env`]) and are also buttons in its properties.

use crate::paint::Xf;
use crate::state::AppState;
use crate::t;
use crate::tools::Tool;
use cc_core::{ElementId, ElementKind, TypeData};
use cc_views::Drawing2D;
use egui::{Painter, Response, Ui};

/// How close to a component's linework a click must be, in pixels.
const REACH: f64 = 6.0;

/// Start the tool.
pub fn start(state: &mut AppState) {
    state.set_tool(Tool::Interact);
    state.message = t!("hint-interact");
}

/// How many actions the placed component `id` has (`None`: not a component).
pub fn actions_of(state: &AppState, id: ElementId) -> Option<usize> {
    let p = state.project();
    let e = p.element(id)?;
    let ElementKind::Component(_) = &e.kind else { return None };
    match p.element_type(e.type_id).map(|t| &t.data) {
        Some(TypeData::Component { def, .. }) => Some(def.actions.len()),
        _ => None,
    }
}

/// A click on `picked` (what was under the pointer) and, when it is known,
/// its `piece`: a component runs the action of that piece (see
/// [`cc_core::ComponentDef::action_for`]); anything else says why nothing
/// happened.
pub fn click(state: &mut AppState, picked: Option<ElementId>, piece: Option<String>) {
    let Some(id) = picked else { return };
    match actions_of(state, id) {
        Some(n) if n > 0 => {
            let command =
                cc_engine::commands::component_script::ComponentInteract { element: id.0, action: None, piece };
            if let Some(out) = crate::actions::run_command(state, command) {
                let action = out["action"].as_str().unwrap_or_default().to_string();
                state.message = t!("msg-interacted", "action" => action);
            }
        }
        Some(_) => state.message = t!("msg-no-actions"),
        None => state.message = t!("msg-interact-component"),
    }
}

/// The name of the piece of component `id` that `ray` meets (or passes within `reach` of).
pub fn piece_of(state: &AppState, id: ElementId, ray: cc_geom::Ray, reach: f64) -> Option<String> {
    let p = state.project();
    let e = p.element(id)?;
    let Some(TypeData::Component { def, .. }) = p.element_type(e.type_id).map(|t| &t.data) else { return None };
    // Only a component with actions of its pieces needs to know.
    if def.actions.iter().all(|a| a.piece.is_empty()) {
        return None;
    }
    let item = cc_geom::piece_at(p, e, ray, reach)?;
    def.items.get(item).map(|i| i.name.clone())
}

/// The ray of a point of a 2D view into the model.
fn sight(view: &cc_core::View, p: glam::DVec2) -> cc_geom::Ray {
    /// Far outside any model.
    const AWAY: f64 = 1e4;
    match cc_views::view_frame(view) {
        Some(frame) => {
            let (origin, dir) = frame.ray(p);
            // A section sees only what lies behind its plane; an elevation all of it.
            let back = if frame.near.is_some() || frame.eye.is_some() { 0.0 } else { AWAY };
            cc_geom::Ray { origin: origin - dir * back, dir }
        }
        None => cc_geom::Ray { origin: p.extend(AWAY), dir: -glam::DVec3::Z },
    }
}

/// The tool in a 2D view: the component under the pointer that has an
/// action is lit and takes a hand cursor; a click runs its action.
pub fn tool(
    ui: &Ui,
    resp: &Response,
    painter: &Painter,
    state: &mut AppState,
    view: &cc_core::View,
    xf: &Xf,
    drawing: &Drawing2D,
) {
    let at = |pos: egui::Pos2| drawing.hit_test(xf.to_world(pos), REACH / xf.scale);
    if let Some(id) = resp.hover_pos().and_then(at)
        && actions_of(state, id).is_some_and(|n| n > 0)
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let lit = std::collections::BTreeSet::from([id]);
        crate::modify::paint_ghost(painter, xf, drawing, &lit, &cc_core::PlanTransform::IDENTITY);
    }
    if resp.clicked() {
        let pos = resp.interact_pointer_pos();
        let picked = pos.and_then(at);
        let ray = pos.map(|p| sight(view, xf.to_world(p)));
        let piece = picked.zip(ray).and_then(|(id, ray)| piece_of(state, id, ray, REACH / xf.scale));
        click(state, picked, piece);
    }
}
