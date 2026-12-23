pub mod account_folders;
pub mod cloud;
mod discover;
mod disk_moves;
pub mod extra_folders;
mod extra_space;
mod folder_change;
pub mod layout;
mod local_memory;
mod local_tree;
pub mod missing;
mod pass;
mod reconcile;
pub mod records;
mod renames;
mod separate;
mod space;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::accounts::saved::{in_account, key_of};
use crate::db::Store;
use crate::cloud::linked_sync::background::BackgroundSync;
use crate::drive::workspace::{load_settings, save_settings, workspace_root, Settings};
use extra_folders::ExtraFolder;
use missing::MissingAnswer;
use space::MirrorReport;

const INTERVAL: Duration = Duration::from_secs(300);
const FIRST_RUN_DELAY: Duration = Duration::from_secs(15);
const FINISHED_EVENT: &str = "mirror://finished";

#[derive(Default)]
pub struct MirrorState {
    running: AtomicBool,
    last: Mutex<HashMap<String, (String, MirrorReport)>>,
}

impl MirrorState {
    fn last_for(&self, settings: &Settings) -> Option<(String, MirrorReport)> {
        let account_key = key_of(settings)?;
        self.last.lock().ok()?.get(&account_key).cloned()
    }
}

#[derive(Serialize)]
pub struct MirrorStatus {
    folder: Option<String>,
    extra_folders: Vec<ExtraFolder>,
    running: bool,
    last_run_at: Option<String>,
    last_report: Option<MirrorReport>,
}

fn checked_folder(folder: &str) -> Result<String, String> {
    let folder = folder.trim().trim_matches('/').to_string();
    if folder.is_empty() {
        return Err("Choose a folder inside the workspace".to_string());
    }
    if folder.split('/').any(|part| part == ".." || part == "." || part.is_empty()) {
        return Err("The folder must be a path inside the workspace, such as Typserif".to_string());
    }
    Ok(folder)
}

fn run_once(app: &AppHandle) -> Result<Option<MirrorReport>, String> {
    let store = app.state::<Store>();
    let settings = load_settings(app, &store)?;
    let folders = account_folders::active(&settings);
    let (Some(account_key), Some(folder), Some(token)) = (key_of(&settings), folders.folder, settings.device_token.clone()) else {
        return Ok(None);
    };
    let state = app.state::<MirrorState>();
    if state.running.swap(true, Ordering::SeqCst) {
        return Ok(None);
    }
    let extras = extra_folders::load(app, &store, &folders.extra_folders);
    let others = account_folders::of_other_accounts(app, &store, &settings, &account_key);
    let report = in_account(&account_key, || pass::run(app, &store, &settings.server_url, &token, &folder, &extras, &others));
    if let Ok(mut last) = state.last.lock() {
        last.insert(account_key, (chrono::Utc::now().to_rfc3339(), report.clone()));
    }
    state.running.store(false, Ordering::SeqCst);
    let _ = app.emit(FINISHED_EVENT, &report);
    Ok(Some(report))
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_RUN_DELAY);
        loop {
            let _ = run_once(&app);
            std::thread::sleep(INTERVAL);
        }
    });
}

#[tauri::command]
pub fn mirror_status(app: AppHandle, store: State<'_, Store>, state: State<'_, MirrorState>) -> Result<MirrorStatus, String> {
    let settings = load_settings(&app, &store)?;
    let last = state.last_for(&settings);
    let folders = account_folders::active(&settings);
    Ok(MirrorStatus {
        extra_folders: extra_folders::load(&app, &store, &folders.extra_folders),
        folder: folders.folder,
        running: state.running.load(Ordering::SeqCst),
        last_run_at: last.as_ref().map(|(at, _)| at.clone()),
        last_report: last.map(|(_, report)| report),
    })
}

fn while_paused<T>(app: &AppHandle, change: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let state = app.state::<MirrorState>();
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A sync is running. Try again when it finishes".to_string());
    }
    let changed = change();
    state.running.store(false, Ordering::SeqCst);
    changed
}

#[tauri::command]
pub fn set_mirror_folder(app: AppHandle, store: State<'_, Store>, folder: Option<String>) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    let folder = match folder {
        Some(folder) => Some(checked_folder(&folder)?),
        None => None,
    };
    let mut folders = account_folders::active(&settings);
    if let Some(folder) = folder.as_deref() {
        extra_folders::check_main_folder(&app, &store, folder, &folders.extra_folders)?;
        let main = extra_folders::real_path(&extra_folders::real_path(&workspace_root(&app, &store)?).join(folder));
        account_folders::claim(&app, &store, &mut settings, &main)?;
        for extra in extra_folders::load(&app, &store, &folders.extra_folders) {
            account_folders::claim(&app, &store, &mut settings, &extra_folders::real_path(Path::new(&extra.location)))?;
        }
    }
    if let (Some(from), Some(to)) = (folders.folder.as_deref(), folder.as_deref()) {
        if from != to {
            while_paused(&app, || folder_change::move_sync_folder(&app, &store, from, to))?;
        }
    }
    let is_on = folder.is_some();
    folders.folder = folder;
    account_folders::set_active(&mut settings, folders)?;
    if is_on && !settings.background_sync {
        settings.background_sync = true;
        app.state::<BackgroundSync>().set_enabled(&app, true);
    }
    save_settings(&store, &settings)
}

#[tauri::command(async)]
pub fn add_extra_sync_folders(app: AppHandle, store: State<'_, Store>, folders: Vec<String>) -> Result<(), String> {
    while_paused(&app, || folders.iter().try_for_each(|folder| extra_folders::add(&app, &store, folder)))
}

#[tauri::command(async)]
pub fn remove_extra_sync_folder(app: AppHandle, store: State<'_, Store>, path: String) -> Result<(), String> {
    while_paused(&app, || extra_folders::remove(&app, &store, &path))
}

#[tauri::command(async)]
pub fn answer_missing_items(app: AppHandle, store: State<'_, Store>, state: State<'_, MirrorState>, answers: Vec<MissingAnswer>) -> Result<(), String> {
    let asked = state.last_for(&load_settings(&app, &store)?).map(|(_, report)| report.missing).unwrap_or_default();
    while_paused(&app, || missing::apply_answers(&app, &store, &asked, &answers))
}

#[tauri::command(async)]
pub fn run_mirror_now(app: AppHandle) -> Result<Option<MirrorReport>, String> {
    run_once(&app)
}
