//! A watched folder (issue #510): macros (`.ccmacro`) that other programs
//! drop in it are run in a session, the oldest first, each whole as
//! `macro_run` does. A file that ran goes to `done/`, one that failed to
//! `failed/`, with a `<name>.result.json` beside it that tells the result or
//! the error. The app polls the folder chosen in its preferences, and
//! `ccad watch` the one it is given.
//!
//! A file is run once: it is first renamed to `<name>.running`, which only
//! one watcher can do. It is taken when it did not change between two
//! polls, so a file still being written waits; a program can also write it
//! under another name and rename it when it is whole.

use crate::error::{EngineError, ErrorCode, Result};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The extension of the files run.
const EXTENSION: &str = "ccmacro";
/// Largest macro read, bytes.
const MAX_SIZE: u64 = 64 * 1024 * 1024;
/// Most files looked at in one poll.
const MAX_FILES: usize = 10_000;
/// How often a watcher looks at its folder.
pub const INTERVAL: Duration = Duration::from_secs(1);

/// A folder whose macros are run.
#[derive(Debug)]
pub struct Folder {
    dir: PathBuf,
    /// The files of the last poll, as they were: size and time of change.
    seen: HashMap<PathBuf, (u64, SystemTime)>,
}

/// A macro taken from the folder, to run and then [`Folder::finish`].
#[derive(Debug)]
pub struct Job {
    /// The file's name as it was dropped.
    pub name: String,
    /// The macro, or why it could not be read.
    pub text: Result<String>,
    running: PathBuf,
}

impl Job {
    /// The arguments of the `macro_run` that runs it.
    pub fn args(&self) -> Result<Value> {
        let text = self.text.as_ref().map_err(Clone::clone)?;
        Ok(json!({ "text": text, "name": self.name.trim_end_matches(".ccmacro"), "wait": 0 }))
    }
}

impl Folder {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, seen: HashMap::new() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Look at the folder and take the macros that are ready, in the order
    /// to run them: those that did not change since the last poll, the
    /// oldest first (then by name), `most` at most.
    pub fn poll(&mut self, most: usize) -> std::io::Result<Vec<Job>> {
        let mut found: Vec<(SystemTime, PathBuf, u64)> = Vec::new();
        for entry in std::fs::read_dir(&self.dir)?.take(MAX_FILES) {
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            let ours = path.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION));
            // Not followed: a link could lead to any file.
            let Some(meta) = ours.then(|| std::fs::symlink_metadata(&path).ok()).flatten() else { continue };
            if meta.is_file() {
                found.push((meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), path, meta.len()));
            }
        }
        found.sort();
        let before = std::mem::take(&mut self.seen);
        let mut jobs = Vec::new();
        for (changed, path, size) in found {
            let ready = before.get(&path) == Some(&(size, changed));
            if ready
                && jobs.len() < most
                && let Some(job) = take(&path, size)
            {
                jobs.push(job);
                continue;
            }
            self.seen.insert(path, (size, changed));
        }
        Ok(jobs)
    }

    /// Put a macro that ran away, to `done/` or `failed/`, with its result.
    pub fn finish(&self, job: Job, outcome: &Result<Value>) -> std::io::Result<()> {
        let (folder, result) = match outcome {
            Ok(out) => ("done", json!({ "ok": true, "file": job.name, "result": out })),
            Err(e) => ("failed", json!({ "ok": false, "file": job.name, "error": e })),
        };
        let dir = self.dir.join(folder);
        std::fs::create_dir_all(&dir)?;
        let stem = job.name.get(..job.name.len().saturating_sub(EXTENSION.len() + 1)).unwrap_or(&job.name);
        // A name used before gets a number, so nothing is written over.
        for n in 1..=MAX_FILES {
            let base = if n == 1 { stem.to_string() } else { format!("{stem} ({n})") };
            let result_path = dir.join(format!("{base}.result.json"));
            let file = dir.join(format!("{base}.{EXTENSION}"));
            if file.exists() {
                continue;
            }
            let mut out = match std::fs::File::create_new(&result_path) {
                Ok(out) => out,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            // The macro first: who waits for the result finds both.
            let moved = std::fs::rename(&job.running, &file);
            let text = serde_json::to_string_pretty(&result).unwrap_or_default();
            std::io::Write::write_all(&mut out, text.as_bytes())?;
            return moved;
        }
        Err(std::io::Error::other(format!("{folder} has too many files named {stem}")))
    }

    /// Run what is ready with `run`, one after the other, and put each file
    /// away; gives each file's name and outcome. What cannot be moved or
    /// written is told in `problems`; the macro is not run again.
    pub fn run_ready(
        &mut self,
        most: usize,
        mut run: impl FnMut(Value) -> Result<Value>,
        problems: &mut Vec<String>,
    ) -> std::io::Result<Vec<(String, Result<Value>)>> {
        let mut out = Vec::new();
        for job in self.poll(most)? {
            let outcome = job.args().and_then(&mut run);
            let name = job.name.clone();
            if let Err(e) = self.finish(job, &outcome) {
                problems.push(format!("{name}: {e}"));
            }
            out.push((name, outcome));
        }
        Ok(out)
    }
}

