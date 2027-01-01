//! Clash detection (see [`cc_core::clash`] and [`cc_geom::clash`]) and BCF
//! files ([`crate::bcf`]): tests of one set of categories against another,
//! their runs, the review of what they found, and issues exchanged with
//! coordination programs.

use super::edit;
use crate::bcf;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::clash::{ClashSet, ClashStatus, ClashTest, DEFAULT_TOLERANCE, MAX_TESTS};
use cc_core::{ClashTestId, ElementId, Project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;

/// A clash test by id or name.
pub(crate) fn test(p: &Project, r: &Ref) -> Result<ClashTestId> {
    match r {
        Ref::Id(id) => {
            let id = ClashTestId(*id);
            p.clash_test(id)
                .map(|_| id)
                .ok_or_else(|| EngineError::not_found(format!("no clash test with id {}", id.0)))
        }
        Ref::Name(n) => p
            .clash_tests
            .iter()
            .find(|t| t.name.trim().eq_ignore_ascii_case(n.trim()))
            .map(|t| t.id)
            .ok_or_else(|| EngineError::not_found(format!("no clash test {:?}", n.trim()))),
    }
}

fn set_of(names: &[String]) -> Result<ClashSet> {
    let mut categories = Vec::new();
    for n in names {
        let c = refs::view_category(n)?;
        if !categories.contains(&c) {
            categories.push(c);
        }
    }
    Ok(ClashSet { categories })
}

fn set_json(s: &ClashSet) -> Value {
    s.categories.iter().map(|c| refs::category_name(*c)).collect()
}

fn status(code: &str) -> Result<ClashStatus> {
    ClashStatus::from_code(code).ok_or_else(|| {
        let all: Vec<&str> = ClashStatus::ALL.iter().map(|s| s.code()).collect();
        EngineError::invalid(format!("unknown clash status {code:?} (one of {})", all.join(", ")))
    })
}

fn counts_json(t: &ClashTest) -> Value {
    let counts = t.counts();
    ClashStatus::ALL.iter().zip(counts).map(|(s, n)| (s.code().to_string(), json!(n))).collect()
}

fn test_json(t: &ClashTest) -> Value {
    json!({
        "id": t.id.0,
        "name": t.name,
        "a": set_json(&t.a),
        "b": set_json(&t.b),
        "tolerance": t.tolerance,
        "last_run": t.last_run,
        "clashes": t.clashes.len(),
        "counts": counts_json(t),
    })
}

/// An element as a clash shows it (`null` when it was deleted).
fn element_json(p: &Project, id: ElementId) -> Value {
    match p.element(id) {
        Some(e) => json!({
            "id": e.id.0,
            "category": refs::category_name(e.category()),
            "type": p.type_name(e.type_id),
            "level": p.level_name(e.level),
            "mark": e.mark,
        }),
        None => json!({"id": id.0, "deleted": true}),
    }
}

/// The project's clash tests: their sets (category names; empty takes
/// every category), tolerance, last run and how many clashes have each status.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestsList {}

impl Command for ClashTestsList {
    const NAME: &'static str = "clash_tests_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        Ok(s.project().clash_tests.iter().map(test_json).collect())
    }
}

/// One clash test with its clashes, numbered from 1 in the order first
/// found: the two elements (A's first), the middle of the overlap, its depth
/// (the smallest side of the box round it, meters), the volume shared, the
/// status, note and the day it was first found.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestGet {
    /// The test: id or name.
    pub test: Ref,
    /// Only clashes with these statuses (`new`, `active`, `reviewed`,
    /// `approved`, `resolved`); empty lists them all.
    #[serde(default)]
    pub status: Vec<String>,
}

impl Command for ClashTestGet {
    const NAME: &'static str = "clash_test_get";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = test(p, &self.test)?;
        let t = p.clash_test(id).ok_or_else(|| EngineError::not_found("clash test"))?;
        let only = self.status.iter().map(|c| status(c)).collect::<Result<Vec<_>>>()?;
        let clashes: Vec<Value> = t
            .clashes
            .iter()
            .enumerate()
            .filter(|(_, c)| only.is_empty() || only.contains(&c.status))
            .map(|(i, c)| {
                json!({
                    "number": i + 1,
                    "a": element_json(p, c.a),
                    "b": element_json(p, c.b),
                    "point": [c.point.x, c.point.y, c.point.z],
                    "depth": c.depth,
                    "volume": c.volume,
                    "status": c.status.code(),
                    "note": c.note,
                    "found": c.found,
                })
            })
            .collect();
        let mut out = test_json(t);
        out["clashes"] = Value::Array(clashes);
        Ok(out)
    }
}

