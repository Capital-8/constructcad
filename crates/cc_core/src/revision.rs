//! Revisions: the project's list of issued changes (a sequence of
//! revisions, each with a date, a description and who it was issued to and
//! by), and the revision clouds that mark what changed in a view.
//!
//! A revision's number is its place in the sequence, written as a number
//! (1, 2…) or a letter (A, B… Z, AA…) as the project's
//! [`RevisionNumbering`] says. A cloud (`ElementKind::RevisionCloud`, a
//! [`crate::region::Region`] with its `revision`) is drawn in one view, like
//! a filled region, with scalloped edges. A sheet's revisions are those
//! of the clouds on it or in the views placed on it, plus the ones set on
//! the sheet by hand (`ViewKind::Sheet::revisions`); its title block writes
//! the latest with the `revision`, `revision_date` and
//! `revision_description` fields.

use crate::{ElementKind, Project, RevisionId, ViewId, ViewKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The most revisions a project keeps.
pub const MAX_REVISIONS: usize = 1000;
/// The longest text of a revision.
pub const MAX_TEXT: usize = 500;

/// How revisions are numbered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionNumbering {
    /// 1, 2, 3…
    #[default]
    Numeric,
    /// A, B… Z, AA, AB…
    Alphabetic,
}

impl RevisionNumbering {
    pub const ALL: [RevisionNumbering; 2] = [RevisionNumbering::Numeric, RevisionNumbering::Alphabetic];

    pub fn is_default(&self) -> bool {
        *self == RevisionNumbering::Numeric
    }

    pub fn code(self) -> &'static str {
        match self {
            RevisionNumbering::Numeric => "numeric",
            RevisionNumbering::Alphabetic => "alphabetic",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code().eq_ignore_ascii_case(code.trim()))
    }

    /// The number written for the `n`th revision (from 1).
    pub fn write(self, n: usize) -> String {
        match self {
            RevisionNumbering::Numeric => n.to_string(),
            RevisionNumbering::Alphabetic => {
                // Bijective base 26: 1 → A, 26 → Z, 27 → AA.
                let mut n = n;
                let mut out = Vec::new();
                while n > 0 {
                    let r = (n - 1) % 26;
                    out.push(char::from(b'A' + r as u8));
                    n = (n - 1) / 26;
                }
                out.iter().rev().collect()
            }
        }
    }
}

/// One revision of the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Revision {
    pub id: RevisionId,
    /// Date, ISO `YYYY-MM-DD` (or empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub issued_to: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub issued_by: String,
    /// Issued: its clouds are kept as they are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub issued: bool,
}

impl Revision {
    pub fn new(id: RevisionId) -> Self {
        Self {
            id,
            date: String::new(),
            description: String::new(),
            issued_to: String::new(),
            issued_by: String::new(),
            issued: false,
        }
    }

    /// Why it is not valid as it stands.
    pub fn check(&self) -> Option<String> {
        let texts = [&self.date, &self.description, &self.issued_to, &self.issued_by];
        if texts.iter().any(|t| t.chars().count() > MAX_TEXT) {
            return Some(format!("revision texts are at most {MAX_TEXT} characters"));
        }
        if !self.date.is_empty() && !crate::title_block::is_iso_date(&self.date) {
            return Some(format!("{:?} is not a date (YYYY-MM-DD)", self.date));
        }
        None
    }
}

impl Project {
    pub fn revision(&self, id: RevisionId) -> Option<&Revision> {
        self.revisions.iter().find(|r| r.id == id)
    }

    /// Where `id` is in the sequence, from 1.
    pub fn revision_index(&self, id: RevisionId) -> Option<usize> {
        self.revisions.iter().position(|r| r.id == id).map(|i| i + 1)
    }

    /// The number written for revision `id`.
    pub fn revision_number(&self, id: RevisionId) -> Option<String> {
        self.revision_index(id).map(|n| self.revision_numbering.write(n))
    }

    /// The revisions of the clouds in `view`.
    fn cloud_revisions(&self, view: ViewId) -> impl Iterator<Item = RevisionId> + '_ {
        self.elements.values().filter_map(move |e| match &e.kind {
            ElementKind::RevisionCloud(r) if r.view == view => r.revision,
            _ => None,
        })
    }

    /// The revisions of sheet `sheet`, in sequence: of the clouds on it and
    /// in the views placed on it, and those set on it by hand.
    pub fn sheet_revisions(&self, sheet: ViewId) -> Vec<RevisionId> {
        let Some(ViewKind::Sheet { viewports, revisions, .. }) = self.view(sheet).map(|v| &v.kind) else {
            return Vec::new();
        };
        let mut set: BTreeSet<RevisionId> = revisions.iter().copied().collect();
        set.extend(self.cloud_revisions(sheet));
        for vp in viewports {
            set.extend(self.cloud_revisions(vp.view));
        }
        self.revisions.iter().map(|r| r.id).filter(|id| set.contains(id)).collect()
    }

    /// The clouds of revision `id`.
    pub fn revision_clouds(&self, id: RevisionId) -> usize {
        self.elements
            .values()
            .filter(|e| matches!(&e.kind, ElementKind::RevisionCloud(r) if r.revision == Some(id)))
            .count()
    }

    /// Drop invalid and repeated revisions and references to revisions that
    /// are gone; returns how many things changed.
    pub(crate) fn repair_revisions(&mut self) -> usize {
        let mut n = 0;
        let mut seen = BTreeSet::new();
        let before = self.revisions.len();
        self.revisions.retain(|r| r.check().is_none() && seen.insert(r.id));
        self.revisions.truncate(MAX_REVISIONS);
        n += before - self.revisions.len();
        let known: BTreeSet<RevisionId> = self.revisions.iter().map(|r| r.id).collect();
        for v in self.views.values_mut() {
            if let ViewKind::Sheet { revisions, .. } = &mut v.kind {
                let before = revisions.len();
                let mut once = BTreeSet::new();
                revisions.retain(|r| known.contains(r) && once.insert(*r));
                n += before - revisions.len();
            }
        }
        for e in self.elements.values_mut() {
            if let ElementKind::RevisionCloud(r) = &mut e.kind
                && r.revision.is_some_and(|id| !known.contains(&id))
            {
                r.revision = None;
                n += 1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revisions_are_numbered_by_numbers_or_letters() {
        let a = RevisionNumbering::Alphabetic;
        assert_eq!(
            [1, 2, 26, 27, 28, 52, 53, 702, 703].map(|n| a.write(n)),
            ["A", "B", "Z", "AA", "AB", "AZ", "BA", "ZZ", "AAA"]
        );
        assert_eq!(RevisionNumbering::Numeric.write(12), "12");
        let mut r = Revision::new(RevisionId(1));
        r.date = "2026-12-20".into();
        assert!(r.check().is_none());
        r.date = "20/12/2026".into();
        assert!(r.check().is_some());
    }
}
