//! Project templates of the user (issue #633): a project's setup kept in a
//! file of its own (`.cctpl`, the project format) that new projects start
//! from. Starting one never opens the file itself, so saving the new project
//! cannot overwrite it.

use crate::error::{EngineError, Result};
use crate::registry::{Command, CommandKind};
use crate::session::{Session, guard};
use crate::t;
use cc_core::{Document, ElementId, Project, Uid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The extension of template files.
pub const EXTENSION: &str = "cctpl";
/// Most templates listed from a folder.
const MAX_LISTED: usize = 500;

/// The template `project` makes: its setup (units, levels, materials, types,
/// views, sheets, styles), without its name, number, client, address and
/// place, and without the model's elements unless `elements`.
pub fn template_of(project: &Project, elements: bool) -> Project {
    let mut doc = Document::new(project.clone());
    if !elements {
        let all: Vec<ElementId> = doc.project.elements.keys().copied().collect();
        doc.edit("template", |e| {
            for id in all {
                e.remove_element(id);
            }
        });
    }
    let mut p = doc.project;
    for text in [&mut p.info.name, &mut p.info.number, &mut p.info.client, &mut p.info.address] {
        text.clear();
    }
    p.info.site = None;
    p
}

/// A new project from the template file `path` (a project file does too):
/// with ids of its own, so it is another project for the programs it is
/// exported to, and the number of repairs the file needed.
pub fn project_from_template(path: &Path) -> Result<(Project, usize)> {
    let (session, repairs) = Session::open(path)?;
    let mut p = session.doc.project;
    p.info.uid = Uid::generate();
    for e in p.elements.values_mut() {
        e.uid = Uid::generate();
    }
    if p.info.name.trim().is_empty() {
        p.info.name = t!("tpl-project-name");
    }
    Ok((p, repairs))
}

/// The template files of `folder`, by name; empty when it cannot be read.
pub fn templates_in(folder: &Path) -> Vec<PathBuf> {
    let is_template = |p: &PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION)) && p.is_file();
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut found: Vec<PathBuf> =
        entries.filter_map(|e| Some(e.ok()?.path())).filter(is_template).take(MAX_LISTED).collect();
    found.sort_by_key(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()));
    found
}

/// Whether `a` and `b` are one file.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Save the project's setup as a template for new projects (`project_new`
/// with `file`): its units, levels, materials, types, views and view
/// templates, schedules, sheets and title blocks, styles, filters, phases
/// and author; not its name, number, client, address or place, nor the
/// model's elements. The open project, its file and its unsaved changes
/// stay as they are.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectTemplateSave {
    /// Path of the template file to write (.cctpl; the extension is added when there is none).
    pub path: PathBuf,
    /// Keep the model's elements too: grids, a base building (default: only the setup).
    #[serde(default)]
    pub elements: bool,
}

impl Command for ProjectTemplateSave {
    const NAME: &'static str = "project_template_save";
    const KIND: CommandKind = CommandKind::File;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        let mut path = self.path;
        // Checked as given: the extension names the same grant.
        s.require_write("path", &path)?;
        if path.extension().is_none() {
            path.set_extension(EXTENSION);
            s.require_write("path", &path)?;
        }
        // The open project would otherwise be replaced by its own template.
        if s.doc.path.as_deref().is_some_and(|open| same_file(open, &path)) {
            return Err(EngineError::rejected("that is the open project's file: save the template to another one"));
        }
        let template = template_of(s.project(), self.elements);
        guard(|| cc_core::save(&template, &path))??;
        Ok(json!({ "path": path, "elements": template.elements.len() }))
    }
}