/// Create a clash test of set `a` against set `b`, each a list of category
/// names (`wall`, `beam`, `pipe`…; empty takes every category with a body).
/// Rooms, areas, terrain and conceptual masses are never checked; neither
/// are an element and what it hosts or is joined to.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestCreate {
    /// Name (unique).
    pub name: String,
    /// Categories of set A.
    #[serde(default)]
    pub a: Vec<String>,
    /// Categories of set B.
    #[serde(default)]
    pub b: Vec<String>,
    /// Overlaps no deeper than this are left out (meters; default 0.001).
    #[serde(default)]
    pub tolerance: Option<f64>,
}

fn check_name(p: &Project, name: &str, except: Option<ClashTestId>) -> Result<String> {
    let name = name.trim();
    if p.clash_tests.iter().any(|t| Some(t.id) != except && t.name.trim().eq_ignore_ascii_case(name)) {
        return Err(EngineError::rejected(t!("msg-name-taken", "name" => name)));
    }
    Ok(name.to_string())
}

impl Command for ClashTestCreate {
    const NAME: &'static str = "clash_test_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        if p.clash_tests.len() >= MAX_TESTS {
            return Err(EngineError::invalid(format!("at most {MAX_TESTS} clash tests")));
        }
        let mut t = ClashTest {
            id: ClashTestId(0),
            name: check_name(p, &self.name, None)?,
            a: set_of(&self.a)?,
            b: set_of(&self.b)?,
            tolerance: self.tolerance.unwrap_or(DEFAULT_TOLERANCE),
            clashes: Vec::new(),
            last_run: String::new(),
        };
        if let Some(why) = t.check() {
            return Err(EngineError::invalid(why));
        }
        let id = edit(s, t!("tx-clash-test-create"), |e| {
            t.id = ClashTestId(e.alloc_id());
            let id = t.id;
            e.clash_tests_mut().push(t);
            Ok(id)
        })?;
        let p = s.project();
        p.clash_test(id).map(test_json).ok_or_else(|| EngineError::not_found("clash test"))
    }
}

/// Change a clash test's name, sets or tolerance. Its clashes stay until
/// the next run, which reconciles them with the new settings.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestSet {
    /// The test: id or name.
    pub test: Ref,
    /// New name (unique).
    #[serde(default)]
    pub name: Option<String>,
    /// Categories of set A (empty: every category).
    #[serde(default)]
    pub a: Option<Vec<String>>,
    /// Categories of set B (empty: every category).
    #[serde(default)]
    pub b: Option<Vec<String>>,
    /// Overlaps no deeper than this are left out (meters).
    #[serde(default)]
    pub tolerance: Option<f64>,
}

impl Command for ClashTestSet {
    const NAME: &'static str = "clash_test_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = test(p, &self.test)?;
        let mut t = p.clash_test(id).cloned().ok_or_else(|| EngineError::not_found("clash test"))?;
        if let Some(n) = &self.name {
            t.name = check_name(p, n, Some(id))?;
        }
        if let Some(a) = &self.a {
            t.a = set_of(a)?;
        }
        if let Some(b) = &self.b {
            t.b = set_of(b)?;
        }
        if let Some(v) = self.tolerance {
            t.tolerance = v;
        }
        if let Some(why) = t.check() {
            return Err(EngineError::invalid(why));
        }
        let out = test_json(&t);
        edit(s, t!("tx-clash-test-set"), |e| {
            if let Some(slot) = e.clash_tests_mut().iter_mut().find(|x| x.id == id) {
                *slot = t;
            }
            Ok(())
        })?;
        Ok(out)
    }
}

/// Delete a clash test and its clashes.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestDelete {
    /// The test: id or name.
    pub test: Ref,
}

impl Command for ClashTestDelete {
    const NAME: &'static str = "clash_test_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = test(s.project(), &self.test)?;
        edit(s, t!("tx-clash-test-delete"), |e| {
            e.clash_tests_mut().retain(|t| t.id != id);
            Ok(())
        })?;
        Ok(json!({"deleted": id.0}))
    }
}

/// The day today as `YYYY-MM-DD`.
fn today() -> String {
    let (y, m, d) = crate::i18n::today();
    format!("{y:04}-{m:02}-{d:02}")
}

/// Run a clash test over the model's bodies (one undo step). A clash found
/// again keeps its status and note (a resolved one is active again), one
/// found for the first time is new, and one not found is resolved. Returns
/// how many were found, new and resolved, and whether the run stopped at
/// the most pairs it checks (`cut_short`).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashTestRun {
    /// The test: id or name.
    pub test: Ref,
}

