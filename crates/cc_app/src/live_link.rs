//! The app's end of the live link ([`cc_engine::live`]): while the
//! preference is on, the app listens for `ccad mcp` (an AI agent's MCP
//! server) and runs the commands it sends in the open project, between
//! frames, so the user sees each change as it is made. The agent can also
//! read what the user sees ([`context`]: the active view, the selection).
//!
//! Edits wait for a quiet moment: they are refused, with the reason, while a
//! dialog whose Cancel undoes its edits is open, a component is being edited,
//! a macro is being recorded or a long task runs. A `macro_run` (a whole job)
//! waits in line instead, the oldest first, for as long as its `wait` says,
//! and is dropped if its client goes or another project is opened meanwhile
//! ([`Queue`]). Commands that replace the
//! project (new, open, import) are refused while it has unsaved changes.

use crate::state::AppState;
use crate::t;
use cc_engine::live::{Request, Server, Waker};
use cc_engine::{CommandKind, EngineError, ErrorCode};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Requests answered in one frame at most (the rest wait for the next).
const PER_FRAME: usize = 64;
/// Elements of the selection listed by [`context`] at most.
const MAX_SELECTION: usize = 500;
/// The command that waits in line while the app is busy.
const JOB: &str = "macro_run";
/// How long a job waits when it does not say, and at most, in seconds.
const WAIT: f64 = 30.0;
const MAX_WAIT: f64 = 600.0;
/// Jobs waiting at most; more are refused as other edits are.
const MAX_WAITING: usize = 256;
/// How often the line is looked at while nothing else draws a frame.
const RECHECK: Duration = Duration::from_millis(250);
/// The commands that replace the open project.
const REPLACING: [&str; 4] = ["project_new", "project_open", "ifc_import", "rvt_import"];

/// The listening side, kept by the app across documents.
#[derive(Default)]
pub struct Link {
    server: Option<Server>,
    /// Starting failed (no data folder, no port): not retried every frame.
    failed: bool,
    queue: Queue,
}

/// A job waiting for the app to be free.
struct Waiting {
    request: Request,
    since: Instant,
    wait: Duration,
    /// The document it was sent to ([`AppState::generation`]).
    generation: u64,
}

/// The jobs waiting for the app to be free, the oldest first.
#[derive(Default)]
struct Queue(VecDeque<Waiting>);

impl Queue {
    /// Answer `request`, or put it in line when it is a job and the app is busy.
    fn take(&mut self, state: &mut AppState, request: Request, now: Instant) {
        let wait = if busy(state).is_some() { job_wait(&request) } else { None };
        match wait {
            Some(wait) if self.0.len() < MAX_WAITING => {
                self.0.push_back(Waiting { request, since: now, wait, generation: state.generation });
            }
            _ => {
                let answer = answer(state, &request.method, request.params.clone());
                request.answer(answer);
            }
        }
    }

    /// Drop the jobs that can no longer run and, while the app is free, run
    /// the others in order (at most [`PER_FRAME`]).
    fn advance(&mut self, state: &mut AppState, now: Instant) {
        for waiting in std::mem::take(&mut self.0) {
            if waiting.request.is_abandoned() {
                continue;
            }
            let refused = if waiting.generation != state.generation {
                Some("another project was opened in ConstructCraft while it waited in line.".to_string())
            } else {
                busy(state).filter(|_| now.saturating_duration_since(waiting.since) >= waiting.wait).map(|why| {
                    format!("it waited {} s in line and the app is still busy: {why}", waiting.wait.as_secs())
                })
            };
            match refused {
                Some(why) => waiting
                    .request
                    .answer(Err(EngineError::new(ErrorCode::Rejected, format!("{JOB} was not run: {why}")))),
                None => self.0.push_back(waiting),
            }
        }
        for _ in 0..PER_FRAME {
            // A job may make the app busy, or open another project.
            if busy(state).is_some() || self.0.front().is_none_or(|w| w.generation != state.generation) {
                break;
            }
            let Some(waiting) = self.0.pop_front() else { break };
            let answer = answer(state, &waiting.request.method, waiting.request.params.clone());
            waiting.request.answer(answer);
        }
    }
}

