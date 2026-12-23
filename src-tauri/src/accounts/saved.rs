use std::cell::RefCell;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::db::Store;
use crate::drive::workspace::{load_settings, save_settings, Settings};
use crate::cloud::linked_sync::background::BackgroundSync;
use crate::cloud::mirror::account_folders::split_shared_setting;
use crate::cloud::socket::WsState;
use crate::{packages::server as server_packages, accounts::spaces, cloud::requests, cloud::sync};

static ACTIVE_KEY: RwLock<Option<String>> = RwLock::new(None);

thread_local! {
    static KEY_OVERRIDE: RefCell<Option<String>> = const { RefCell::new(None) };
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedAccount {
    pub server_url: String,
    pub device_token: String,
    pub email: String,
    pub username: String,
    #[serde(default)]
    pub sync_seconds: Option<u32>,
    #[serde(default)]
    pub background_sync: Option<bool>,
}

#[derive(Serialize)]
pub struct AccountSummary {
    pub key: String,
    pub server_url: String,
    pub email: String,
    pub username: String,
    pub active: bool,
}

pub fn account_key(server_url: &str, email: &str) -> String {
    format!("{}#{}", server_url.trim_end_matches('/'), email.to_lowercase())
}

impl SavedAccount {
    pub fn key(&self) -> String {
        account_key(&self.server_url, &self.email)
    }
}

pub fn in_account<T>(account_key: &str, run: impl FnOnce() -> T) -> T {
    KEY_OVERRIDE.with(|key| *key.borrow_mut() = Some(account_key.to_string()));
    let result = run();
    KEY_OVERRIDE.with(|key| *key.borrow_mut() = None);
    result
}

pub fn key_of(settings: &Settings) -> Option<String> {
    active_from(settings).map(|account| account.key())
}

pub fn active_key() -> Option<String> {
    let chosen = KEY_OVERRIDE.with(|key| key.borrow().clone());
    if chosen.is_some() {
        return chosen;
    }
    ACTIVE_KEY.read().ok().and_then(|key| key.clone())
}

fn active_from(settings: &Settings) -> Option<SavedAccount> {
    Some(SavedAccount {
        server_url: settings.server_url.clone(),
        device_token: settings.device_token.clone()?,
        email: settings.account_email.clone()?,
        username: settings.account_username.clone().unwrap_or_default(),
        sync_seconds: Some(settings.sync_seconds),
        background_sync: Some(settings.background_sync),
    })
}

fn remember(settings: &mut Settings, account: SavedAccount) {
    let key = account.key();
    settings.saved_accounts.retain(|saved| saved.key() != key);
    settings.saved_accounts.push(account);
}

pub fn use_account(settings: &mut Settings, account: SavedAccount) {
    if let Some(current) = active_from(settings) {
        remember(settings, current);
    }
    let key = account.key();
    if let Some(known) = settings.saved_accounts.iter().find(|saved| saved.key() == key) {
        settings.sync_seconds = known.sync_seconds.unwrap_or(settings.sync_seconds);
        settings.background_sync = known.background_sync.unwrap_or(settings.background_sync);
    }
    settings.server_url = account.server_url;
    settings.device_token = Some(account.device_token);
    settings.account_email = Some(account.email);
    settings.account_username = Some(account.username);
}

pub fn activate(store: &Store, settings: &mut Settings) -> Result<(), String> {
    let active = active_from(settings);
    let key = active.as_ref().map(SavedAccount::key);
    if let Some(account) = active {
        remember(settings, account);
        split_shared_setting(settings);
        save_settings(store, settings)?;
    }
    if let Some(key) = &key {
        store.claim_unowned_links(key)?;
    }
    if let Ok(mut current) = ACTIVE_KEY.write() {
        *current = key;
    }
    Ok(())
}

pub fn forget_active(settings: &mut Settings) {
    if let Some(account) = active_from(settings) {
        let key = account.key();
        settings.saved_accounts.retain(|saved| saved.key() != key);
    }
    settings.device_token = None;
    settings.account_email = None;
    settings.account_username = None;
    if let Ok(mut current) = ACTIVE_KEY.write() {
        *current = None;
    }
}

#[tauri::command]
pub fn cloud_saved_accounts(app: AppHandle, store: State<'_, Store>) -> Result<Vec<AccountSummary>, String> {
    let settings = load_settings(&app, &store)?;
    let active = active_key();
    Ok(settings
        .saved_accounts
        .iter()
        .map(|saved| AccountSummary {
            key: saved.key(),
            server_url: saved.server_url.clone(),
            email: saved.email.clone(),
            username: saved.username.clone(),
            active: active.as_deref() == Some(saved.key().as_str()),
        })
        .collect())
}

#[tauri::command(async)]
pub fn cloud_saved_account_avatar(app: AppHandle, store: State<'_, Store>, key: String) -> Result<Option<String>, String> {
    let settings = load_settings(&app, &store)?;
    let account = settings.saved_accounts.iter().find(|saved| saved.key() == key).ok_or("That account is no longer saved")?;
    spaces::in_space(None, || {
        let profile = sync::me(&account.server_url, &account.device_token)?;
        requests::user_avatar(&account.server_url, &account.device_token, &profile.user_id)
    })
}

#[tauri::command(async)]
pub fn cloud_switch_account(app: AppHandle, store: State<'_, Store>, ws_state: State<'_, WsState>, key: String) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    let account = settings.saved_accounts.iter().find(|saved| saved.key() == key).cloned().ok_or("That account is no longer saved")?;
    use_account(&mut settings, account.clone());
    save_settings(&store, &settings)?;
    activate(&store, &mut settings)?;
    app.state::<BackgroundSync>().restart(&app, settings.background_sync);

    ws_state.stop(&app);
    spaces::set_active_space(None);
    server_packages::forget_downloads(&app);
    ws_state.start(app, account.server_url, account.device_token);
    Ok(())
}

#[tauri::command(async)]
pub fn cloud_forget_account(app: AppHandle, store: State<'_, Store>, key: String) -> Result<(), String> {
    if active_key().as_deref() == Some(key.as_str()) {
        return Err("Sign out of the account you are using from the account menu".to_string());
    }
    let mut settings = load_settings(&app, &store)?;
    if let Some(saved) = settings.saved_accounts.iter().find(|saved| saved.key() == key) {
        let _ = sync::logout(&saved.server_url, &saved.device_token);
    }
    settings.saved_accounts.retain(|saved| saved.key() != key);
    save_settings(&store, &settings)
}