impl Command for ClashTestRun {
    const NAME: &'static str = "clash_test_run";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = test(s.project(), &self.test)?;
        let (p, g) = s.project_and_geometry();
        let mut t = p.clash_test(id).cloned().ok_or_else(|| EngineError::not_found("clash test"))?;
        let (found, cut_short) = cc_geom::clash::find(p, g, &t.a, &t.b, t.tolerance);
        let count = found.len();
        let before = t.clashes.len();
        let was_resolved = t.clashes.iter().filter(|c| c.status == ClashStatus::Resolved).count();
        t.merge_run(found, &today());
        let new = t.clashes.len() - before;
        let resolved = t.clashes.iter().filter(|c| c.status == ClashStatus::Resolved).count();
        let out = json!({
            "test": t.id.0,
            "found": count,
            "new": new,
            "resolved": resolved.saturating_sub(was_resolved),
            "counts": counts_json(&t),
            "cut_short": cut_short,
        });
        edit(s, t!("tx-clash-test-run"), |e| {
            if let Some(slot) = e.clash_tests_mut().iter_mut().find(|x| x.id == id) {
                *slot = t;
            }
            Ok(())
        })?;
        Ok(out)
    }
}

/// Review clashes of a test: set their status (`new`, `active`, `reviewed`,
/// `approved`, `resolved`) or note.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ClashUpdate {
    /// The test: id or name.
    pub test: Ref,
    /// The clashes' numbers (from 1, as `clash_test_get` gives them).
    pub clashes: Vec<usize>,
    /// New status.
    #[serde(default)]
    pub status: Option<String>,
    /// New note.
    #[serde(default)]
    pub note: Option<String>,
}

impl Command for ClashUpdate {
    const NAME: &'static str = "clash_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = test(p, &self.test)?;
        let t = p.clash_test(id).ok_or_else(|| EngineError::not_found("clash test"))?;
        if self.clashes.is_empty() {
            return Err(EngineError::invalid("no clashes given"));
        }
        if let Some(n) = self.clashes.iter().find(|n| **n == 0 || **n > t.clashes.len()) {
            return Err(EngineError::not_found(format!("no clash {n} in {:?}", t.name)));
        }
        let new_status = self.status.as_deref().map(status).transpose()?;
        let note = self.note.map(|n| n.trim().to_string());
        if note.as_ref().is_some_and(|n| n.chars().count() > cc_core::clash::MAX_TEXT) {
            return Err(EngineError::invalid(format!("a note is at most {} characters", cc_core::clash::MAX_TEXT)));
        }
        let numbers = self.clashes;
        edit(s, t!("tx-clash-set"), |e| {
            if let Some(t) = e.clash_tests_mut().iter_mut().find(|x| x.id == id) {
                for n in &numbers {
                    if let Some(c) = t.clashes.get_mut(n - 1) {
                        if let Some(st) = new_status {
                            c.status = st;
                        }
                        if let Some(note) = &note {
                            c.note.clone_from(note);
                        }
                    }
                }
            }
            Ok(())
        })?;
        let p = s.project();
        p.clash_test(id).map(test_json).ok_or_else(|| EngineError::not_found("clash test"))
    }
}

/// A clash's BCF status.
fn bcf_status(s: ClashStatus) -> &'static str {
    match s {
        ClashStatus::New | ClashStatus::Active => "Open",
        ClashStatus::Reviewed => "In Progress",
        ClashStatus::Approved => "Closed",
        ClashStatus::Resolved => "Resolved",
    }
}

/// A short name of an element for a topic's title.
fn element_title(p: &Project, id: ElementId) -> String {
    match p.element(id) {
        Some(e) => format!("{} {} [{}]", refs::category_name(e.category()), p.type_name(e.type_id), e.id.0),
        None => format!("[{}]", id.0),
    }
}

/// Write the clashes of clash tests as a BCF 2.1 file (`.bcf`) for
/// coordination programs: a topic per clash (type `Clash`, status `Open`,
/// `In Progress`, `Closed` or `Resolved`), titled with the two elements,
/// its note as a comment, and a viewpoint selecting both elements by IFC
/// GlobalId (the ids `ifc_export` writes) with a camera looking at the
/// clash. Returns the path and how many topics were written.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BcfExport {
    /// Path of the .bcf file to write.
    pub path: PathBuf,
    /// The tests (ids or names); empty takes them all.
    #[serde(default)]
    pub tests: Vec<Ref>,
    /// Also the approved and resolved clashes.
    #[serde(default)]
    pub include_closed: bool,
}

