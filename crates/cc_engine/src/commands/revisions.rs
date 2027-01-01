//! Revisions and revision clouds (see [`cc_core::revision`]): the project's
//! sequence of revisions, the clouds that mark a revision's changes in a
//! view, and the revisions of each sheet.

use super::region::region_view;
use super::sketch::{CurveArg, profile, sketch_of};
use super::{add_element, edit};
use crate::error::{EngineError, Result};
use crate::refs::Ref;
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::region::Region;
use cc_core::revision::{MAX_REVISIONS, Revision, RevisionNumbering};
use cc_core::{Category, ElementKind, ElementType, ElementTypeId, Project, RevisionId, TypeData, ViewKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A revision by id, or by its number as written (`"B"`, `"3"`) or its description.
pub(crate) fn revision(p: &Project, r: &Ref) -> Result<RevisionId> {
    match r {
        Ref::Id(id) => {
            let id = RevisionId(*id);
            p.revision(id).map(|_| id).ok_or_else(|| EngineError::not_found(format!("no revision with id {}", id.0)))
        }
        Ref::Name(n) => {
            let n = n.trim();
            let by_number =
                p.revisions.iter().find(|r| p.revision_number(r.id).is_some_and(|x| x.eq_ignore_ascii_case(n)));
            let by_text = || p.revisions.iter().find(|r| r.description.trim().eq_ignore_ascii_case(n));
            by_number.or_else(by_text).map(|r| r.id).ok_or_else(|| EngineError::not_found(format!("no revision {n:?}")))
        }
    }
}

/// A revision as the commands show it.
pub(crate) fn revision_json(p: &Project, r: &Revision) -> Value {
    let sheets: Vec<Value> = p
        .views
        .values()
        .filter(|v| matches!(v.kind, ViewKind::Sheet { .. }) && p.sheet_revisions(v.id).contains(&r.id))
        .map(|v| json!({"id": v.id.0, "name": v.name}))
        .collect();
    json!({
        "id": r.id.0,
        "number": p.revision_number(r.id),
        "index": p.revision_index(r.id),
        "date": r.date,
        "description": r.description,
        "issued_to": r.issued_to,
        "issued_by": r.issued_by,
        "issued": r.issued,
        "clouds": p.revision_clouds(r.id),
        "sheets": sheets,
    })
}

/// The texts a revision command may change, checked.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RevisionTexts {
    /// Date, `YYYY-MM-DD`; empty to clear.
    #[serde(default)]
    pub date: Option<String>,
    /// What the revision changes.
    #[serde(default)]
    pub description: Option<String>,
    /// Who it is issued to.
    #[serde(default)]
    pub issued_to: Option<String>,
    /// Who issues it.
    #[serde(default)]
    pub issued_by: Option<String>,
}

impl RevisionTexts {
    fn apply(self, r: &mut Revision) -> Result<()> {
        let trim = |t: String| t.trim().to_string();
        if let Some(v) = self.date {
            r.date = trim(v);
        }
        if let Some(v) = self.description {
            r.description = trim(v);
        }
        if let Some(v) = self.issued_to {
            r.issued_to = trim(v);
        }
        if let Some(v) = self.issued_by {
            r.issued_by = trim(v);
        }
        match r.check() {
            Some(why) => Err(EngineError::invalid(why)),
            None => Ok(()),
        }
    }
}

/// The project's revisions in sequence, each with its number as written,
/// date, description, who it is issued to and by, whether it is issued,
/// how many clouds mark it and the sheets that list it; and how revisions
/// are numbered.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RevisionsList {}

impl Command for RevisionsList {
    const NAME: &'static str = "revisions_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        Ok(json!({
            "numbering": p.revision_numbering.code(),
            "revisions": p.revisions.iter().map(|r| revision_json(p, r)).collect::<Vec<_>>(),
        }))
    }
}

/// Add a revision at the end of the sequence (its number is the next one).
/// Revision clouds drawn after it mark it by default.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RevisionCreate {
    #[serde(flatten)]
    pub texts: RevisionTexts,
}

