//! Save as Template (*File → Save as Template…*, issue #633): asks whether
//! the model's elements go along, then where to write the template
//! (`project_template_save`). The New Project dialog lists the templates of
//! the templates folder (see [`crate::preferences::Preferences::templates_dir`]).

use crate::dialog::Dialog;
use crate::settings;
use crate::state::AppState;
use crate::t;
use crate::theme;
use cc_engine::commands::project_template::{EXTENSION, ProjectTemplateSave};
use egui::Context;
use std::path::{Path, PathBuf};

pub fn open(state: &mut AppState) {
    state.dialogs.template_save.get_or_insert(false);
}

pub fn show(ctx: &Context, state: &mut AppState) {
    let Some(mut elements) = state.dialogs.template_save else { return };
    let mut save = None;
    let response = Dialog::new("template-save", t!("template-save-title")).width(460.0).show(
        ctx,
        |ui| {
            ui.add(egui::Label::new(theme::muted(t!("template-save-intro"))).wrap());
            let label = t!("template-elements");
            settings::setting_row(ui, &label, Some(&t!("template-elements-hint")), |ui| {
                settings::switch(ui, &mut elements, &label)
            });
        },
        |f| {
            save = Some(f.primary(t!("template-save-button")));
            f.secondary(t!("action-cancel"));
        },
    );
    state.dialogs.template_save = Some(elements);
    if response.clicked.is_some() && response.clicked == save {
        // Without a file picked the dialog stays.
        let Some(path) = pick(state) else { return };
        write(state, &path, elements);
        state.dialogs.template_save = None;
    } else if response.clicked.is_some() || response.dismissed {
        state.dialogs.template_save = None;
    }
}

/// Ask where to write the template, starting in the templates folder.
fn pick(state: &AppState) -> Option<PathBuf> {
    let name = state.project().info.name.trim().to_string();
    let mut dialog = rfd::FileDialog::new()
        .add_filter(t!("file-filter-template"), &[EXTENSION])
        .set_file_name(format!("{name}.{EXTENSION}"));
    if let Some(dir) = state.prefs.templates_dir() {
        // Made on the first use, so the dialog can start there.
        std::fs::create_dir_all(&dir).ok();
        dialog = dialog.set_directory(dir);
    }
    dialog.save_file()
}

/// Run `project_template_save`.
pub(crate) fn write(state: &mut AppState, path: &Path, elements: bool) {
    match state.session.run(ProjectTemplateSave { path: path.to_path_buf(), elements }) {
        Ok(out) => {
            let path = out["path"].as_str().map_or_else(|| path.display().to_string(), str::to_string);
            state.message = t!("msg-template-saved", "path" => path);
        }
        Err(e) => state.dialogs.error = Some(t!("msg-save-failed", "error" => e.message)),
    }
}
