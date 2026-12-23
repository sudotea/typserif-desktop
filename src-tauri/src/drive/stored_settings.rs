use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::accounts::saved::SavedAccount;
use crate::cloud::mirror::account_folders::SyncFolders;
use crate::db::Store;

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub workspace_root: String,
    pub server_url: String,
    #[serde(default)]
    pub device_token: Option<String>,
    #[serde(default)]
    pub account_email: Option<String>,
    #[serde(default)]
    pub account_username: Option<String>,
    #[serde(default)]
    pub autosave_seconds: u32,
    #[serde(default)]
    pub sync_seconds: u32,
    #[serde(default)]
    pub background_sync: bool,
    #[serde(default)]
    pub keep_in_tray: bool,
    #[serde(default)]
    pub minimize_on_close: bool,
    #[serde(default)]
    pub saved_accounts: Vec<SavedAccount>,
    #[serde(default)]
    pub mirror_folder: Option<String>,
    #[serde(default)]
    pub mirror_extra_folders: Vec<String>,
    #[serde(default)]
    pub sync_folders: BTreeMap<String, SyncFolders>,
    #[serde(default = "turned_on")]
    pub quick_capture: bool,
    #[serde(default = "turned_on")]
    pub check_for_updates: bool,
    #[serde(default)]
    pub restarted_by_update: bool,
}

fn turned_on() -> bool {
    true
}

impl Settings {
    pub fn fallback(app: &AppHandle) -> Self {
        let home = app
            .path()
            .home_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        Settings {
            workspace_root: home.join("typst").to_string_lossy().to_string(),
            server_url: "http://localhost:3000".to_string(),
            device_token: None,
            account_email: None,
            account_username: None,
            autosave_seconds: 5,
            sync_seconds: 0,
            background_sync: false,
            keep_in_tray: false,
            minimize_on_close: false,
            saved_accounts: Vec::new(),
            mirror_folder: None,
            mirror_extra_folders: Vec::new(),
            sync_folders: BTreeMap::new(),
            quick_capture: true,
            check_for_updates: true,
            restarted_by_update: false,
        }
    }

    pub fn for_page(mut self) -> Self {
        self.saved_accounts.clear();
        self
    }
}

pub fn load_settings(app: &AppHandle, store: &Store) -> Result<Settings, String> {
    match store.settings()? {
        Some(settings) => Ok(settings),
        None => {
            let settings = Settings::fallback(app);
            store.save_settings(&settings)?;
            Ok(settings)
        }
    }
}

pub fn save_settings(store: &Store, settings: &Settings) -> Result<(), String> {
    store.save_settings(settings)
}