impl Command for RevisionCreate {
    const NAME: &'static str = "revision_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        if s.project().revisions.len() >= MAX_REVISIONS {
            return Err(EngineError::invalid(format!("at most {MAX_REVISIONS} revisions")));
        }
        let mut r = Revision::new(RevisionId(0));
        self.texts.apply(&mut r)?;
        let id = edit(s, t!("tx-revision-create"), |e| {
            r.id = RevisionId(e.alloc_id());
            let id = r.id;
            e.revisions_mut().push(r);
            Ok(id)
        })?;
        let p = s.project();
        p.revision(id).map(|r| revision_json(p, r)).ok_or_else(|| EngineError::not_found("revision"))
    }
}

/// Change a revision: its texts, whether it is issued (the clouds of an
/// issued revision cannot be changed, moved or deleted until it is
/// reopened), or its place in the sequence (`index`, from 1; the numbers
/// follow). `numbering` sets how all revisions are numbered.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RevisionSet {
    /// The revision: id, number as written, or description.
    #[serde(default)]
    pub revision: Option<Ref>,
    #[serde(flatten)]
    pub texts: RevisionTexts,
    /// Issued: its clouds are kept as they are.
    #[serde(default)]
    pub issued: Option<bool>,
    /// Move it to this place in the sequence (1 is the first).
    #[serde(default)]
    pub index: Option<usize>,
    /// How revisions are numbered: `numeric` (1, 2…) or `alphabetic` (A, B…).
    #[serde(default)]
    pub numbering: Option<String>,
}

impl Command for RevisionSet {
    const NAME: &'static str = "revision_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = self.revision.as_ref().map(|r| revision(p, r)).transpose()?;
        let numbering =
            match self.numbering.as_deref() {
                Some(code) => Some(RevisionNumbering::from_code(code).ok_or_else(|| {
                    EngineError::invalid(format!("unknown numbering {code:?}: numeric or alphabetic"))
                })?),
                None => None,
            };
        let changes_revision = self.issued.is_some()
            || self.index.is_some()
            || [&self.texts.date, &self.texts.description, &self.texts.issued_to, &self.texts.issued_by]
                .iter()
                .any(|t| t.is_some());
        let target = match (id, changes_revision) {
            (Some(id), _) => Some(id),
            (None, false) => None,
            (None, true) => return Err(EngineError::invalid("name the revision to change")),
        };
        let mut changed = target.and_then(|id| p.revision(id).cloned());
        if let Some(r) = &mut changed {
            self.texts.apply(r)?;
            if let Some(v) = self.issued {
                r.issued = v;
            }
        }
        let count = p.revisions.len();
        if let Some(i) = self.index
            && !(1..=count).contains(&i)
        {
            return Err(EngineError::invalid(format!("the index runs from 1 to {count}")));
        }
        edit(s, t!("tx-revision-set"), |e| {
            if let Some(n) = numbering {
                *e.revision_numbering_mut() = n;
            }
            if let Some(r) = changed {
                let list = e.revisions_mut();
                let Some(at) = list.iter().position(|x| x.id == r.id) else {
                    return Err(EngineError::not_found("revision"));
                };
                list.remove(at);
                let to = self.index.map_or(at, |i| i - 1).min(list.len());
                list.insert(to, r);
            }
            Ok(())
        })?;
        let p = s.project();
        Ok(match target.and_then(|id| p.revision(id)) {
            Some(r) => revision_json(p, r),
            None => json!({"numbering": p.revision_numbering.code()}),
        })
    }
}

/// Delete a revision. Refused while clouds mark it, unless they are
/// deleted too (`delete_clouds`) or given to another revision (`move_to`).
/// Sheets stop listing it; the numbers of the later ones go down by one.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RevisionDelete {
    /// The revision: id, number as written, or description.
    pub revision: Ref,
    /// Delete its clouds too.
    #[serde(default)]
    pub delete_clouds: bool,
    /// Give its clouds to this revision instead.
    #[serde(default)]
    pub move_to: Option<Ref>,
}

