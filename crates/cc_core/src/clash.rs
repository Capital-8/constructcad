//! Clash detection: tests that look for elements of one set running into
//! elements of another (a pipe through a beam, a duct through a wall), with
//! what each run found. The geometry itself is checked by the engine
//! (`clash_test_run`); the model keeps the tests and their clashes so that
//! a clash keeps its status and note from one run to the next.

use crate::{Category, ClashTestId, ElementId, Project};
use glam::DVec3;
use serde::{Deserialize, Serialize};

/// The most clash tests a project keeps.
pub const MAX_TESTS: usize = 200;
/// The most clashes one test keeps.
pub const MAX_CLASHES: usize = 10_000;
/// The longest name or note.
pub const MAX_TEXT: usize = 2000;
/// The largest tolerance (meters).
pub const MAX_TOLERANCE: f64 = 1.0;
/// The tolerance of a new test: overlaps of 1 mm or less are left out.
pub const DEFAULT_TOLERANCE: f64 = 0.001;

/// Where a clash stands in its review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ClashStatus {
    /// Found by the last run, not by the one before.
    #[default]
    New,
    /// Found again by a run.
    Active,
    /// Looked at; someone is on it.
    Reviewed,
    /// Accepted as it is: runs keep it approved while it is there.
    Approved,
    /// No longer found by the last run.
    Resolved,
}

impl ClashStatus {
    pub const ALL: [Self; 5] = [Self::New, Self::Active, Self::Reviewed, Self::Approved, Self::Resolved];

    /// Name in commands and files.
    pub fn code(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Active => "active",
            Self::Reviewed => "reviewed",
            Self::Approved => "approved",
            Self::Resolved => "resolved",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.code().eq_ignore_ascii_case(s.trim()))
    }

    /// Whether it still asks for work (not approved nor resolved).
    pub fn is_open(self) -> bool {
        matches!(self, Self::New | Self::Active | Self::Reviewed)
    }
}

/// The elements one side of a test takes.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ClashSet {
    /// The categories it takes; empty takes every category with a body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<Category>,
}

impl ClashSet {
    pub fn takes(&self, c: Category) -> bool {
        self.categories.is_empty() || self.categories.contains(&c)
    }
}

/// Two elements whose bodies overlap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clash {
    /// The element of set A.
    pub a: ElementId,
    /// The element of set B.
    pub b: ElementId,
    /// The middle of the overlap (meters, world).
    pub point: DVec3,
    /// The smallest side of the box round the overlap (meters): how deep
    /// the elements run into each other.
    pub depth: f64,
    /// The volume they share (m³).
    pub volume: f64,
    #[serde(default)]
    pub status: ClashStatus,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The day it was first found (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub found: String,
    /// A stable id (the BCF topic's).
    #[serde(default)]
    pub uid: crate::Uid,
}

impl Clash {
    /// Whether it is the clash of `a` and `b`, in either order.
    pub fn is_pair(&self, a: ElementId, b: ElementId) -> bool {
        (self.a == a && self.b == b) || (self.a == b && self.b == a)
    }
}

/// A clash test: set A against set B.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClashTest {
    pub id: ClashTestId,
    pub name: String,
    pub a: ClashSet,
    pub b: ClashSet,
    /// Overlaps no deeper than this are left out (meters).
    #[serde(default = "default_tolerance")]
    pub tolerance: f64,
    /// What the runs found, in the order first found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clashes: Vec<Clash>,
    /// The day of the last run (`YYYY-MM-DD`), empty before the first.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_run: String,
}

fn default_tolerance() -> f64 {
    DEFAULT_TOLERANCE
}

