use std::path::Path;

use serde::Serialize;
use tauri::AppHandle;

use super::newest_change::newest_change;
use super::workspace::{is_document_file, is_project_dir, workspace_path};
use crate::db::Store;

#[derive(Serialize)]
pub struct BrowseEntry {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: u64,
    pub modified: Option<String>,
    pub cloud_project_id: Option<String>,
    pub last_synced_at: Option<String>,
    pub child_count: usize,
    pub cloud_linked: bool,
    pub sync_state: Option<String>,
    pub color: Option<String>,
}

fn modified_time(path: &Path) -> Option<chrono::DateTime<chrono::Utc>> {
    Some(std::fs::metadata(path).ok()?.modified().ok()?.into())
}

pub fn sync_state_of(path: &Path, synced_at: Option<&str>) -> Option<String> {
    sync_state_for(modified_time(path), synced_at)
}

pub fn project_sync_state(dir: &Path, synced_at: Option<&str>) -> Option<String> {
    sync_state_for(newest_change(dir), synced_at)
}

fn sync_state_for(
    changed: Option<chrono::DateTime<chrono::Utc>>,
    synced_at: Option<&str>,
) -> Option<String> {
    let synced = chrono::DateTime::parse_from_rfc3339(synced_at?)
        .ok()
        .map(|value| value.with_timezone(&chrono::Utc))?;

    match changed {
        Some(changed) if changed > synced => Some("pending".to_string()),
        _ => Some("synced".to_string()),
    }
}

fn modified_at(path: &Path) -> Option<String> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let datetime: chrono::DateTime<chrono::Utc> = modified.into();
    Some(datetime.to_rfc3339())
}

pub fn browse(app: &AppHandle, store: &Store, relative: &str) -> Result<Vec<BrowseEntry>, String> {
    let dir = workspace_path(app, store, relative)?;
    if !dir.is_dir() {
        return Err(format!("'{}' is not a folder", relative));
    }

    let prefix = if relative.is_empty() {
        String::new()
    } else {
        format!("{}/", relative.trim_end_matches('/'))
    };

    let mut entries = Vec::new();

    for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }

        let path = format!("{}{}", prefix, name);
        let full = entry.path();

        if full.is_dir() {
            let project = is_project_dir(&full) || store.has_project(&path)?;
            let meta = if project {
                Some(store.meta(&path)?)
            } else {
                None
            };
            let child_count = std::fs::read_dir(&full)
                .map(|children| {
                    children
                        .filter_map(|child| child.ok())
                        .filter(|child| {
                            !child.file_name().to_string_lossy().starts_with('.')
                        })
                        .count()
                })
                .unwrap_or(0);

            let cloud_project_id = meta.as_ref().and_then(|m| m.cloud_project_id.clone());
            let last_synced_at = meta.as_ref().and_then(|m| m.last_synced_at.clone());
            let sync_state = if cloud_project_id.is_some() {
                sync_state_for(newest_change(&full), last_synced_at.as_deref())
            } else {
                None
            };
            let color = if project { None } else { store.folder_color(&path)? };

            entries.push(BrowseEntry {
                name,
                path,
                kind: if project { "project" } else { "folder" }.to_string(),
                size: 0,
                modified: modified_at(&full),
                cloud_linked: cloud_project_id.is_some(),
                cloud_project_id,
                last_synced_at,
                sync_state,
                child_count,
                color,
            });
        } else {
            let kind = if is_document_file(&name) {
                "document"
            } else if crate::drive::drawings::is_drawing_file(&name) {
                "drawing"
            } else {
                "file"
            };
            let link = store.document_synced_at(&path)?;
            let sync_state = link
                .as_ref()
                .and_then(|synced_at| sync_state_for(modified_time(&full), synced_at.as_deref()));

            entries.push(BrowseEntry {
                name,
                path,
                kind: kind.to_string(),
                size: std::fs::metadata(&full).map(|m| m.len()).unwrap_or(0),
                modified: modified_at(&full),
                cloud_project_id: None,
                cloud_linked: link.is_some(),
                last_synced_at: link.flatten(),
                child_count: 0,
                sync_state,
                color: None,
            });
        }
    }

    entries.sort_by(|a, b| {
        let rank = |kind: &str| match kind {
            "project" => 0,
            "folder" => 1,
            "document" => 2,
            "drawing" => 3,
            _ => 4,
        };
        rank(&a.kind)
            .cmp(&rank(&b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(entries)
}