/// How long `request` may wait in line; `None` when it does not wait.
fn job_wait(request: &Request) -> Option<Duration> {
    if request.method != "execute" || request.params.get("name").and_then(Value::as_str) != Some(JOB) {
        return None;
    }
    let seconds = request.params.pointer("/args/wait").and_then(Value::as_f64).unwrap_or(WAIT);
    (seconds > 0.0).then(|| Duration::from_secs_f64(seconds.min(MAX_WAIT)))
}

impl Link {
    /// Listen while `on` (the preference), stop otherwise.
    pub fn follow(&mut self, ctx: &egui::Context, on: bool) {
        if !on {
            self.server = None;
            // Dropped unanswered: their clients get an error.
            self.queue = Queue::default();
            self.failed = false;
            return;
        }
        if self.server.is_some() || self.failed {
            return;
        }
        let Some(dir) = cc_engine::live::default_dir() else {
            self.failed = true;
            return;
        };
        let ctx = ctx.clone();
        let waker: Waker = std::sync::Arc::new(move || ctx.request_repaint());
        match Server::start(&dir, waker) {
            Ok(server) => self.server = Some(server),
            Err(e) => {
                log::warn!("live link: cannot listen: {e}");
                self.failed = true;
            }
        }
    }

    /// Answer the requests waiting; the number of agents connected goes to
    /// `state.live_clients` for the status bar.
    pub fn poll(&mut self, ctx: &egui::Context, state: &mut AppState) {
        let Some(server) = &self.server else {
            state.live_clients = 0;
            return;
        };
        // Jobs waiting go before what arrives now.
        let now = Instant::now();
        self.queue.advance(state, now);
        for _ in 0..PER_FRAME {
            let Some(request) = server.try_recv() else { break };
            self.queue.take(state, request, now);
        }
        if !self.queue.0.is_empty() {
            ctx.request_repaint_after(RECHECK);
        }
        state.live_clients = server.clients();
    }
}

/// The answer to one request.
pub fn answer(state: &mut AppState, method: &str, params: Value) -> Result<Value, EngineError> {
    match method {
        "hello" => Ok(json!({
            "app": "ConstructCraft",
            "version": env!("CARGO_PKG_VERSION"),
            "file": state.session.doc.path,
        })),
        "commands" => serde_json::to_value(state.session.commands())
            .map_err(|e| EngineError::new(ErrorCode::Internal, e.to_string())),
        "context" => Ok(context(state)),
        "execute" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
            let args = params.get("args").cloned().unwrap_or_else(|| json!({}));
            execute(state, &name, args)
        }
        other => Err(EngineError::invalid(format!("unknown method: {other}"))),
    }
}

/// Why an edit cannot run now, if it cannot.
pub(crate) fn busy(state: &AppState) -> Option<&'static str> {
    if crate::jobs::busy(state) {
        Some("ConstructCraft is busy with a long task (opening, importing or a plugin command); retry in a moment.")
    } else if state.dialogs.edit_start.is_some() {
        Some(
            "the user has a dialog open in ConstructCraft whose Cancel would undo the change; retry when they have \
             closed it.",
        )
    } else if state.component_env.is_some() {
        Some("the user is editing a component in ConstructCraft; retry when they are back in the project.")
    } else if state.session.is_recording() {
        Some("the user is recording a macro in ConstructCraft; retry when the recording stops.")
    } else {
        None
    }
}

/// Run `name` in the app's session, as the command palette does.
pub(crate) fn execute(state: &mut AppState, name: &str, args: Value) -> Result<Value, EngineError> {
    let Some(kind) = state.session.kind_of(name) else {
        return Err(EngineError::new(ErrorCode::UnknownCommand, format!("unknown command: {name}")));
    };
    let replaces = REPLACING.contains(&name);
    if kind != CommandKind::Query
        && let Some(why) = busy(state)
    {
        return Err(EngineError::new(ErrorCode::Rejected, format!("{name} was not run: {why}")));
    }
    if replaces && state.project_open && state.session.doc.is_dirty() {
        return Err(EngineError::new(
            ErrorCode::Rejected,
            format!(
                "{name} was not run: the project open in ConstructCraft has unsaved changes. Ask the user to save \
                 or close it first."
            ),
        ));
    }
    if !replaces && kind != CommandKind::Query && !state.project_open {
        return Err(EngineError::new(
            ErrorCode::Rejected,
            format!(
                "{name} was not run: no project is open in ConstructCraft (its home screen is shown). Run \
                 project_new or project_open, or ask the user to open a project."
            ),
        ));
    }
    let before = state.session.replacements();
    let revision = state.session.doc.revision();
    let result = state.session.execute(name, args);
    let printed = state.session.take_extension_messages();
    crate::plugin_console::record(state, &printed);
    if state.session.replacements() != before {
        adopt(state);
        state.message = t!("live-opened", "command" => name);
    } else if result.is_ok() && state.session.doc.revision() != revision {
        state.message = t!("live-ran", "command" => name);
    }
    result
}