impl ClashTest {
    /// Why it is not valid as it stands.
    pub fn check(&self) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some("a clash test needs a name".into());
        }
        if self.name.chars().count() > MAX_TEXT {
            return Some(format!("a clash test name is at most {MAX_TEXT} characters"));
        }
        if !self.tolerance.is_finite() || !(0.0..=MAX_TOLERANCE).contains(&self.tolerance) {
            return Some(format!("the tolerance is from 0 to {MAX_TOLERANCE} m"));
        }
        None
    }

    /// How many clashes have each status, in [`ClashStatus::ALL`] order.
    pub fn counts(&self) -> [usize; 5] {
        let mut out = [0; 5];
        for c in &self.clashes {
            if let Some(i) = ClashStatus::ALL.iter().position(|s| *s == c.status) {
                out[i] += 1;
            }
        }
        out
    }

    /// Take a run's findings: a clash found again keeps its status and note
    /// (a resolved one becomes active again, a new one active), one found
    /// for the first time is new, and one not found is resolved.
    pub fn merge_run(&mut self, found: Vec<Clash>, day: &str) {
        let mut seen = vec![false; self.clashes.len()];
        for mut f in found {
            if let Some(i) = self.clashes.iter().position(|c| c.is_pair(f.a, f.b)) {
                let old = &mut self.clashes[i];
                old.point = f.point;
                old.depth = f.depth;
                old.volume = f.volume;
                old.status = match old.status {
                    ClashStatus::New | ClashStatus::Resolved => ClashStatus::Active,
                    s => s,
                };
                if let Some(s) = seen.get_mut(i) {
                    *s = true;
                }
            } else if self.clashes.len() < MAX_CLASHES {
                f.status = ClashStatus::New;
                f.found = day.to_string();
                if f.uid.is_nil() {
                    f.uid = crate::Uid::generate();
                }
                self.clashes.push(f);
            }
        }
        for (c, seen) in self.clashes.iter_mut().zip(seen) {
            if !seen {
                c.status = ClashStatus::Resolved;
            }
        }
        self.last_run = day.to_string();
    }
}

impl Project {
    pub fn clash_test(&self, id: ClashTestId) -> Option<&ClashTest> {
        self.clash_tests.iter().find(|t| t.id == id)
    }

    /// Drop invalid tests and clashes: bad names and numbers, repeated ids
    /// and repeated pairs. Clashes of deleted elements stay (their elements
    /// are simply gone; the next run resolves them).
    pub(crate) fn repair_clash_tests(&mut self) -> usize {
        let mut repairs = 0;
        let mut ids = std::collections::BTreeSet::new();
        let before = self.clash_tests.len();
        self.clash_tests.retain(|t| t.check().is_none() && ids.insert(t.id));
        self.clash_tests.truncate(MAX_TESTS);
        repairs += before - self.clash_tests.len();
        for t in &mut self.clash_tests {
            let before = t.clashes.len();
            let mut pairs = std::collections::BTreeSet::new();
            t.clashes.retain(|c| {
                c.point.is_finite()
                    && c.depth.is_finite()
                    && c.volume.is_finite()
                    && c.a != c.b
                    && c.note.chars().count() <= MAX_TEXT
                    && pairs.insert((c.a.min(c.b), c.a.max(c.b)))
            });
            t.clashes.truncate(MAX_CLASHES);
            repairs += before - t.clashes.len();
            for c in &mut t.clashes {
                if c.uid.is_nil() {
                    c.uid = crate::Uid::generate();
                    repairs += 1;
                }
            }
        }
        repairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clash(a: u64, b: u64) -> Clash {
        Clash {
            a: ElementId(a),
            b: ElementId(b),
            point: DVec3::ZERO,
            depth: 0.1,
            volume: 0.01,
            status: ClashStatus::New,
            note: String::new(),
            found: String::new(),
            uid: crate::Uid::default(),
        }
    }

    #[test]
    fn runs_keep_status_and_resolve_what_is_gone() {
        let mut t = ClashTest {
            id: ClashTestId(1),
            name: "MEP x Structure".into(),
            a: ClashSet::default(),
            b: ClashSet::default(),
            tolerance: DEFAULT_TOLERANCE,
            clashes: Vec::new(),
            last_run: String::new(),
        };
        t.merge_run(vec![clash(1, 2), clash(3, 4)], "2026-01-01");
        assert_eq!(t.counts()[0], 2);
        assert!(t.clashes.iter().all(|c| !c.uid.is_nil() && c.found == "2026-01-01"));
        t.clashes[1].status = ClashStatus::Approved;
        t.clashes[1].note = "accepted".into();
        // The pair comes back the other way round; the first is gone.
        t.merge_run(vec![clash(4, 3), clash(5, 6)], "2026-01-02");
        assert_eq!(t.clashes.len(), 3);
        assert_eq!(t.clashes[0].status, ClashStatus::Resolved);
        assert_eq!(t.clashes[1].status, ClashStatus::Approved);
        assert_eq!(t.clashes[1].note, "accepted");
        assert_eq!(t.clashes[2].status, ClashStatus::New);
        t.merge_run(vec![clash(1, 2)], "2026-01-03");
        assert_eq!(t.clashes[0].status, ClashStatus::Active);
        assert_eq!(t.last_run, "2026-01-03");
    }
}
