use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use tauri::{AppHandle, Manager, State};

use super::{credentials, library, sync};
use crate::compile::pandoc;
use crate::db::Store;
use crate::drive::workspace::{collect_files, project_file_path};
use crate::drive::zip_import::documents::convert_project;
use crate::drive::zip_import::{folder_entrypoint, project_name, unpack_project};
use crate::git::commands::{clean_name, import_repository};
use crate::git::link_request::LinkRequest;
use sync::{CloudFile, ProjectSummary, PushResult};

const STAGING_FOLDER: &str = "cloud-imports";
const TYPST_EXTENSION: &str = ".typ";
const MARKDOWN_EXTENSION: &str = ".md";
const MARKDOWN_TYPE: &str = "text/markdown";

static NEXT_STAGING_NUMBER: AtomicUsize = AtomicUsize::new(0);

struct StagingFolder {
    name: String,
    path: PathBuf,
}

impl StagingFolder {
    fn create(app: &AppHandle) -> Result<Self, String> {
        let number = NEXT_STAGING_NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = format!("{STAGING_FOLDER}/{}-{number}", std::process::id());
        let path = app.path().app_cache_dir().map_err(|error| error.to_string())?.join(&name);
        if path.exists() {
            std::fs::remove_dir_all(&path).map_err(|error| error.to_string())?;
        }
        std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(Self { name, path })
    }
}

impl Drop for StagingFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn upload_files(server_url: &str, token: &str, project_id: &str, directory: &Path) -> Result<(), String> {
    for path in collect_files(directory)? {
        let bytes = std::fs::read(project_file_path(directory, &path)?).map_err(|error| format!("{path}: {error}"))?;
        match sync::push_file(server_url, token, project_id, &path, &bytes, None)? {
            PushResult::Applied => {}
            PushResult::Conflict { .. } => return Err(format!("'{path}' could not be added to the project")),
        }
    }
    Ok(())
}

fn upload_project(app: &AppHandle, store: &Store, name: &str, folder_id: Option<&str>, entrypoint: &str, directory: &Path) -> Result<ProjectSummary, String> {
    let (server_url, token) = credentials(app, store)?;
    let project = sync::create_cloud_project(&server_url, &token, name, folder_id, Some(entrypoint))?;
    if let Err(error) = upload_files(&server_url, &token, &project.id, directory) {
        let _ = sync::delete_cloud_project(&server_url, &token, &project.id);
        return Err(error);
    }
    Ok(project)
}

#[tauri::command(async)]
pub fn cloud_import_zip(app: AppHandle, store: State<'_, Store>, source: String, folder_id: Option<String>) -> Result<ProjectSummary, String> {
    let staging = StagingFolder::create(&app)?;
    let source = Path::new(&source);
    let entrypoint = unpack_project(source, &staging.path)?;
    upload_project(&app, &store, &project_name(source), folder_id.as_deref(), &entrypoint, &staging.path)
}

#[tauri::command(async)]
pub fn cloud_import_document(
    app: AppHandle,
    store: State<'_, Store>,
    source: String,
    language: Option<String>,
    folder_id: Option<String>,
) -> Result<ProjectSummary, String> {
    let staging = StagingFolder::create(&app)?;
    let entrypoint = convert_project(&source, &staging.path, language.as_deref())?;
    upload_project(&app, &store, &project_name(Path::new(&source)), folder_id.as_deref(), &entrypoint, &staging.path)
}

#[tauri::command(async)]
pub fn cloud_convert_document(app: AppHandle, store: State<'_, Store>, source: String, folder_id: Option<String>) -> Result<(), String> {
    let staging = StagingFolder::create(&app)?;
    let file_name = pandoc::import(&source, &staging.path)?;
    let title = file_name.strip_suffix(TYPST_EXTENSION).unwrap_or(&file_name);
    let has_pictures = collect_files(&staging.path)?.len() > 1;
    if has_pictures {
        return upload_project(&app, &store, title, folder_id.as_deref(), &file_name, &staging.path).map(|_| ());
    }
    let (server_url, token) = credentials(&app, &store)?;
    let content = std::fs::read_to_string(staging.path.join(&file_name)).map_err(|error| error.to_string())?;
    sync::create_document(&server_url, &token, title, &content, folder_id.as_deref(), "typst").map(|_| ())
}

#[tauri::command(async)]
pub fn cloud_import_repository(
    app: AppHandle,
    store: State<'_, Store>,
    name: String,
    request: LinkRequest,
    folder_id: Option<String>,
) -> Result<ProjectSummary, String> {
    let name = clean_name(&name)?;
    let staging = StagingFolder::create(&app)?;
    import_repository(&app, &store, &staging.name, &staging.path, &request)?;
    store.forget_project(&staging.name)?;
    let entrypoint = folder_entrypoint(&staging.path)?.ok_or("The repository has no Typst or LaTeX files")?;
    upload_project(&app, &store, &name, folder_id.as_deref(), &entrypoint, &staging.path)
}

#[tauri::command(async)]
pub fn cloud_create_markdown(app: AppHandle, store: State<'_, Store>, name: String, folder_id: Option<String>) -> Result<CloudFile, String> {
    let title = name.trim().trim_end_matches(MARKDOWN_EXTENSION).to_string();
    if title.is_empty() {
        return Err("File name cannot be empty".to_string());
    }
    let (server_url, token) = credentials(&app, &store)?;
    let content = format!("# {title}\n\n");
    sync::upload_account_file(&server_url, &token, &format!("{title}{MARKDOWN_EXTENSION}"), MARKDOWN_TYPE, content.as_bytes(), folder_id.as_deref())
}

#[tauri::command(async)]
pub fn cloud_create_from_template(app: AppHandle, store: State<'_, Store>, request: Value) -> Result<Value, String> {
    library::request(&app, &store, "POST", "/from-template")?
        .send_json(request)
        .map_err(library::describe)?
        .into_json()
        .map_err(|_| library::SERVER_TOO_OLD.to_string())
}
