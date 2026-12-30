use std::path::Path;

use tauri::{AppHandle, State};
use walkdir::WalkDir;

use super::shortcuts::ensure_not_root;
use super::workspace::{ensure_project_marker, is_project_dir, load_settings, workspace_path, ProjectMeta};
use super::zip_import::folder_entrypoint;
use crate::cloud::mirror::account_folders::of_every_account;
use crate::cloud::mirror::layout::is_inside;
use crate::cloud::mirror::records::holds_records;
use crate::db::Store;

fn project_inside(folder: &Path) -> Option<String> {
    WalkDir::new(folder)
        .min_depth(1)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .find(|entry| entry.file_type().is_dir() && is_project_dir(entry.path()))
        .map(|entry| entry.file_name().to_string_lossy().to_string())
}

fn check_sync_folders(app: &AppHandle, store: &Store, path: &str) -> Result<(), String> {
    for sync_folder in of_every_account(app, store, &load_settings(app, store)?) {
        if is_inside(&sync_folder.path, path) {
            return Err("This folder is kept in sync with Typserif, so it cannot become a project".to_string());
        }
        if is_inside(path, &sync_folder.path) && holds_records(store, path)? {
            return Err("This folder is synced with Typserif. Turn it into a project from the cloud drive instead".to_string());
        }
    }
    Ok(())
}

#[tauri::command(async)]
pub fn turn_folder_into_project(app: AppHandle, store: State<'_, Store>, path: String) -> Result<(), String> {
    ensure_not_root(&path)?;
    let folder = workspace_path(&app, &store, &path)?;
    if path.is_empty() || !folder.is_dir() {
        return Err("Choose a folder inside the workspace".to_string());
    }
    if is_project_dir(&folder) || store.has_project(&path)? {
        return Err("This folder is already a project".to_string());
    }
    check_sync_folders(&app, &store, &path)?;
    if let Some(name) = project_inside(&folder) {
        return Err(format!("This folder already holds the project '{name}'. Move it out first"));
    }
    let entrypoint = folder_entrypoint(&folder)?.ok_or("Add a Typst or LaTeX file to this folder first")?;

    store.unlink_documents_inside(&path)?;
    store.save_meta(&path, &ProjectMeta { entrypoint, ..Default::default() })?;
    ensure_project_marker(&folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_inside_a_folder_are_found() {
        let folder = std::env::temp_dir().join(format!("typserif-folder-project-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("parts/thesis")).unwrap();
        assert_eq!(project_inside(&folder), None);

        ensure_project_marker(&folder.join("parts/thesis")).unwrap();
        let found = project_inside(&folder);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found.as_deref(), Some("thesis"));
    }
}