impl Command for RevisionDelete {
    const NAME: &'static str = "revision_delete";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = revision(p, &self.revision)?;
        let to = self.move_to.as_ref().map(|r| revision(p, r)).transpose()?;
        if to == Some(id) {
            return Err(EngineError::invalid("move the clouds to another revision"));
        }
        let clouds: Vec<cc_core::ElementId> = p
            .elements
            .values()
            .filter(|e| matches!(&e.kind, ElementKind::RevisionCloud(r) if r.revision == Some(id)))
            .map(|e| e.id)
            .collect();
        if !clouds.is_empty() && !self.delete_clouds && to.is_none() {
            return Err(EngineError::rejected(t!("msg-revision-has-clouds", "count" => clouds.len())));
        }
        edit(s, t!("tx-revision-delete"), |e| {
            for c in &clouds {
                if self.delete_clouds {
                    e.remove_element(*c);
                } else if let Some(el) = e.element_mut(*c)
                    && let ElementKind::RevisionCloud(r) = &mut el.kind
                {
                    r.revision = to;
                }
            }
            e.revisions_mut().retain(|r| r.id != id);
            let sheets: Vec<cc_core::ViewId> = e.project().views.keys().copied().collect();
            for v in sheets {
                if let Some(ViewKind::Sheet { revisions, .. }) = e.view_mut(v).map(|v| &mut v.kind)
                    && revisions.contains(&id)
                {
                    revisions.retain(|r| *r != id);
                }
            }
            Ok(())
        })?;
        Ok(json!({"deleted": id.0, "clouds": clouds.len()}))
    }
}

/// The default revision cloud type, creating one if the project has none.
fn cloud_type(e: &mut cc_core::EditCtx) -> ElementTypeId {
    if let Some(t) = e.project().default_type(Category::RevisionCloud) {
        return t;
    }
    let id = ElementTypeId(e.alloc_id());
    let data = TypeData::RevisionCloud {};
    e.add_type(ElementType {
        id,
        name: t!("tpl-type-revision-cloud"),
        data,
        info: Default::default(),
        uid: Default::default(),
    })
}

/// Refuse a change to a cloud of an issued revision.
pub(crate) fn check_open(p: &Project, revision: Option<RevisionId>) -> Result<()> {
    match revision.and_then(|id| p.revision(id)) {
        Some(r) if r.issued => {
            let number = p.revision_number(r.id).unwrap_or_default();
            Err(EngineError::rejected(t!("msg-revision-issued", "number" => number)))
        }
        _ => Ok(()),
    }
}

/// The revision clouds before an edit: copies of those of issued
/// revisions, and the revision of each.
#[derive(Default)]
pub(crate) struct Clouds {
    issued: Vec<cc_core::Element>,
    revision_of: std::collections::BTreeMap<cc_core::ElementId, Option<RevisionId>>,
}

/// The revision clouds of `p`, to compare after an edit.
pub(crate) fn issued_clouds(p: &Project) -> Clouds {
    if p.revisions.is_empty() {
        return Clouds::default();
    }
    let issued = |id: Option<RevisionId>| id.and_then(|id| p.revision(id)).is_some_and(|r| r.issued);
    let mut out = Clouds::default();
    for e in p.elements.values() {
        if let ElementKind::RevisionCloud(r) = &e.kind {
            out.revision_of.insert(e.id, r.revision);
            if issued(r.revision) {
                out.issued.push(e.clone());
            }
        }
    }
    out
}

/// Refuse an edit that changed, moved or deleted a cloud of a revision
/// still issued after it, or put a cloud into an issued revision.
pub(crate) fn check_issued(before: &Clouds, p: &Project) -> Result<()> {
    let issued = |id: Option<RevisionId>| id.and_then(|id| p.revision(id)).is_some_and(|r| r.issued);
    for old in &before.issued {
        let ElementKind::RevisionCloud(r) = &old.kind else { continue };
        if issued(r.revision) && p.element(old.id) != Some(old) {
            return check_open(p, r.revision);
        }
    }
    for e in p.elements.values() {
        if let ElementKind::RevisionCloud(r) = &e.kind
            && before.revision_of.get(&e.id) != Some(&r.revision)
            && issued(r.revision)
        {
            return check_open(p, r.revision);
        }
    }
    Ok(())
}

