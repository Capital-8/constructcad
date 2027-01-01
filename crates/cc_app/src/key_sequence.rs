//! The keys typed in a view for a command (issue #715): one to three
//! letters or digits in a row, or Shift with one of them. When the keys of a
//! command start those of another (`RM` and `RMT`), the shorter one waits
//! [`WAIT`] for the next key before it runs.

use crate::commands::UiCommand;

/// Most keys in a row.
pub const MAX_KEYS: usize = 3;
/// How long, in seconds, keys that start longer ones wait for the next key.
pub const WAIT: f64 = 0.7;
/// Keys typed longer ago than this, in seconds, start no shortcut.
const EXPIRES: f64 = 2.0;
/// Before the key of a shortcut held with Shift.
pub const SHIFT: &str = "Shift+";

fn is_key(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

/// Whether `keys` is one to three capital letters or digits, or `Shift+`
/// and one: the shortcuts the user may give.
pub fn is_typed_keys(keys: &str) -> bool {
    match keys.strip_prefix(SHIFT) {
        Some(key) => key.len() == 1 && key.chars().all(is_key),
        None => (1..=MAX_KEYS).contains(&keys.len()) && keys.chars().all(is_key),
    }
}

/// Typed text as keys: capital letters and digits, at most three, or
/// `Shift+` and one; a key typed after `Shift+W` replaces it.
pub fn normalize(text: &str) -> String {
    let text = text.trim().to_ascii_uppercase();
    let (shift, rest) = match text.strip_prefix("SHIFT+") {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let keys: Vec<char> = rest.chars().filter(|c| is_key(*c)).collect();
    match (shift, keys.as_slice()) {
        (true, [key]) => format!("{SHIFT}{key}"),
        (true, [.., last]) => last.to_string(),
        _ => keys.into_iter().take(MAX_KEYS).collect(),
    }
}

/// The letter or digit pressed with Shift alone in `event`.
pub fn shift_key(event: &egui::Event) -> Option<char> {
    let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } = event else { return None };
    if !modifiers.shift || modifiers.alt || modifiers.ctrl || modifiers.command || modifiers.mac_cmd {
        return None;
    }
    // Shift and a digit is a symbol on many keyboards: the key itself tells.
    [Some(*key), *physical_key].into_iter().flatten().find_map(|k| {
        let mut name = k.name().chars();
        name.next().filter(|c| is_key(*c) && name.next().is_none())
    })
}

/// The keys typed so far that may still become a shortcut.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeySequence {
    keys: String,
    /// What `keys` runs if no other key follows.
    pending: Option<UiCommand>,
    /// When the last key was typed, seconds.
    at: f64,
}

impl KeySequence {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Seconds until the waiting command runs.
    pub fn waits(&self, now: f64) -> Option<f64> {
        self.pending.map(|_| (self.at + WAIT - now).max(0.0))
    }

    /// The command whose keys waited long enough. One that could not run in
    /// its time (a text field took the keyboard) is dropped.
    pub fn due(&mut self, now: f64) -> Option<UiCommand> {
        let command = self.pending.filter(|_| now >= self.at + WAIT)?;
        let late = now > self.at + WAIT + 1.0;
        self.clear();
        (!late).then_some(command)
    }