impl Command for BcfExport {
    const NAME: &'static str = "bcf_export";
    const KIND: CommandKind = CommandKind::File;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_write("path", &self.path)?;
        let p = s.project();
        let ids = if self.tests.is_empty() {
            p.clash_tests.iter().map(|t| t.id).collect()
        } else {
            self.tests.iter().map(|r| test(p, r)).collect::<Result<Vec<_>>>()?
        };
        let author =
            if p.info.author.trim().is_empty() { "ccad".to_string() } else { p.info.author.trim().to_string() };
        let mut topics = Vec::new();
        for id in ids {
            let Some(t) = p.clash_test(id) else { continue };
            for (i, c) in t.clashes.iter().enumerate() {
                if !self.include_closed && !c.status.is_open() {
                    continue;
                }
                let date = format!("{}T00:00:00Z", if c.found.is_empty() { today() } else { c.found.clone() });
                let components = [c.a, c.b].into_iter().filter_map(|e| cc_ifc::element_guid(p, e)).collect();
                topics.push(bcf::Topic {
                    guid: bcf::guid_text(c.uid.0),
                    title: format!("{} {}: {} × {}", t.name, i + 1, element_title(p, c.a), element_title(p, c.b)),
                    status: bcf_status(c.status).into(),
                    topic_type: "Clash".into(),
                    description: format!("{}: {:.3} m, {:.6} m³", t.name, c.depth, c.volume),
                    author: author.clone(),
                    date: date.clone(),
                    comments: if c.note.is_empty() {
                        Vec::new()
                    } else {
                        vec![bcf::Comment { date, author: author.clone(), text: c.note.clone() }]
                    },
                    components,
                    camera: Some(bcf::Camera::looking_at(c.point, (c.depth * 10.0).clamp(3.0, 30.0))),
                });
            }
        }
        let data = bcf::write(&bcf::guid_text(p.info.uid.0), &p.info.name, &topics);
        std::fs::write(&self.path, data).map_err(|e| EngineError::io(format!("{}: {e}", self.path.display())))?;
        Ok(json!({"path": self.path, "topics": topics.len()}))
    }
}

/// Read the topics of a BCF file (2.0, 2.1 or 3.0) without changing the
/// model: title, status, type, description, author, date, comments, the
/// elements of the project its viewpoint selects (matched by IFC GlobalId:
/// the ids `ifc_export` writes, or those an IFC import kept) and how many
/// it names that the project does not have, and its camera.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BcfRead {
    /// Path of the .bcf file.
    pub path: PathBuf,
}

impl Command for BcfRead {
    const NAME: &'static str = "bcf_read";
    const KIND: CommandKind = CommandKind::File;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_read("path", &self.path)?;
        let size =
            std::fs::metadata(&self.path).map_err(|e| EngineError::io(format!("{}: {e}", self.path.display())))?;
        if size.len() > bcf::MAX_FILE {
            return Err(EngineError::invalid(format!("{} is too large", self.path.display())));
        }
        let data = std::fs::read(&self.path).map_err(|e| EngineError::io(format!("{}: {e}", self.path.display())))?;
        let topics = bcf::read(&data).map_err(EngineError::invalid)?;
        let p = s.project();
        let by_guid: std::collections::HashMap<String, ElementId> =
            p.elements.keys().filter_map(|id| cc_ifc::element_guid(p, *id).map(|g| (g, *id))).collect();
        let out: Vec<Value> = topics
            .into_iter()
            .map(|t| {
                let elements: Vec<u64> = t.components.iter().filter_map(|g| by_guid.get(g)).map(|e| e.0).collect();
                let missing = t.components.len() - elements.len();
                json!({
                    "guid": t.guid,
                    "title": t.title,
                    "status": t.status,
                    "type": t.topic_type,
                    "description": t.description,
                    "author": t.author,
                    "date": t.date,
                    "comments": t.comments.iter().map(|c| json!({"date": c.date, "author": c.author, "text": c.text})).collect::<Vec<_>>(),
                    "elements": elements,
                    "missing": missing,
                    "camera": t.camera.map(|c| json!({
                        "position": [c.position.x, c.position.y, c.position.z],
                        "direction": [c.direction.x, c.direction.y, c.direction.z],
                        "up": [c.up.x, c.up.y, c.up.z],
                        "field_of_view": c.field_of_view,
                    })),
                })
            })
            .collect();
        Ok(json!({"path": self.path, "topics": out}))
    }
}
