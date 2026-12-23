use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::file_history::{self, KIND_MANUAL, KIND_RESTORE};
use crate::drive::workspace::{collect_files, is_text_file, project_file_path, resolve_target, Target};
use crate::join_path;

const MAX_LABEL_CHARACTERS: usize = 120;

#[derive(Serialize)]
pub struct FileVersion {
    id: i64,
    kind: String,
    label: Option<String>,
    created_at: String,
    updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct FileWithHistory {
    path: String,
    exists: bool,
}

fn history_path(path: &str, target: &Target, file: &str) -> String {
    if !target.standalone {
        return join_path(path, file);
    }
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    join_path(folder, file)
}

pub fn record_write(store: &Store, path: &str, target: &Target, file: &str, before: Option<Vec<u8>>, content: &str) {
    if !is_text_file(file) {
        return;
    }
    let before = before.and_then(|bytes| String::from_utf8(bytes).ok());
    let saved = store.in_transaction(|connection| {
        file_history::record_save(connection, &history_path(path, target, file), before.as_deref(), content, Utc::now())
    });
    if let Err(error) = saved {
        eprintln!("Could not save a version of {file}: {error}");
    }
}

pub fn record_before_delete(store: &Store, path: &str, target: &Target, file: &str) {
    let Ok(full) = project_file_path(&target.root, file) else { return };
    let files = if full.is_dir() {
        collect_files(&full).unwrap_or_default().into_iter().map(|inner| join_path(file, &inner)).collect()
    } else {
        vec![file.to_string()]
    };
    for file in files.iter().filter(|file| is_text_file(file)) {
        let content = project_file_path(&target.root, file).ok().and_then(|full| std::fs::read_to_string(full).ok());
        if let Some(content) = content {
            record_write(store, path, target, file, None, &content);
        }
    }
}

#[tauri::command(async)]
pub fn file_versions(app: AppHandle, store: State<'_, Store>, path: String, file: String) -> Result<Vec<FileVersion>, String> {
    let target = resolve_target(&app, &store, &path)?;
    store.with(|connection| {
        let mut statement =
            connection.prepare("SELECT id, kind, label, created_at, updated_at FROM file_versions WHERE path = ?1 ORDER BY id DESC")?;
        let rows = statement.query_map(params![history_path(&path, &target, &file)], |row| {
            Ok(FileVersion { id: row.get(0)?, kind: row.get(1)?, label: row.get(2)?, created_at: row.get(3)?, updated_at: row.get(4)? })
        })?;
        rows.collect()
    })
}

#[tauri::command(async)]
pub fn files_with_history(app: AppHandle, store: State<'_, Store>, path: String) -> Result<Vec<FileWithHistory>, String> {
    let target = resolve_target(&app, &store, &path)?;
    if target.standalone {
        return Ok(vec![FileWithHistory { path: target.entrypoint, exists: true }]);
    }
    let folder = format!("{path}/");
    let paths: Vec<String> = store.with(|connection| {
        let mut statement =
            connection.prepare("SELECT DISTINCT path FROM file_versions WHERE substr(path, 1, length(?1)) = ?1 ORDER BY path")?;
        let rows = statement.query_map(params![folder], |row| row.get(0))?;
        rows.collect()
    })?;
    Ok(paths
        .iter()
        .filter_map(|full| full.strip_prefix(&folder))
        .map(|file| FileWithHistory { path: file.to_string(), exists: target.root.join(file).is_file() })
        .collect())
}

#[tauri::command(async)]
pub fn file_version_text(store: State<'_, Store>, id: i64) -> Result<String, String> {
    let content: Option<Vec<u8>> = store.with(|connection| {
        connection.query_row("SELECT content FROM file_versions WHERE id = ?1", params![id], |row| row.get(0)).optional()
    })?;
    file_history::decompress(&content.ok_or("This version no longer exists")?)
}

#[tauri::command(async)]
pub fn save_file_version(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    file: String,
    content: String,
    restored: bool,
) -> Result<(), String> {
    if content.len() > file_history::MAX_CONTENT_BYTES {
        return Err("This file is too large for version history".to_string());
    }
    let target = resolve_target(&app, &store, &path)?;
    let kind = if restored { KIND_RESTORE } else { KIND_MANUAL };
    store.in_transaction(|connection| {
        file_history::record_checkpoint(connection, &history_path(&path, &target, &file), kind, &content, Utc::now())
    })
}

#[tauri::command(async)]
pub fn name_file_version(store: State<'_, Store>, id: i64, label: String) -> Result<(), String> {
    let label: String = label.trim().chars().take(MAX_LABEL_CHARACTERS).collect();
    let label = (!label.is_empty()).then_some(label);
    store.with(|connection| connection.execute("UPDATE file_versions SET label = ?2 WHERE id = ?1", params![id, label]))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_beside_a_standalone_document_have_their_own_history() {
        let mut target = Target { root: "/work/notes".into(), entrypoint: "essay.typ".to_string(), standalone: true, cloud_document_id: None };
        assert_eq!(history_path("notes/essay.typ", &target, "essay.typ"), "notes/essay.typ");
        assert_eq!(history_path("notes/essay.typ", &target, "refs.bib"), "notes/refs.bib");
        target.standalone = false;
        assert_eq!(history_path("notes", &target, "refs.bib"), "notes/refs.bib");
    }
}