/// The document a command put in the session becomes the app's open project.
fn adopt(state: &mut AppState) {
    let doc = std::mem::replace(&mut state.session.doc, cc_core::Document::new(cc_engine::new_project()));
    let path = doc.path.clone();
    // The session already told the plugins it was opened.
    state.close_document(doc);
    state.project_open = true;
    state.show_home = false;
    if let Some(path) = path {
        crate::home::push_recent(&mut state.recent, &path, state.prefs.recent_count);
    }
}

/// What the user sees: the project, the active view and level, the
/// selection and the last change.
pub fn context(state: &AppState) -> Value {
    let project = state.project();
    let view = state.active_view.and_then(|id| project.view(id).map(|v| (id, v)));
    let level = state.active_level().and_then(|id| project.level(id).map(|l| (id, l)));
    let selection: Vec<Value> = state
        .selection
        .iter()
        .take(MAX_SELECTION)
        .filter_map(|id| project.elements.get(id).map(|e| (id, e)))
        .map(|(id, e)| json!({ "id": id.0, "category": cc_engine::category_name(e.category()) }))
        .collect();
    json!({
        "project_open": state.project_open,
        "file": state.session.doc.path,
        "name": project.info.name,
        "unsaved_changes": state.session.doc.is_dirty(),
        "active_view": view.map(|(id, v)| json!({ "id": id.0, "name": v.name, "kind": serde_json::to_value(&v.kind).unwrap_or(Value::Null) })),
        "active_level": level.map(|(id, l)| json!({ "id": id.0, "name": l.name })),
        "selection": selection,
        "selection_count": state.selection.len(),
        "last_change": state.session.doc.undo_name(),
        "revision": state.session.doc.revision(),
        "busy": busy(state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::Document;

    fn state() -> AppState {
        let mut state = AppState::new(Document::new(cc_engine::new_project()));
        state.project_open = true;
        state.show_home = false;
        state
    }

    fn run(state: &mut AppState, name: &str, args: Value) -> Result<Value, EngineError> {
        answer(state, "execute", json!({ "name": name, "args": args }))
    }

    #[test]
    fn edits_run_in_the_open_project_and_show_in_the_status_bar() {
        let mut state = state();
        let out = run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).unwrap();
        let id = cc_core::ElementId(out["id"].as_u64().unwrap());
        assert!(state.project().elements.contains_key(&id));
        assert!(state.message.contains("wall_create"), "{}", state.message);
        // The user selects it; the agent sees the selection.
        state.selection.insert(id);
        let context = answer(&mut state, "context", json!({})).unwrap();
        assert_eq!(context["selection"][0]["id"], id.0);
        assert_eq!(context["selection"][0]["category"], "wall");
        assert_eq!(context["unsaved_changes"], true);
        assert!(context["busy"].is_null());
        assert_eq!(run(&mut state, "nope", json!({})).unwrap_err().code, ErrorCode::UnknownCommand);
    }

    #[test]
    fn edits_wait_while_a_dialog_can_cancel_them() {
        let mut state = state();
        crate::dialog::session::begin(&mut state);
        let refused = run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).unwrap_err();
        assert_eq!(refused.code, ErrorCode::Rejected);
        assert!(refused.message.contains("dialog"), "{}", refused.message);
        // Queries still answer.
        assert!(run(&mut state, "elements_list", json!({})).is_ok());
        crate::dialog::session::commit(&mut state);
        assert!(run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).is_ok());
    }

    #[test]
    fn a_replaced_project_becomes_the_open_one_unless_changes_would_be_lost() {
        let mut state = state();
        run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).unwrap();
        let refused = run(&mut state, "project_new", json!({})).unwrap_err();
        assert!(refused.message.contains("unsaved"), "{}", refused.message);
        assert_eq!(state.project().elements.len(), 1);

        state.session.doc.mark_saved();
        let generation = state.generation;
        run(&mut state, "project_new", json!({})).unwrap();
        assert!(state.project().elements.is_empty());
        assert_ne!(state.generation, generation, "the app's views follow the new project");
        assert!(state.project_open && !state.show_home);
        // Edits now go to the new project.
        run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).unwrap();
        assert_eq!(state.project().elements.len(), 1);
    }

    #[test]
    fn without_an_open_project_only_queries_and_opening_run() {
        let mut state = state();
        state.project_open = false;
        state.show_home = true;
        let refused = run(&mut state, "wall_create", json!({"start": [0, 0], "end": [4, 0]})).unwrap_err();
        assert!(refused.message.contains("no project is open"), "{}", refused.message);
        assert!(run(&mut state, "elements_list", json!({})).is_ok());
        run(&mut state, "project_new", json!({})).unwrap();
        assert!(state.project_open && !state.show_home);
    }

    type Reply = std::thread::JoinHandle<Result<Value, Value>>;

    /// A link listening in a folder of its own.
    fn link(name: &str) -> (Link, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("cc_app_live_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let server = Server::start(&dir, std::sync::Arc::new(|| {})).unwrap();
        (Link { server: Some(server), ..Link::default() }, dir)
    }

    /// An agent of its own sends a macro making one wall `length` long.
    fn send(dir: &std::path::Path, length: u32, wait: f64) -> Reply {
        let dir = dir.to_path_buf();
        std::thread::spawn(move || {
            let mut client = cc_engine::live::Client::connect(&dir).expect("the app listens");
            let text = json!({"command": "wall_create", "args": {"start": [0, 0], "end": [length, 0]}}).to_string();
            let args = json!({ "text": text, "wait": wait, "name": format!("job {length}") });
            client.call("execute", json!({ "name": "macro_run", "args": args })).unwrap()
        })
    }

    /// Frames of the app until `done`.
    fn frames(link: &mut Link, state: &mut AppState, done: impl Fn(&Link) -> bool) {
        let ctx = egui::Context::default();
        let deadline = Instant::now() + Duration::from_secs(20);
        while !done(link) {
            assert!(Instant::now() < deadline, "the app never got there");
            link.poll(&ctx, state);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn macros_wait_in_line_while_the_app_is_busy() {
        let (mut link, dir) = link("line");
        let mut state = state();
        crate::dialog::session::begin(&mut state);
        let first = send(&dir, 3, 60.0);
        frames(&mut link, &mut state, |l| l.queue.0.len() == 1);
        let second = send(&dir, 5, 60.0);
        frames(&mut link, &mut state, |l| l.queue.0.len() == 2);
        assert!(state.project().elements.is_empty(), "nothing runs under the dialog");
        // One that does not wait is refused at once.
        let hasty = send(&dir, 7, 0.0);
        frames(&mut link, &mut state, |_| hasty.is_finished());
        assert!(hasty.join().unwrap().unwrap_err()["message"].as_str().unwrap().contains("dialog"));

        crate::dialog::session::commit(&mut state);
        frames(&mut link, &mut state, |_| first.is_finished() && second.is_finished());
        assert!(first.join().unwrap().is_ok() && second.join().unwrap().is_ok());
        assert_eq!(state.session.doc.undo_depth(), 2);
        assert_eq!(state.session.doc.undo_name(), Some("job 5"), "the oldest ran first");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_macro_waits_no_longer_than_it_says_nor_for_another_project() {
        let (mut link, dir) = link("limits");
        let mut state = state();
        crate::dialog::session::begin(&mut state);
        let late = send(&dir, 3, 0.2);
        frames(&mut link, &mut state, |_| late.is_finished());
        let refused = late.join().unwrap().unwrap_err();
        assert_eq!(refused["code"], "rejected");
        assert!(refused["message"].as_str().unwrap().contains("still busy"), "{refused}");

        let moved = send(&dir, 3, 60.0);
        frames(&mut link, &mut state, |l| l.queue.0.len() == 1);
        state.close_document(Document::new(cc_engine::new_project()));
        state.project_open = true;
        frames(&mut link, &mut state, |_| moved.is_finished());
        let refused = moved.join().unwrap().unwrap_err();
        assert!(refused["message"].as_str().unwrap().contains("another project"), "{refused}");
        assert!(state.project().elements.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
