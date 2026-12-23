use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub use super::browse::{browse, project_sync_state, sync_state_of, BrowseEntry};
pub use super::file_listing::{collect_files, list_files, FileEntry};
pub use super::project_files::{read_target_files, resolve_target, target_compile_input, Target};
pub use super::stored_settings::{load_settings, save_settings, Settings};
use crate::db::Store;

pub const PROJECT_META_FILE: &str = ".typst-desktop.json";

const TEXT_EXTENSIONS: [&str; 12] = [
    "typ", "tex", "toml", "bib", "csl", "yml", "yaml", "json", "md", "markdown", "txt", "csv",
];

pub fn is_text_file(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| TEXT_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn content_hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn workspace_root(app: &AppHandle, store: &Store) -> Result<PathBuf, String> {
    let settings = load_settings(app, store)?;
    let root = PathBuf::from(&settings.workspace_root);
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("Cannot create workspace directory: {}", e))?;
    Ok(root)
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectMeta {
    pub entrypoint: String,
    pub cloud_project_id: Option<String>,
    pub last_synced_at: Option<String>,
    pub base_hashes: HashMap<String, String>,
}

impl Default for ProjectMeta {
    fn default() -> Self {
        ProjectMeta {
            entrypoint: "main.typ".to_string(),
            cloud_project_id: None,
            last_synced_at: None,
            base_hashes: HashMap::new(),
        }
    }
}

pub fn workspace_path(app: &AppHandle, store: &Store, relative: &str) -> Result<PathBuf, String> {
    if let Some(resolved) = crate::drive::shortcuts::resolve(store, relative) {
        return resolved;
    }
    let root = workspace_root(app, store)?;
    if relative.is_empty() {
        return Ok(root);
    }
    project_file_path(&root, relative)
}

pub fn is_project_dir(path: &Path) -> bool {
    path.join(PROJECT_META_FILE).exists() || path.join("typst.toml").exists()
}

pub fn ensure_project_marker(dir: &Path) -> Result<(), String> {
    if is_project_dir(dir) {
        return Ok(());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(PROJECT_META_FILE), "{}\n").map_err(|e| e.to_string())
}

pub fn is_document_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".typ") || lower.ends_with(".tex")
}

pub fn is_markdown_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

pub fn project_file_path(project_dir: &Path, relative: &str) -> Result<PathBuf, String> {
    if relative.is_empty() {
        return Err("Path cannot be empty".to_string());
    }

    let mut resolved = project_dir.to_path_buf();
    for component in relative.replace('\\', "/").split('/') {
        if component.is_empty() || component == "." {
            continue;
        }
        if component == ".." {
            return Err("Path cannot escape the project".to_string());
        }
        resolved.push(component);
    }

    if !resolved.starts_with(project_dir) {
        return Err("Path cannot escape the project".to_string());
    }

    Ok(resolved)
}

pub fn relative_path(project_dir: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(project_dir)
        .ok()
        .map(|rest| rest.to_string_lossy().replace('\\', "/"))
}

pub const NEW_PROJECT_MAIN: &str = "= New Project\n\nStart writing here.\n";

pub fn manifest_for(name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    let slug = if slug.is_empty() {
        "my-project".to_string()
    } else {
        slug
    };

    format!(
        "[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nentrypoint = \"main.typ\"\nauthors = [\"Anonymous\"]\nlicense = \"MIT\"\ndescription = \"\"\n"
    )
}

pub fn load_project(app: &AppHandle, store: &Store, project: &str) -> Result<(PathBuf, ProjectMeta), String> {
    let dir = workspace_path(app, store, project)?;
    if !dir.is_dir() {
        return Err(format!("Project '{}' not found", project));
    }
    Ok((dir, store.meta(project)?))
}
