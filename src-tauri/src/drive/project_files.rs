use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use tauri::AppHandle;
use typst::foundations::Bytes;

use super::file_listing::collect_files;
use super::workspace::{is_project_dir, project_file_path, workspace_path};
use crate::db::Store;

pub type ProjectFiles = HashMap<String, Bytes>;

pub fn read_file_cached(path: &Path) -> Option<Bytes> {
    type Cache = Mutex<HashMap<PathBuf, (SystemTime, u64, Bytes)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();

    let metadata = std::fs::metadata(path).ok()?;
    let modified = metadata.modified().ok()?;
    let size = metadata.len();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));

    if let Ok(map) = cache.lock() {
        if let Some((stamp, cached_size, bytes)) = map.get(path) {
            if *stamp == modified && *cached_size == size {
                return Some(bytes.clone());
            }
        }
    }

    let bytes = Bytes::new(std::fs::read(path).ok()?);
    if let Ok(mut map) = cache.lock() {
        map.insert(path.to_path_buf(), (modified, size, bytes.clone()));
    }
    Some(bytes)
}

pub struct Target {
    pub root: PathBuf,
    pub entrypoint: String,
    pub standalone: bool,
    pub cloud_document_id: Option<String>,
}

pub fn resolve_target(app: &AppHandle, store: &Store, path: &str) -> Result<Target, String> {
    let full = workspace_path(app, store, path)?;

    if full.is_dir() {
        let meta = store.meta(path)?;
        return Ok(Target {
            root: full,
            entrypoint: meta.entrypoint,
            standalone: false,
            cloud_document_id: None,
        });
    }

    if !full.is_file() {
        return Err(format!("'{}' does not exist", path));
    }

    let parent = full
        .parent()
        .ok_or("File has no parent folder")?
        .to_path_buf();
    let name = full
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or("File has no name")?;

    Ok(Target {
        root: parent,
        entrypoint: name,
        standalone: true,
        cloud_document_id: store.linked_document_id(path)?,
    })
}

pub fn read_target_files(
    app: &AppHandle,
    store: &Store,
    target: &Target,
) -> Result<ProjectFiles, String> {
    let mut map = read_target_sources(app, store, target)?;
    crate::drive::drawing_inputs::add_drawing_inputs(app, store, target, &mut map);
    Ok(map)
}

fn read_target_sources(
    app: &AppHandle,
    store: &Store,
    target: &Target,
) -> Result<ProjectFiles, String> {
    let mut map = crate::drive::assets::asset_files(app, store);
    if let Some(document_id) = &target.cloud_document_id {
        map.extend(crate::cloud::document_assets::saved_files(app, document_id));
    }

    if target.standalone {
        collect_loose_files(&target.root, "", &mut map)?;
    } else {
        map.extend(read_all_files(&target.root)?);
    }
    crate::drive::drawing_images::add_drawing_images(&mut map);
    Ok(map)
}

pub fn target_compile_input(
    app: &AppHandle,
    store: &Store,
    path: &str,
    entrypoint: Option<String>,
    overrides: Option<HashMap<String, String>>,
) -> Result<(String, ProjectFiles), String> {
    let target = resolve_target(app, store, path)?;
    let mut files = read_target_sources(app, store, &target)?;

    for (file, content) in overrides.unwrap_or_default() {
        files.insert(file, Bytes::from_string(content));
    }
    crate::drive::drawing_inputs::add_drawing_inputs(app, store, &target, &mut files);

    let entrypoint = match entrypoint {
        Some(file) if files.contains_key(&file) => file,
        _ => target.entrypoint,
    };

    Ok((entrypoint, files))
}

fn collect_loose_files(
    dir: &Path,
    prefix: &str,
    map: &mut ProjectFiles,
) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }

        let path = entry.path();
        let key = if prefix.is_empty() {
            name
        } else {
            format!("{}/{}", prefix, name)
        };

        if path.is_dir() {
            if is_project_dir(&path) {
                continue;
            }
            collect_loose_files(&path, &key, map)?;
        } else if let Some(bytes) = read_file_cached(&path) {
            map.insert(key, bytes);
        }
    }

    Ok(())
}

fn read_all_files(project_dir: &Path) -> Result<ProjectFiles, String> {
    let mut map = ProjectFiles::new();
    for relative in collect_files(project_dir)? {
        let full = project_file_path(project_dir, &relative)?;
        if let Some(bytes) = read_file_cached(&full) {
            map.insert(relative, bytes);
        }
    }
    Ok(map)
}
