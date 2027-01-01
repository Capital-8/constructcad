//! Macros (scripts of [`crate::script`]): run one whole, check one without
//! running it, and write one in its canonical form.

use crate::error::{EngineError, ErrorCode, Result};
use crate::registry::{Command, CommandKind};
use crate::script;
use crate::session::Session;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Largest macro file read (the app reads macros with the same bound).
pub const MAX_MACRO_BYTES: u64 = 32 * 1024 * 1024;

/// Commands a macro run whole may not hold though they are edits: they move
/// in the undo history, change a setting no undo restores, or run macros.
const NOT_WHOLE: [&str; 4] = ["undo", "redo", "language_set", "macro_run"];

/// Run a macro whole: all its steps, with nothing else in between, as one
/// undo step. If a step fails, everything the earlier ones did is taken back
/// and the error tells which step it was. Steps are queries and edits;
/// commands that work with files or replace the project, `undo`, `redo`,
/// `language_set` and `macro_run` itself are refused before anything runs,
/// since they cannot be taken back. A step uses what an earlier one made with
/// `{"$step": n}` (its `id`; `"path": "/created/0"` for another value of its
/// result). Returns the number of `steps`, their `results` in order, and
/// `undo_step`, which `undo` takes as `step` to undo this run and nothing
/// else (null when nothing changed).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct MacroRun {
    /// The macro itself: one `{"command": ..., "args": {...}}` object per
    /// line (`//` lines are comments), or a JSON array of them.
    #[serde(default)]
    pub text: Option<String>,
    /// Path of a macro file, instead of `text`.
    #[serde(default)]
    pub path: Option<String>,
    /// Name of the undo step ("Run macro" by default).
    #[serde(default)]
    pub name: Option<String>,
    /// Over MCP, when the project is open in the app and the app is busy (a
    /// dialog is open, a long task runs): how many seconds the macro waits
    /// in line, the oldest first, before it is refused. 30 by default, at
    /// most 600, 0 to be refused at once. Keep it below the time your client
    /// waits for a tool. Nothing waits elsewhere.
    #[serde(default)]
    pub wait: Option<f64>,
}

impl Command for MacroRun {
    const NAME: &'static str = "macro_run";
    const KIND: CommandKind = CommandKind::Edit;
    const READS_FILES: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        let steps = script::parse(&macro_text(s, self.text, self.path)?)?;
        for (i, step) in steps.iter().enumerate() {
            let command = &step.command;
            let refused = match s.kind_of(command) {
                None => {
                    return Err(EngineError::new(
                        ErrorCode::UnknownCommand,
                        format!("step {}: unknown command: {command}; nothing was run", i + 1),
                    ));
                }
                Some(CommandKind::File) => true,
                Some(_) => NOT_WHOLE.contains(&command.as_str()),
            };
            if refused {
                return Err(EngineError::rejected(format!(
                    "step {}: {command} cannot be taken back, so it cannot be part of a macro run whole; run it on \
                     its own. Nothing was run",
                    i + 1
                )));
            }
        }
        let name = self.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| crate::t!("macro-ed-run-name"));
        let results = s.whole(&name, |s| {
            script::run(s, &steps).map_err(|(_, e)| {
                let message = format!(
                    "step {} ({}): {}. Every change of the macro was taken back",
                    e.index + 1,
                    e.command,
                    e.error.message.trim_end_matches('.')
                );
                EngineError::new(e.error.code, message)
            })
        })?;
        // `undo_step` is filled in by the session once the events fired.
        Ok(json!({ "steps": results.len(), "results": results, "undo_step": null }))
    }
}

/// Check a macro without running it: lines that are not steps, commands
/// this session does not have, argument names a command refuses and
/// required arguments left out, and `$step`/`$level` placeholders that
/// cannot resolve. Returns the number of steps and the problems found, each
/// with its line (from 1; null for the array format), its step (from 1) and
/// its severity (`error`, or `warning` for what runs but is likely a
/// mistake). Nothing runs.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct MacroCheck {
    /// The macro itself: one `{"command": ..., "args": {...}}` object per
    /// line (`//` lines are comments), or a JSON array of them.
    #[serde(default)]
    pub text: Option<String>,
    /// Path of a macro file, instead of `text`.
    #[serde(default)]
    pub path: Option<String>,
}

/// The macro given as `text`, or read from the file `path`.
fn macro_text(s: &Session, text: Option<String>, path: Option<String>) -> Result<String> {
    match (text, path) {
        (Some(text), _) => Ok(text),
        (None, Some(path)) => {
            s.require_read("path", std::path::Path::new(&path))?;
            cc_core::read_to_string_limited(std::path::Path::new(&path), MAX_MACRO_BYTES)
                .map_err(|e| EngineError::invalid(format!("{path}: {e}")))
        }
        (None, None) => Err(EngineError::invalid("give the macro's `text` or its `path`")),
    }
}

impl Command for MacroCheck {
    const NAME: &'static str = "macro_check";
    const KIND: CommandKind = CommandKind::Query;
    const READS_FILES: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        let text = macro_text(s, self.text, self.path)?;
        let steps =
            script::parse_lines(&text).iter().filter(|l| matches!(l.item, script::LineItem::Step { .. })).count();
        Ok(json!({ "steps": steps, "diagnostics": script::check(s, &text) }))
    }
}

/// Write a macro in its canonical form: one step per line, as compact JSON
/// the way recorded macros are saved, with comments and blank lines kept
/// where they are and lines that are not steps kept as they are. A macro in
/// the array format becomes one step per line. Returns `{text}`.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct MacroFormat {
    /// The macro to format.
    pub text: String,
}

impl Command for MacroFormat {
    const NAME: &'static str = "macro_format";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, _: &mut Session) -> Result<Value> {
        Ok(json!({ "text": script::format(&self.text)? }))
    }
}
