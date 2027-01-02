//! The watched folder of the preferences (issue #510): macros dropped there
//! by other programs run in the open project between frames, each one undo
//! step (see [`cc_engine::watch`]). They wait while the app is busy, as the
//! edits of the live link do, and while no project is open.

use crate::state::AppState;
use crate::t;
use cc_engine::watch::{Folder, INTERVAL};
use std::path::PathBuf;
use std::time::Instant;

/// Macros run in one look at the folder at most (the rest wait for the next).
const PER_LOOK: usize = 8;

/// The folder being watched, kept by the app across documents.
#[derive(Default)]
pub struct Watch {
    folder: Option<Folder>,
    next: Option<Instant>,
}

impl Watch {
    /// Watch `dir` (the preference; `None`: nothing) and run what is ready,
    /// every [`INTERVAL`].
    pub fn poll(&mut self, ctx: &egui::Context, state: &mut AppState, dir: Option<PathBuf>, now: Instant) {
        let Some(dir) = dir else {
            *self = Self::default();
            return;
        };
        if self.folder.as_ref().is_none_or(|f| f.dir() != dir) {
            *self = Self { folder: Some(Folder::new(dir)), next: None };
        }
        if let Some(next) = self.next
            && now < next
        {
            ctx.request_repaint_after(next - now);
            return;
        }
        self.next = Some(now + INTERVAL);
        ctx.request_repaint_after(INTERVAL);
        // A macro that finds the app busy stays in the folder.
        if !state.project_open || crate::live_link::busy(state).is_some() {
            return;
        }
        let Some(folder) = &mut self.folder else { return };
        let mut problems = Vec::new();
        let ran = folder.run_ready(PER_LOOK, |args| crate::live_link::execute(state, "macro_run", args), &mut problems);
        match ran {
            Ok(ran) => {
                for (name, outcome) in ran {
                    state.message = match outcome {
                        Ok(_) => t!("watch-ran", "file" => name),
                        Err(e) => t!("watch-failed", "file" => name, "error" => e.message),
                    };
                }
            }
            // Missing for now (a network drive, a folder deleted): looked at again later.
            Err(e) => log::debug!("watched folder: {e}"),
        }
        for problem in problems {
            log::warn!("watched folder: {problem}");
            state.message = t!("watch-stuck", "error" => problem);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A macro dropped in the folder waits for the dialog to close, then runs as one undo step.
    #[test]
    fn a_dropped_macro_runs_when_the_app_is_free() {
        let dir = std::env::temp_dir().join(format!("cc-app-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let step = r#"{"command": "wall_create", "args": {"start": [0, 0], "end": [4, 0]}}"#;
        std::fs::write(dir.join("walls.ccmacro"), format!("{step}\n{step}")).unwrap();
        let mut state = AppState::new(cc_core::Document::new(cc_engine::new_project()));
        let (ctx, start) = (egui::Context::default(), Instant::now());
        let mut watch = Watch::default();
        let mut look = |state: &mut AppState, seconds: u64, dir: Option<PathBuf>| {
            watch.poll(&ctx, state, dir, start + Duration::from_secs(seconds));
        };
        let some = || Some(dir.clone());
        // The home screen: no project is open.
        state.project_open = false;
        for s in 0..3 {
            look(&mut state, s, some());
        }
        assert!(dir.join("walls.ccmacro").exists());
        state.project_open = true;
        crate::dialog::session::begin(&mut state);
        for s in 3..6 {
            look(&mut state, s, some());
        }
        assert!(dir.join("walls.ccmacro").exists(), "a dialog is open");
        crate::dialog::session::commit(&mut state);
        let depth = state.session.doc.undo_depth();
        for s in 6..9 {
            look(&mut state, s, None);
        }
        assert!(dir.join("walls.ccmacro").exists(), "turned off");
        for s in 9..12 {
            look(&mut state, s, some());
        }
        assert!(dir.join("done").join("walls.ccmacro").exists());
        assert_eq!(state.session.doc.undo_depth(), depth + 1);
        assert!(state.message.contains("walls.ccmacro"), "{}", state.message);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
