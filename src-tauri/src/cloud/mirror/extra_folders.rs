use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::AppHandle;

use super::account_folders;
use super::layout::{is_inside, safe_name, SHARED_FOLDER, TEAMS_FOLDER};
use super::pass::PERSONAL_SPACE;
use super::records::{self, Kind};
use crate::db::Store;
use crate::drive::shortcuts::{create_shortcut, SHORTCUT_PREFIX};
use crate::drive::workspace::{is_project_dir, load_settings, relative_path, save_settings, workspace_path, workspace_root};
use crate::join_path;

#[derive(Serialize, Clone)]
pub struct ExtraFolder {
    pub path: String,
    pub name: String,
    pub location: String,
    pub available: bool,
}

fn location_of(app: &AppHandle, store: &Store, path: &str) -> Result<PathBuf, String> {
    let Some(rest) = path.strip_prefix(SHORTCUT_PREFIX) else {
        return Ok(workspace_root(app, store)?.join(path));
    };
    let (id, inner) = rest.split_once('/').unwrap_or((rest, ""));
    let shortcut = store.shortcut(id)?.ok_or("This shortcut no longer exists")?;
    let folder = PathBuf::from(shortcut.path);
    Ok(if inner.is_empty() { folder } else { folder.join(inner) })
}

fn folder_name(location: &Path) -> String {
    location.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
}

pub fn load(app: &AppHandle, store: &Store, paths: &[String]) -> Vec<ExtraFolder> {
    paths
        .iter()
        .map(|path| {
            let location = location_of(app, store, path).unwrap_or_else(|_| PathBuf::from(path));
            ExtraFolder {
                path: path.clone(),
                name: folder_name(&location),
                location: location.to_string_lossy().to_string(),
                available: workspace_path(app, store, path).is_ok_and(|full| full.is_dir()),
            }
        })
        .collect()
}

pub fn real_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub fn overlaps(first: &Path, second: &Path) -> bool {
    first.starts_with(second) || second.starts_with(first)
}

fn check_no_overlap(folder: &Path, extras: &[ExtraFolder]) -> Result<(), String> {
    match extras.iter().find(|extra| overlaps(folder, &real_path(Path::new(&extra.location)))) {
        Some(extra) => Err(format!("This folder and '{}' are the same or inside each other", extra.location)),
        None => Ok(()),
    }
}

pub fn check_main_folder(app: &AppHandle, store: &Store, main_folder: &str, extra_paths: &[String]) -> Result<(), String> {
    let main = real_path(&workspace_root(app, store)?).join(main_folder);
    check_no_overlap(&real_path(&main), &load(app, store, extra_paths))
}

fn check_name(app: &AppHandle, store: &Store, name: &str, extras: &[ExtraFolder]) -> Result<(), String> {
    if name.is_empty() {
        return Err("A whole disk cannot be kept in sync. Choose a folder on it".to_string());
    }
    if [TEAMS_FOLDER, SHARED_FOLDER].contains(&name) {
        return Err(format!("'{name}' is a reserved name. Rename the folder first"));
    }
    let used_in_drive = records::load(store, PERSONAL_SPACE)?
        .iter()
        .filter(|record| record.kind == Kind::Folder && record.folder_id.is_none() && safe_name(&record.name) == name)
        .any(|record| workspace_path(app, store, &record.path).is_ok_and(|full| full.exists()));
    if used_in_drive || extras.iter().any(|extra| extra.name == name) {
        return Err(format!("Your drive already has a folder named '{name}'. Rename one of them first"));
    }
    Ok(())
}

fn app_path(app: &AppHandle, store: &Store, picked: &str, folder: &Path) -> Result<String, String> {
    if let Some(relative) = relative_path(&real_path(&workspace_root(app, store)?), folder) {
        return Ok(relative);
    }
    for shortcut in store.shortcuts()? {
        let shortcut_folder = real_path(Path::new(&shortcut.path));
        match relative_path(&shortcut_folder, folder) {
            Some(relative) if relative.is_empty() => return Ok(shortcut.browse_path),
            Some(relative) => return Ok(join_path(&shortcut.browse_path, &relative)),
            None if shortcut_folder.starts_with(folder) => {
                return Err(format!("The sidebar folder '{}' is inside this folder. Remove it from the sidebar first", shortcut.name));
            }
            None => {}
        }
    }
    create_shortcut(store, picked.to_string()).map(|shortcut| shortcut.browse_path)
}

pub fn add(app: &AppHandle, store: &Store, picked: &str) -> Result<(), String> {
    let mut settings = load_settings(app, store)?;
    let mut folders = account_folders::active(&settings);
    let main_folder = folders.folder.clone().ok_or("Turn on the sync folder first")?;
    let folder = real_path(Path::new(picked));
    if !folder.is_dir() {
        return Err(format!("'{picked}' is not a folder"));
    }
    if is_project_dir(&folder) {
        return Err(format!("'{picked}' is a project. Choose the folder that holds it"));
    }
    let main = real_path(&real_path(&workspace_root(app, store)?).join(main_folder));
    if overlaps(&folder, &main) {
        return Err(format!("'{picked}' and the main sync folder are the same or inside each other"));
    }
    let extras = load(app, store, &folders.extra_folders);
    check_no_overlap(&folder, &extras)?;
    account_folders::claim(app, store, &mut settings, &folder)?;
    check_name(app, store, &folder_name(Path::new(picked)), &extras)?;

    folders.extra_folders.push(app_path(app, store, picked, &folder)?);
    account_folders::set_active(&mut settings, folders)?;
    save_settings(store, &settings)
}

pub fn remove(app: &AppHandle, store: &Store, path: &str) -> Result<(), String> {
    let mut settings = load_settings(app, store)?;
    let mut folders = account_folders::active(&settings);
    if !folders.extra_folders.iter().any(|extra| extra == path) {
        return Ok(());
    }
    folders.extra_folders.retain(|extra| extra != path);
    account_folders::set_active(&mut settings, folders)?;
    save_settings(store, &settings)?;
    records::forget_inside(store, path)?;
    store.unlink_tracked_paths(path)
}

pub fn uses_shortcut(extra_paths: &[String], browse_path: &str) -> bool {
    extra_paths.iter().any(|path| is_inside(path, browse_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_folders_overlap() {
        assert!(overlaps(Path::new("/work/Notes"), Path::new("/work")));
        assert!(overlaps(Path::new("/work"), Path::new("/work/Notes")));
        assert!(!overlaps(Path::new("/work/Notes"), Path::new("/work/Notes 2")));
    }

    #[test]
    fn a_shortcut_is_in_use_when_a_folder_inside_it_is_synced() {
        let extras = vec!["shortcut:1a/Math".to_string()];
        assert!(uses_shortcut(&extras, "shortcut:1a"));
        assert!(!uses_shortcut(&extras, "shortcut:1"));
    }
}