/// Draw a revision cloud in a 2D view (plan, ceiling plan, elevation,
/// section, legend or drafting view) around what a revision changes: the
/// closed loops of `curves` in the view's drawing coordinates (meters),
/// drawn with scalloped edges and the revision's number in a triangle.
/// Sheets list the revisions of the clouds in the views placed on them.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RevisionCloudCreate {
    /// View id or name.
    pub view: Ref,
    /// The curves, closed into loops, as for sketches (`line`, `arc`,
    /// `circle`, `ellipse`, `rectangle`, `polygon`).
    pub curves: Vec<CurveArg>,
    /// The revision it marks: id, number as written, or description
    /// (default: the last revision not issued). A project with no
    /// revision gets one.
    #[serde(default)]
    pub revision: Option<Ref>,
}

impl Command for RevisionCloudCreate {
    const NAME: &'static str = "revision_cloud_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let (view, level) = region_view(p, &self.view)?;
        let given = self.revision.as_ref().map(|r| revision(p, r)).transpose()?;
        check_open(p, given)?;
        let open = p.revisions.iter().rev().find(|r| !r.issued).map(|r| r.id);
        let sketch = sketch_of(&self.curves)?;
        let shape = profile(&sketch)?;
        super::create::check_openings(&shape.outline, &shape.openings)?;
        let mut region = Region {
            view,
            outline: shape.outline,
            openings: shape.openings,
            sketch: Some(sketch),
            boundary: None,
            revision: None,
        };
        if !region.is_valid() {
            return Err(EngineError::invalid("the cloud has no area or is out of bounds"));
        }
        let id = edit(s, t!("tx-create-revision-cloud"), |e| {
            let revision = match given.or(open) {
                Some(r) => r,
                None => {
                    let id = RevisionId(e.alloc_id());
                    e.revisions_mut().push(Revision::new(id));
                    id
                }
            };
            region.revision = Some(revision);
            let type_id = cloud_type(e);
            Ok(add_element(e, level, type_id, ElementKind::RevisionCloud(region)))
        })?;
        let p = s.project();
        let revision = match p.element(id).map(|e| &e.kind) {
            Some(ElementKind::RevisionCloud(r)) => r.revision.and_then(|r| p.revision_number(r)),
            _ => None,
        };
        Ok(json!({ "id": id.0, "revision": revision }))
    }
}

/// The revisions a sheet lists: those of the clouds in the views placed
/// on it, then the ones set on it by hand; `sheet_set { revisions }` sets
/// the latter.
pub(crate) fn sheet_revisions_json(p: &Project, sheet: cc_core::ViewId) -> Value {
    let by_hand = match p.view(sheet).map(|v| &v.kind) {
        Some(ViewKind::Sheet { revisions, .. }) => revisions.clone(),
        _ => Vec::new(),
    };
    p.sheet_revisions(sheet)
        .into_iter()
        .filter_map(|id| p.revision(id))
        .map(|r| {
            json!({
                "id": r.id.0,
                "number": p.revision_number(r.id),
                "date": r.date,
                "description": r.description,
                "by_hand": by_hand.contains(&r.id),
            })
        })
        .collect()
}

/// Revisions by reference, each once.
pub(crate) fn revision_list(p: &Project, refs_: &[Ref]) -> Result<Vec<RevisionId>> {
    let mut out = Vec::new();
    for r in refs_ {
        let id = revision(p, r)?;
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// A `params` patch for a revision cloud with its revision given by id,
/// number as written or description turned into the model's form.
pub(crate) fn normalize_patch(p: &Project, patch: &Value) -> Result<Value> {
    let mut patch = patch.clone();
    if let Some(given) = patch.get("revision").filter(|v| !v.is_null()) {
        let r: Ref = serde_json::from_value(given.clone()).map_err(|e| EngineError::invalid(e.to_string()))?;
        let id = revision(p, &r)?;
        if let Some(o) = patch.as_object_mut() {
            o.insert("revision".into(), json!(id.0));
        }
    }
    if patch.get("boundary").is_some() {
        return Err(EngineError::invalid("a revision cloud has no boundary style"));
    }
    Ok(patch)
}
