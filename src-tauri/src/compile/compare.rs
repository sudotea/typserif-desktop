use std::collections::HashMap;

use tauri::{AppHandle, State};

use crate::compile::compiler;
use crate::db::Store;
use crate::drive::workspace::target_compile_input;

#[tauri::command(async)]
pub fn render_target_pages(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    entrypoint: Option<String>,
    overrides: HashMap<String, String>,
    removed: Vec<String>,
) -> Result<Vec<String>, String> {
    let (entrypoint, mut files) = target_compile_input(&app, &store, &path, entrypoint, Some(overrides))?;
    for file in &removed {
        files.remove(file);
    }
    compiler::page_svgs(entrypoint, files)
        .map_err(|diagnostics| diagnostics.into_iter().map(|diagnostic| diagnostic.message).collect::<Vec<_>>().join("; "))
}
