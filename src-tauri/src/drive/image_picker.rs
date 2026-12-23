use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};
use walkdir::{DirEntry, WalkDir};

use crate::db::Store;
use crate::drive::assets::{assets_dir, is_image, unique_destination, ASSETS_DIR};
use crate::drive::workspace::{relative_path, workspace_path, workspace_root};

const MAX_IMAGES_PER_FOLDER: usize = 2000;
const MAX_SCANNED_ENTRIES: usize = 50_000;
const SKIPPED_FOLDER: &str = "node_modules";

#[derive(Serialize)]
pub struct WorkspaceImage {
    name: String,
    path: String,
}

fn is_listed(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    entry.depth() == 0 || !(name.starts_with('.') || name == SKIPPED_FOLDER)
}

fn images_in(root: &Path, browse_path: &str) -> Vec<WorkspaceImage> {
    WalkDir::new(root)
        .into_iter()
        .filter_entry(is_listed)
        .take(MAX_SCANNED_ENTRIES)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let relative = relative_path(root, entry.path()).filter(|_| is_image(&name))?;
            let path = if browse_path.is_empty() { relative } else { format!("{browse_path}/{relative}") };
            Some(WorkspaceImage { name, path })
        })
        .take(MAX_IMAGES_PER_FOLDER)
        .collect()
}

#[tauri::command(async)]
pub fn list_workspace_images(app: AppHandle, store: State<'_, Store>) -> Result<Vec<WorkspaceImage>, String> {
    let mut images = images_in(&workspace_root(&app, &store)?, "");
    for shortcut in store.shortcuts()?.into_iter().filter(|shortcut| shortcut.available) {
        images.extend(images_in(Path::new(&shortcut.path), &shortcut.browse_path));
    }
    images.extend(images_in(&assets_dir(&app, &store)?, ASSETS_DIR));
    Ok(images)
}

fn have_same_content(first: &Path, second: &Path) -> bool {
    let size = |path: &Path| std::fs::metadata(path).map(|details| details.len()).ok();
    size(second).is_some() && size(first) == size(second) && std::fs::read(first).ok() == std::fs::read(second).ok()
}

#[tauri::command(async)]
pub fn copy_image_to_folder(app: AppHandle, store: State<'_, Store>, path: String, folder: String) -> Result<String, String> {
    let source = workspace_path(&app, &store, &path)?;
    let name = source.file_name().ok_or("The image has no name")?.to_string_lossy().to_string();
    if !is_image(&name) {
        return Err("Not an image file".to_string());
    }
    let folder = workspace_path(&app, &store, &folder)?;
    if have_same_content(&source, &folder.join(&name)) {
        return Ok(name);
    }
    let destination = unique_destination(&folder, &name);
    std::fs::copy(&source, &destination).map_err(|error| error.to_string())?;
    Ok(destination.file_name().unwrap_or_default().to_string_lossy().to_string())
}
