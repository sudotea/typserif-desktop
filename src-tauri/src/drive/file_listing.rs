use std::path::Path;

use serde::Serialize;
use walkdir::{DirEntry, WalkDir};

use super::workspace::{is_text_file, relative_path, PROJECT_META_FILE};

pub fn is_hidden(entry: &DirEntry) -> bool {
    entry.depth() > 0 && entry.file_name().to_string_lossy().starts_with('.')
}

pub fn collect_files(project_dir: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();

    let walker = WalkDir::new(project_dir).into_iter().filter_entry(|entry| entry.depth() != 1 || !is_hidden(entry));
    for entry in walker.filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let Some(relative) = relative_path(project_dir, entry.path()) else {
            continue;
        };
        if relative == PROJECT_META_FILE {
            continue;
        }
        files.push(relative);
    }

    files.sort();
    Ok(files)
}

#[derive(Serialize)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub is_text: bool,
    pub size: u64,
}

pub fn list_files(project_dir: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries = Vec::new();

    for entry in WalkDir::new(project_dir).into_iter().filter_entry(|entry| !is_hidden(entry)).filter_map(|e| e.ok()) {
        let Some(relative) = relative_path(project_dir, entry.path()) else {
            continue;
        };
        if relative.is_empty() || relative == PROJECT_META_FILE {
            continue;
        }

        let is_dir = entry.file_type().is_dir();
        let name = relative
            .rsplit('/')
            .next()
            .unwrap_or(&relative)
            .to_string();

        entries.push(FileEntry {
            is_dir,
            is_text: !is_dir && is_text_file(&relative),
            size: if is_dir {
                0
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            },
            path: relative,
            name,
        });
    }

    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}
