use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD as FILE_NAME_ENCODING, Engine as _};
use tauri::{AppHandle, Emitter, Manager};

use crate::cloud::sync::{pull_document_file, DocumentFile};
use crate::db::Store;
use crate::drive::project_files::{read_file_cached, ProjectFiles};
use crate::drive::workspace::content_hash;

const FOLDER: &str = "document-assets";
const UPDATED_EVENT: &str = "cloud://document-assets-updated";
const RETRY_DELAY: Duration = Duration::from_secs(60);

fn document_folder(app: &AppHandle, document_id: &str) -> Option<PathBuf> {
    let is_safe = !document_id.is_empty() && document_id.chars().all(|character| character.is_ascii_alphanumeric() || character == '-');
    if !is_safe {
        return None;
    }
    Some(app.path().app_data_dir().ok()?.join(FOLDER).join(document_id))
}

fn asset_name(file_name: &str) -> Option<String> {
    String::from_utf8(FILE_NAME_ENCODING.decode(file_name).ok()?).ok()
}

fn save(app: &AppHandle, document_id: &str, name: &str, data: &[u8]) -> Result<(), String> {
    let folder = document_folder(app, document_id).ok_or("Invalid document id")?;
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let file_name = FILE_NAME_ENCODING.encode(name);
    let unfinished = folder.join(format!(".{}", content_hash(name.as_bytes())));
    std::fs::write(&unfinished, data).map_err(|error| error.to_string())?;
    std::fs::rename(&unfinished, folder.join(file_name)).map_err(|error| error.to_string())
}

pub fn saved_files(app: &AppHandle, document_id: &str) -> ProjectFiles {
    let Some(entries) = document_folder(app, document_id).and_then(|folder| std::fs::read_dir(folder).ok()) else {
        return ProjectFiles::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = asset_name(entry.file_name().to_str()?)?;
            Some((name, read_file_cached(&entry.path())?))
        })
        .collect()
}

pub fn forget(app: &AppHandle, document_id: &str) {
    if let Some(folder) = document_folder(app, document_id) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

fn update_saved_files(app: &AppHandle, document_id: &str) -> Result<bool, String> {
    let (server_url, token) = crate::cloud::credentials(app, &app.state::<Store>())?;
    let mut updated = false;
    for (name, data) in saved_files(app, document_id) {
        let known_hash = content_hash(&data);
        if let Ok(DocumentFile::Found(newer)) = pull_document_file(&server_url, &token, document_id, &name, Some(&known_hash)) {
            save(app, document_id, &name, &newer)?;
            updated = true;
        }
    }
    Ok(updated)
}

pub fn refresh_in_background(app: &AppHandle, document_id: String) {
    let app = app.clone();
    std::thread::spawn(move || {
        if update_saved_files(&app, &document_id).unwrap_or(false) {
            let _ = app.emit(UPDATED_EVENT, ());
        }
    });
}

fn can_be_asset(name: &str) -> bool {
    let has_extension = name.rsplit_once('.').is_some_and(|(stem, extension)| !stem.is_empty() && !extension.is_empty());
    has_extension && !name.contains(['/', '\\'])
}

#[derive(Default)]
pub struct AssetDownloads {
    requested: HashMap<String, Instant>,
    offline_since: Option<Instant>,
    server_is_outdated: bool,
}

impl AssetDownloads {
    pub fn server_is_outdated(&self) -> bool {
        self.server_is_outdated
    }

    pub fn download(&mut self, app: &AppHandle, document_id: &str, names: &[String]) -> bool {
        let Ok((server_url, token)) = crate::cloud::credentials(app, &app.state::<Store>()) else {
            return false;
        };
        let mut downloaded = false;
        for name in names {
            if !can_be_asset(name) || self.is_waiting(name) {
                continue;
            }
            let result = pull_document_file(&server_url, &token, document_id, name, None);
            self.server_is_outdated = matches!(result, Ok(DocumentFile::Unsupported));
            let saved = match result {
                Ok(DocumentFile::Found(data)) => save(app, document_id, name, &data).is_ok(),
                Ok(DocumentFile::Unchanged | DocumentFile::Missing | DocumentFile::Unsupported) => false,
                Err(_) => {
                    self.offline_since = Some(Instant::now());
                    false
                }
            };
            self.requested.insert(name.clone(), Instant::now());
            downloaded |= saved;
        }
        downloaded
    }

    fn is_waiting(&self, name: &str) -> bool {
        let is_recent = |time: &Instant| time.elapsed() < RETRY_DELAY;
        self.offline_since.as_ref().is_some_and(is_recent) || self.requested.get(name).is_some_and(is_recent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_names_can_be_read_back() {
        let name = "01e7e32b - Otis P.jpg";
        assert_eq!(asset_name(&FILE_NAME_ENCODING.encode(name)).as_deref(), Some(name));
        assert_eq!(asset_name(".unfinished"), None);
    }

    #[test]
    fn only_plain_file_names_are_requested() {
        assert!(can_be_asset("Otis P.jpg"));
        for name in ["photo", ".jpg", "photo.", "images/photo.jpg", "images\\photo.jpg"] {
            assert!(!can_be_asset(name), "{name}");
        }
    }

    #[test]
    fn requested_names_wait_before_the_next_request() {
        let mut downloads = AssetDownloads::default();
        downloads.requested.insert("a.png".to_string(), Instant::now());
        assert!(downloads.is_waiting("a.png"));
        assert!(!downloads.is_waiting("b.png"));
        downloads.offline_since = Some(Instant::now());
        assert!(downloads.is_waiting("b.png"));
    }
}
