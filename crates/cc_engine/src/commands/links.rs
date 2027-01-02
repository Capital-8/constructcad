//! Linked models (see [`cc_core::link`]): other projects and IFC models
//! shown in this one where a link places them, read from their files by the
//! session ([`Session::read_link`]).

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::Ref;
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::link::{MAX_LINKS, ModelLink};
use cc_core::{LinkId, Project};
use glam::DVec3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// A link by id or name.
pub(crate) fn link(p: &Project, r: &Ref) -> Result<LinkId> {
    match r {
        Ref::Id(id) => {
            let id = LinkId(*id);
            p.link(id).map(|_| id).ok_or_else(|| EngineError::not_found(format!("no linked model with id {}", id.0)))
        }
        Ref::Name(n) => p
            .links
            .iter()
            .find(|l| l.name.trim().eq_ignore_ascii_case(n.trim()))
            .map(|l| l.id)
            .ok_or_else(|| EngineError::not_found(format!("no linked model {:?}", n.trim()))),
    }
}

/// A link as the commands show it: what the project keeps, the file it
/// reads, and whether it was read (with its levels and elements) or why not.
fn link_json(s: &mut Session, id: LinkId) -> Value {
    s.sync();
    let Some(l) = s.project().link(id).cloned() else { return Value::Null };
    let file = s.link_path(&l);
    let read = s.geom().links.iter().find(|m| m.link.id == id);
    let mut out = json!({
        "id": l.id.0,
        "name": l.name,
        "path": l.path,
        "file": file,
        "offset": [l.offset.x, l.offset.y, l.offset.z],
        "rotation": l.rotation,
        "visible": l.visible,
        "halftone": l.halftone,
        "loaded": read.is_some(),
    });
    if let Some(m) = read {
        out["project"] = json!(m.project.info.name);
        out["elements"] = json!(m.project.elements.len());
        out["levels"] = m.project.levels.iter().map(|lv| json!({"name": lv.name, "elevation": lv.elevation})).collect();
    }
    if let Some(e) = s.link_error(id) {
        out["error"] = json!(e);
    }
    out
}

/// The path to keep for `file`: relative to the folder of the document's
/// file when it lies under it, else as given.
pub(super) fn kept_path(s: &Session, file: &Path) -> String {
    if let Some(dir) = s.doc.path.as_ref().and_then(|p| p.parent())
        && let Ok(rel) = file.strip_prefix(dir)
    {
        return rel.to_string_lossy().replace('\\', "/");
    }
    file.to_string_lossy().into_owned()
}

fn check_name(p: &Project, name: &str, except: Option<LinkId>) -> Result<String> {
    let name = name.trim();
    if p.links.iter().any(|l| Some(l.id) != except && l.name.trim().eq_ignore_ascii_case(name)) {
        return Err(EngineError::rejected(t!("msg-name-taken", "name" => name)));
    }
    Ok(name.to_string())
}

fn offset(v: Option<[f64; 3]>) -> Option<DVec3> {
    v.map(DVec3::from_array)
}

/// The project's linked models: name, path kept and file read, offset
/// `[x, y, z]` (meters), rotation (degrees about the vertical), whether
/// shown and halftone, and whether the file was read (`loaded`, with the
/// linked project's name, level names and elevations and element count) or
/// why not (`error`).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct LinksList {}

impl Command for LinksList {
    const NAME: &'static str = "links_list";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let ids: Vec<LinkId> = s.project().links.iter().map(|l| l.id).collect();
        Ok(ids.into_iter().map(|id| link_json(s, id)).collect())
    }
}

/// Link a model: another project (`.ccad`) or an IFC file (`.ifc`), shown
/// where `offset` and `rotation` place its origin. Views draw it with the
/// model; it cannot be picked or changed. The file is read now (refused if
/// it cannot be) and kept relative to this project's folder when it lies
/// under it. A linked project's own links are not shown.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkAdd {
    /// The file to link.
    pub path: PathBuf,
    /// Name (unique; default: the file's name).
    #[serde(default)]
    pub name: Option<String>,
    /// Where its origin stands `[x, y, z]` (meters; default the origin).
    #[serde(default)]
    pub offset: Option<[f64; 3]>,
    /// Its turn about the vertical (degrees, counter-clockwise).
    #[serde(default)]
    pub rotation: Option<f64>,
    /// Draw its lines faint in 2D views.
    #[serde(default)]
    pub halftone: bool,
}

