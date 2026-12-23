use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use tauri::ipc::Response;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace::workspace_path;

const MAX_PDF_BYTES: u64 = 256 * 1024 * 1024;

const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

const SHARE_FILE_SIGNATURE: &[u8] = b"TYPSERIF-PDF\n";

pub fn is_share_file(name: &str) -> bool {
    name.to_lowercase().ends_with(".tys")
}

fn is_pdf(name: &str) -> bool {
    name.to_lowercase().ends_with(".pdf") || is_share_file(name)
}

pub fn holds_pdf(name: &str, bytes: &[u8]) -> bool {
    let signature: &[u8] = if is_share_file(name) { SHARE_FILE_SIGNATURE } else { b"%PDF-" };
    is_pdf(name) && bytes.starts_with(signature)
}

fn pdf_path(app: &AppHandle, store: &Store, path: &str) -> Result<PathBuf, String> {
    if !is_pdf(path) {
        return Err("Not a PDF file".to_string());
    }
    workspace_path(app, store, path)
}

fn version_of(full: &Path) -> Result<String, String> {
    let details = std::fs::metadata(full).map_err(|error| error.to_string())?;
    let modified = details.modified().map_err(|error| error.to_string())?;
    let since_epoch = modified.duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    Ok(format!("{since_epoch}:{}", details.len()))
}

fn replace_file(full: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let name = full.file_name().unwrap_or_default().to_string_lossy();
    let unfinished = full.with_file_name(format!(".{name}.saving"));
    let permissions = std::fs::metadata(full)?.permissions();
    if permissions.readonly() {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "This PDF is read-only"));
    }
    let replaced = std::fs::write(&unfinished, bytes)
        .and_then(|()| std::fs::set_permissions(&unfinished, permissions))
        .and_then(|()| std::fs::rename(&unfinished, full));
    if replaced.is_err() {
        let _ = std::fs::remove_file(&unfinished);
    }
    replaced
}

#[tauri::command(async)]
pub fn read_pdf(app: AppHandle, store: State<'_, Store>, path: String) -> Result<Response, String> {
    let full = pdf_path(&app, &store, &path)?;
    let size = std::fs::metadata(&full).map_err(|e| e.to_string())?.len();
    if size > MAX_PDF_BYTES {
        return Err("PDF is too large to open".to_string());
    }

    let bytes = std::fs::read(&full).map_err(|e| e.to_string())?;
    Ok(Response::new(bytes))
}

#[tauri::command(async)]
pub fn read_file_bytes(app: AppHandle, store: State<'_, Store>, path: String) -> Result<Response, String> {
    let full = workspace_path(&app, &store, &path)?;
    if std::fs::metadata(&full).map_err(|error| error.to_string())?.len() > MAX_FILE_BYTES {
        return Err("This file is too large to open".to_string());
    }
    Ok(Response::new(std::fs::read(&full).map_err(|error| error.to_string())?))
}

#[tauri::command(async)]
pub fn pdf_version(app: AppHandle, store: State<'_, Store>, path: String) -> Result<String, String> {
    version_of(&pdf_path(&app, &store, &path)?)
}

#[tauri::command(async)]
pub fn replace_pdf(app: AppHandle, store: State<'_, Store>, path: String, data: String, version: String) -> Result<Option<String>, String> {
    let bytes = BASE64.decode(data.as_bytes()).map_err(|error| error.to_string())?;
    if bytes.is_empty() {
        return Err("The PDF is empty".to_string());
    }
    let full = pdf_path(&app, &store, &path)?.canonicalize().map_err(|error| error.to_string())?;
    if version_of(&full)? != version {
        return Ok(None);
    }
    replace_file(&full, &bytes).map_err(|error| error.to_string())?;
    version_of(&full).map(Some)
}