/// Take the file at `path`: renamed, so that no other watcher runs it. `None`
/// when that fails (another one took it, or a program still holds it).
fn take(path: &Path, size: u64) -> Option<Job> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    let mut running = path.as_os_str().to_owned();
    running.push(".running");
    let running = PathBuf::from(running);
    if running.exists() {
        return None;
    }
    std::fs::rename(path, &running).ok()?;
    let text = if size > MAX_SIZE {
        Err(EngineError::new(ErrorCode::Rejected, format!("the macro is larger than {} MB", MAX_SIZE >> 20)))
    } else {
        std::fs::read_to_string(&running).map_err(|e| EngineError::io(format!("{name}: {e}")))
    };
    Some(Job { name, text, running })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cc-watch-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn wall(x: f64) -> String {
        format!("{{\"command\": \"wall_create\", \"args\": {{\"start\": [{x}, 0], \"end\": [{x}, 4]}}}}\n")
    }

    /// Files run oldest first, each one undo step, and go to `done/` or
    /// `failed/` with their result; one that fails leaves nothing behind.
    #[test]
    fn dropped_macros_run_in_order_and_are_put_away() {
        let dir = scratch("order");
        let write = |name: &str, text: &str, age: u64| {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            let when = SystemTime::now() - Duration::from_secs(age);
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(when).unwrap();
        };
        write("b.ccmacro", &wall(1.0), 60);
        write("a.ccmacro", &(wall(2.0) + "{\"command\": \"element_get\", \"args\": {\"id\": 99999}}\n"), 30);
        write("c.ccmacro", &wall(3.0), 10);
        write("notes.txt", "not a macro", 90);
        let mut s = Session::default();
        let mut folder = Folder::new(dir.clone());
        let run = |folder: &mut Folder, s: &mut Session, most| {
            let mut problems = Vec::new();
            let ran = folder.run_ready(most, |args| s.execute("macro_run", args), &mut problems).unwrap();
            assert!(problems.is_empty(), "{problems:?}");
            ran
        };
        assert!(run(&mut folder, &mut s, 9).is_empty(), "seen once: they may still be written");
        let depth = s.doc.undo_depth();
        let ran = run(&mut folder, &mut s, 2);
        let names: Vec<(&str, bool)> = ran.iter().map(|(n, r)| (n.as_str(), r.is_ok())).collect();
        assert_eq!(names, [("b.ccmacro", true), ("a.ccmacro", false)]);
        assert_eq!(s.doc.undo_depth(), depth + 1, "the failed one was taken back");
        assert_eq!(run(&mut folder, &mut s, 9).len(), 1, "the last one waited its turn");
        assert_eq!(s.doc.undo_depth(), depth + 2);
        assert!(run(&mut folder, &mut s, 9).is_empty());

        let read =
            |path: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(path)).unwrap()).unwrap() };
        assert_eq!(read("done/b.result.json")["result"]["steps"], 1);
        let failed = read("failed/a.result.json");
        assert_eq!((&failed["ok"], &failed["file"]), (&json!(false), &json!("a.ccmacro")));
        assert!(failed["error"]["message"].as_str().unwrap().contains("step 2"), "{failed}");
        assert!(dir.join("done/b.ccmacro").exists() && dir.join("failed/a.ccmacro").exists());
        assert!(dir.join("notes.txt").exists() && !dir.join("b.ccmacro").exists());

        // The same name again is not written over.
        write("b.ccmacro", "nonsense", 5);
        run(&mut folder, &mut s, 9);
        run(&mut folder, &mut s, 9);
        write("b.ccmacro", &wall(5.0), 5);
        run(&mut folder, &mut s, 9);
        run(&mut folder, &mut s, 9);
        assert!(dir.join("failed/b.ccmacro").exists() && dir.join("done/b (2).result.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A file that changes between polls waits, and two watchers of one
    /// folder never run the same file.
    #[test]
    fn a_file_is_taken_whole_and_once() {
        let dir = scratch("once");
        let path = dir.join("job.ccmacro");
        std::fs::write(&path, wall(1.0)).unwrap();
        let (mut one, mut other) = (Folder::new(dir.clone()), Folder::new(dir.clone()));
        assert!(one.poll(9).unwrap().is_empty() && other.poll(9).unwrap().is_empty());
        std::fs::write(&path, wall(1.0) + &wall(2.0)).unwrap();
        assert!(one.poll(9).unwrap().is_empty(), "it grew");
        let jobs = one.poll(9).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].text.as_ref().unwrap().lines().count(), 2);
        assert!(other.poll(9).unwrap().is_empty() && other.poll(9).unwrap().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(one.poll(9).is_err(), "the folder is gone");
    }
}