impl Command for LinkAdd {
    const NAME: &'static str = "link_add";
    const KIND: CommandKind = CommandKind::Edit;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_read("path", &self.path)?;
        if s.project().links.len() >= MAX_LINKS {
            return Err(EngineError::invalid(format!("at most {MAX_LINKS} linked models")));
        }
        let stem = self.path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let name = check_name(s.project(), self.name.as_deref().unwrap_or(&stem), None)?;
        // Read now: a file that cannot be read is not linked.
        s.read_link(&self.path)?;
        let mut l = ModelLink {
            id: LinkId(0),
            name,
            path: kept_path(s, &self.path),
            offset: offset(self.offset).unwrap_or(DVec3::ZERO),
            rotation: self.rotation.unwrap_or(0.0),
            visible: true,
            halftone: self.halftone,
        };
        if let Some(why) = l.check() {
            return Err(EngineError::invalid(why));
        }
        let id = edit(s, t!("tx-link-add"), |e| {
            l.id = LinkId(e.alloc_id());
            let id = l.id;
            e.links_mut().push(l);
            Ok(id)
        })?;
        Ok(link_json(s, id))
    }
}

/// Change a linked model: its name, file, placement, or whether it is
/// shown or halftone.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct LinkSet {
    /// The link: id or name.
    pub link: Ref,
    /// New name (unique).
    #[serde(default)]
    pub name: Option<String>,
    /// Another file (read now; refused if it cannot be).
    #[serde(default)]
    pub path: Option<PathBuf>,
    /// Where its origin stands `[x, y, z]` (meters).
    #[serde(default)]
    pub offset: Option<[f64; 3]>,
    /// Its turn about the vertical (degrees, counter-clockwise).
    #[serde(default)]
    pub rotation: Option<f64>,
    /// Whether views show it.
    #[serde(default)]
    pub visible: Option<bool>,
    /// Draw its lines faint in 2D views.
    #[serde(default)]
    pub halftone: Option<bool>,
}

impl Command for LinkSet {
    const NAME: &'static str = "link_set";
    const KIND: CommandKind = CommandKind::Edit;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = link(s.project(), &self.link)?;
        let mut l = s.project().link(id).cloned().ok_or_else(|| EngineError::not_found("linked model"))?;
        if let Some(n) = &self.name {
            l.name = check_name(s.project(), n, Some(id))?;
        }
        if let Some(path) = &self.path {
            s.require_read("path", path)?;
            s.read_link(path)?;
            l.path = kept_path(s, path);
        }
        if let Some(o) = offset(self.offset) {
            l.offset = o;
        }
        if let Some(r) = self.rotation {
            l.rotation = r;
        }
        if let Some(v) = self.visible {
            l.visible = v;
        }
        if let Some(h) = self.halftone {
            l.halftone = h;
        }
        if let Some(why) = l.check() {
            return Err(EngineError::invalid(why));
        }
        edit(s, t!("tx-link-set"), |e| {
            if let Some(slot) = e.links_mut().iter_mut().find(|x| x.id == id) {
                *slot = l;
            }
            Ok(())
        })?;
        Ok(link_json(s, id))
    }
}

/// Remove a linked model (its file stays as it is).
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct LinkRemove {
    /// The link: id or name.
    pub link: Ref,
}

impl Command for LinkRemove {
    const NAME: &'static str = "link_remove";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let id = link(s.project(), &self.link)?;
        edit(s, t!("tx-link-remove"), |e| {
            e.links_mut().retain(|l| l.id != id);
            Ok(())
        })?;
        Ok(json!({"removed": id.0}))
    }
}

/// Read every linked model again from its file (after it changed) and
/// redraw what shows them; returns the links as `links_list` does.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct LinkReload {}

impl Command for LinkReload {
    const NAME: &'static str = "link_reload";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.reload_links();
        LinksList {}.run(s)
    }
}