    /// Type `key` at `now` (seconds), with the shortcuts in `table`: the
    /// commands to run, the waiting one first when `key` does not go on
    /// from its keys.
    pub fn push(&mut self, key: char, now: f64, table: &[(String, UiCommand)]) -> Vec<UiCommand> {
        let mut run = Vec::new();
        let key = key.to_ascii_uppercase();
        if !is_key(key) {
            return run;
        }
        if self.pending.is_none() && now - self.at > EXPIRES {
            self.keys.clear();
        }
        let exact = |s: &str| table.iter().find(|(keys, _)| keys == s).map(|(_, c)| *c);
        let longer = |s: &str| table.iter().any(|(keys, _)| keys.len() > s.len() && keys.starts_with(s));
        self.keys.push(key);
        if let Some(command) = self.pending.take()
            && exact(&self.keys).is_none()
            && !longer(&self.keys)
        {
            run.push(command);
            self.keys = key.to_string();
        }
        self.at = now;
        // The longest end of what was typed that is, or starts, a shortcut.
        for start in 0..self.keys.len() {
            let Some(typed) = self.keys.get(start..) else { break };
            let (command, more) = (exact(typed), longer(typed));
            if more {
                self.keys = typed.to_string();
                self.pending = command;
                return run;
            }
            if let Some(command) = command {
                run.push(command);
                break;
            }
        }
        self.clear();
        run
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::Category;

    const ROOM: UiCommand = UiCommand::Place(Category::Room);
    const WALL: UiCommand = UiCommand::Place(Category::Wall);

    fn table(extra: &[(&str, UiCommand)]) -> Vec<(String, UiCommand)> {
        [("WA", WALL), ("RM", ROOM), ("RO", UiCommand::Rotate)]
            .iter()
            .chain(extra)
            .map(|(k, c)| (k.to_string(), *c))
            .collect()
    }

    fn typed(s: &mut KeySequence, text: &str, at: f64, table: &[(String, UiCommand)]) -> Vec<UiCommand> {
        text.chars().flat_map(|c| s.push(c, at, table)).collect()
    }

    #[test]
    fn two_letters_run_at_once_as_before() {
        let t = table(&[]);
        let mut s = KeySequence::default();
        assert_eq!(typed(&mut s, "wa", 1.0, &t), [WALL]);
        assert_eq!(typed(&mut s, "xrmwwa", 1.0, &t), [ROOM, WALL]);
        assert_eq!(s.waits(1.0), None);
        // A letter typed long ago is forgotten.
        assert!(typed(&mut s, "w", 1.0, &t).is_empty());
        assert!(typed(&mut s, "a", 9.0, &t).is_empty());
    }

    #[test]
    fn one_key_and_three_keys() {
        let t = table(&[("1", UiCommand::Move), ("R", UiCommand::Pin), ("RMT", UiCommand::Align)]);
        let mut s = KeySequence::default();
        assert_eq!(typed(&mut s, "1", 1.0, &t), [UiCommand::Move]);
        assert_eq!(typed(&mut s, "rmt", 1.0, &t), [UiCommand::Align]);
        // RM starts RMT: it waits, then runs.
        assert!(typed(&mut s, "rm", 1.0, &t).is_empty());
        assert_eq!(s.due(1.0 + WAIT / 2.0), None);
        assert!(s.waits(1.0).is_some());
        assert_eq!(s.due(1.0 + WAIT), Some(ROOM));
        assert_eq!(s.due(1.0 + WAIT), None);
        // Another key ends the wait, and starts its own shortcut.
        assert_eq!(typed(&mut s, "rmwa", 5.0, &t), [ROOM, WALL]);
        assert_eq!(typed(&mut s, "r1", 6.0, &t), [UiCommand::Pin, UiCommand::Move]);
        // One kept from running for long is dropped.
        typed(&mut s, "r", 7.0, &t);
        assert_eq!(s.due(30.0), None);
        assert_eq!(s, KeySequence::default());
    }

    #[test]
    fn keys_are_checked_and_normalized() {
        for good in ["W", "1", "WA", "RMT", "A1", "Shift+W", "Shift+1"] {
            assert!(is_typed_keys(good), "{good}");
            assert_eq!(normalize(good), good);
        }
        for bad in ["", "wa", "ABCD", "Space", "Delete", "Ctrl+S", "Shift+", "Shift+WA", "É"] {
            assert!(!is_typed_keys(bad), "{bad}");
        }
        assert_eq!(normalize(" rm-t9 "), "RMT");
        assert_eq!(normalize("shift+w"), "Shift+W");
        assert_eq!(normalize("Shift+Wa"), "A");
        assert_eq!(normalize("Shift+"), "");
    }
}
