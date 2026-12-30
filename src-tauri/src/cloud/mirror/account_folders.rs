use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use super::extra_folders::{self, overlaps, real_path};
use super::layout::safe_name;
use crate::accounts::saved::{key_of, SavedAccount};
use crate::db::Store;
use crate::drive::workspace::{workspace_root, Settings};

const SIGN_IN_FIRST: &str = "Sign in to choose a sync folder";

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SyncFolders {
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub extra_folders: Vec<String>,
}

pub struct OtherFolder {
    pub path: String,
    pub drive_folder: String,
}

pub fn active(settings: &Settings) -> SyncFolders {
    key_of(settings).and_then(|key| settings.sync_folders.get(&key).cloned()).unwrap_or_default()
}

pub fn set_active(settings: &mut Settings, folders: SyncFolders) -> Result<(), String> {
    let key = key_of(settings).ok_or(SIGN_IN_FIRST)?;
    settings.sync_folders.insert(key, folders);
    Ok(())
}

pub fn of_other_accounts(app: &AppHandle, store: &Store, settings: &Settings, account_key: &str) -> Vec<OtherFolder> {
    let mut others = Vec::new();
    for (_, folders) in settings.sync_folders.iter().filter(|(key, _)| key.as_str() != account_key) {
        let Some(folder) = &folders.folder else { continue };
        others.push(OtherFolder { path: folder.clone(), drive_folder: String::new() });
        for extra in extra_folders::load(app, store, &folders.extra_folders) {
            others.push(OtherFolder { path: extra.path, drive_folder: extra.name });
        }
    }
    others
}

pub fn of_every_account(app: &AppHandle, store: &Store, settings: &Settings) -> Vec<OtherFolder> {
    of_other_accounts(app, store, settings, "")
}

fn locations(app: &AppHandle, store: &Store, folders: &SyncFolders) -> Result<Vec<PathBuf>, String> {
    let Some(folder) = &folders.folder else { return Ok(Vec::new()) };
    let main = real_path(&real_path(&workspace_root(app, store)?).join(folder));
    let extras = extra_folders::load(app, store, &folders.extra_folders);
    Ok(std::iter::once(main).chain(extras.iter().map(|extra| real_path(Path::new(&extra.location)))).collect())
}

pub fn claim(app: &AppHandle, store: &Store, settings: &mut Settings, wanted: &Path) -> Result<(), String> {
    let account_key = key_of(settings).ok_or(SIGN_IN_FIRST)?;
    let mut abandoned = Vec::new();
    for (key, folders) in settings.sync_folders.iter().filter(|(key, _)| **key != account_key) {
        if !locations(app, store, folders)?.iter().any(|location| overlaps(wanted, location)) {
            continue;
        }
        match settings.saved_accounts.iter().find(|saved| saved.key() == *key) {
            Some(owner) => return Err(format!("'{}' is already in the sync folders of {}. Choose another folder", wanted.display(), owner.email)),
            None => abandoned.push(key.clone()),
        }
    }
    settings.sync_folders.retain(|key, _| !abandoned.contains(key));
    Ok(())
}

fn account_label(account: &SavedAccount) -> &str {
    if account.username.is_empty() { &account.email } else { &account.username }
}

fn separate_folder(folder: &str, label: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let base = format!("{folder} - {}", safe_name(label));
    if !is_taken(&base) {
        return base;
    }
    (2..).map(|number| format!("{base} {number}")).find(|name| !is_taken(name)).unwrap_or(base)
}

pub fn split_shared_setting(settings: &mut Settings) {
    let Some(active_key) = key_of(settings) else { return };
    let folder = settings.mirror_folder.take();
    let extra_folders = std::mem::take(&mut settings.mirror_extra_folders);
    if folder.is_none() && extra_folders.is_empty() {
        return;
    }
    if let Some(shared) = &folder {
        let workspace = PathBuf::from(&settings.workspace_root);
        for account in settings.saved_accounts.iter().filter(|account| account.key() != active_key) {
            let used: Vec<String> = settings.sync_folders.values().filter_map(|folders| folders.folder.clone()).collect();
            let own = separate_folder(shared, account_label(account), |name| used.iter().any(|path| path == name) || workspace.join(name).exists());
            settings.sync_folders.entry(account.key()).or_insert(SyncFolders { folder: Some(own), extra_folders: Vec::new() });
        }
    }
    settings.sync_folders.entry(active_key).or_insert(SyncFolders { folder, extra_folders });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_account_gets_its_own_folder() {
        assert_eq!(separate_folder("Typserif", "sam", |_| false), "Typserif - sam");
        assert_eq!(separate_folder("Writing/Cloud", "a/b", |_| false), "Writing/Cloud - a-b");
    }

    #[test]
    fn a_taken_folder_is_not_reused() {
        assert_eq!(separate_folder("Typserif", "sam", |name| name == "Typserif - sam"), "Typserif - sam 2");
    }
}
