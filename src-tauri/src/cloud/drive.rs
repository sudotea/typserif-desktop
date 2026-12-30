use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::cloud::sync::ProjectSummary;
use crate::{drive::assets, cloud::credentials as cloud_credentials, cloud::sync};

#[tauri::command(async)]
pub fn cloud_list_projects(app: AppHandle, store: State<'_, Store>) -> Result<Vec<ProjectSummary>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::list_cloud_projects(&server_url, &token)
}

#[tauri::command(async)]
pub fn cloud_list_folders(
    app: AppHandle,
    store: State<'_, Store>,
) -> Result<Vec<sync::CloudFolder>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::list_folders(&server_url, &token)
}

#[tauri::command(async)]
pub fn cloud_create_folder(
    app: AppHandle,
    store: State<'_, Store>,
    name: String,
    parent_id: Option<String>,
) -> Result<sync::CloudFolder, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::create_folder(&server_url, &token, &name, parent_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_rename_folder(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: String,
    name: String,
) -> Result<sync::CloudFolder, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::rename_folder(&server_url, &token, &folder_id, &name)
}

#[tauri::command(async)]
pub fn cloud_move_folder(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: String,
    parent_id: Option<String>,
) -> Result<sync::CloudFolder, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::move_folder(&server_url, &token, &folder_id, parent_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_set_folder_color(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: String,
    color: Option<String>,
) -> Result<Option<String>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::set_folder_color(&server_url, &token, &folder_id, color.as_deref())
}

#[tauri::command(async)]
pub fn cloud_turn_folder_into_project(app: AppHandle, store: State<'_, Store>, folder_id: String) -> Result<sync::ConvertedFolder, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::turn_folder_into_project(&server_url, &token, &folder_id)
}

#[tauri::command(async)]
pub fn cloud_delete_folder(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: String,
) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::delete_folder(&server_url, &token, &folder_id)
}

#[tauri::command(async)]
pub fn cloud_move_project(
    app: AppHandle,
    store: State<'_, Store>,
    cloud_project_id: String,
    folder_id: Option<String>,
) -> Result<ProjectSummary, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::move_cloud_project(&server_url, &token, &cloud_project_id, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_move_document(
    app: AppHandle,
    store: State<'_, Store>,
    document_id: String,
    folder_id: Option<String>,
) -> Result<sync::CloudDocument, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::move_document(&server_url, &token, &document_id, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_list_documents(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: Option<String>,
) -> Result<Vec<sync::CloudDocument>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::list_documents(&server_url, &token, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_list_files(
    app: AppHandle,
    store: State<'_, Store>,
    folder_id: Option<String>,
) -> Result<Vec<sync::CloudFile>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::list_account_files(&server_url, &token, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_image_data(app: AppHandle, store: State<'_, Store>, file_id: String) -> Result<String, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let file = sync::pull_account_file(&server_url, &token, &file_id)?;
    if !file.mime_type.starts_with("image/") {
        return Err("The file is not an image".to_string());
    }
    Ok(format!("data:{};base64,{}", file.mime_type, file.content))
}

#[tauri::command(async)]
pub fn cloud_download_file(
    app: AppHandle,
    store: State<'_, Store>,
    file_id: String,
) -> Result<String, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;

    sync::report_progress(&app, "file", 0, 1, false);
    let file = sync::pull_account_file(&server_url, &token, &file_id)?;
    sync::report_progress(&app, &file.name, 1, 1, true);

    let bytes = BASE64
        .decode(file.content.as_bytes())
        .map_err(|e| format!("Invalid file data: {}", e))?;

    let destination = assets::assets_dir(&app, &store)?.join(&file.name);
    std::fs::write(&destination, bytes).map_err(|e| e.to_string())?;

    Ok(format!("{}/{}", assets::ASSETS_DIR, file.name))
}

#[derive(Serialize)]
pub struct CloudFileBytes {
    content: String,
    version: String,
}

#[tauri::command(async)]
pub fn cloud_read_file(app: AppHandle, store: State<'_, Store>, file_id: String) -> Result<CloudFileBytes, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let file = sync::pull_account_file(&server_url, &token, &file_id)?;
    Ok(CloudFileBytes { content: file.content, version: file.updated_at.unwrap_or_default() })
}

#[tauri::command(async)]
pub fn cloud_replace_file(app: AppHandle, store: State<'_, Store>, file_id: String, content: String, version: String) -> Result<Option<String>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::replace_account_file(&server_url, &token, &file_id, &content, &version)
}

#[tauri::command(async)]
pub fn cloud_delete_file(app: AppHandle, store: State<'_, Store>, file_id: String) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::delete_account_file(&server_url, &token, &file_id)
}

pub fn guess_mime_type(name: &str) -> &'static str {
    let extension = std::path::Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "ttc" | "otc" => "font/collection",
        "pdf" => "application/pdf",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "md" | "markdown" => "text/markdown",
        "txt" | "typ" | "tex" | "bib" | "csl" | "yml" | "yaml" | "toml" => "text/plain",
        "json" => "application/json",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

#[tauri::command(async)]
pub fn cloud_upload_file(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    folder_id: Option<String>,
) -> Result<sync::CloudFile, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .ok_or_else(|| format!("'{}' has no file name", path))?;
    let data = std::fs::read(&path).map_err(|e| e.to_string())?;
    let mime_type = guess_mime_type(&name);
    sync::upload_account_file(
        &server_url,
        &token,
        &name,
        mime_type,
        &data,
        folder_id.as_deref(),
    )
}

#[tauri::command(async)]
pub fn cloud_upload_source(app: AppHandle, store: State<'_, Store>, path: String, folder_id: Option<String>) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let title = std::path::Path::new(&path)
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .ok_or_else(|| format!("'{}' has no file name", path))?;
    let content = std::fs::read_to_string(&path).map_err(|error| format!("'{title}' could not be read: {error}"))?;
    let language = if path.to_lowercase().ends_with(".tex") { "latex" } else { "typst" };
    sync::create_document(&server_url, &token, &title, &content, folder_id.as_deref(), language).map(|_| ())
}

#[tauri::command(async)]
pub fn cloud_rename_file(
    app: AppHandle,
    store: State<'_, Store>,
    file_id: String,
    name: String,
) -> Result<sync::CloudFile, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::rename_account_file(&server_url, &token, &file_id, name.trim())
}

#[tauri::command(async)]
pub fn cloud_move_file(
    app: AppHandle,
    store: State<'_, Store>,
    file_id: String,
    folder_id: Option<String>,
) -> Result<sync::CloudFile, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::move_account_file(&server_url, &token, &file_id, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_delete_document(
    app: AppHandle,
    store: State<'_, Store>,
    document_id: String,
) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::delete_document(&server_url, &token, &document_id)?;
    crate::cloud::document_assets::forget(&app, &document_id);

    if let Ok(links) = store.all_document_links() {
        if let Some((path, _, _)) = links.into_iter().find(|(_, id, _)| id == &document_id) {
            let _ = store.forget_document_link(&path);
        }
    }

    Ok(())
}

#[tauri::command(async)]
pub fn cloud_list_shared(
    app: AppHandle,
    store: State<'_, Store>,
) -> Result<sync::SharedItems, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::list_shared(&server_url, &token)
}
