use rusqlite::params;

use super::secrets::Secrets;
use super::settings::SETTINGS_KEY;
use super::Store;
use crate::citations::storage::ZOTERO_SETTING;
use crate::git::accounts::ACCOUNTS_SETTING;

impl Store {
    fn plain_link_tokens(&self) -> Result<Vec<(String, String)>, String> {
        let links: Vec<(String, String)> = self.with(|connection| {
            let mut statement = connection.prepare("SELECT project_path, token FROM git_links WHERE token IS NOT NULL")?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect()
        })?;
        Ok(links.into_iter().filter(|(_, token)| !Secrets::is_protected(token)).collect())
    }

    fn move_keys(&self) -> Result<bool, String> {
        let mut moved = false;
        if let Some(settings) = self.settings()? {
            let before = self.setting(SETTINGS_KEY)?;
            self.save_settings(&settings)?;
            moved |= before != self.setting(SETTINGS_KEY)?;
        }
        let git_accounts = self.git_accounts()?;
        if !git_accounts.is_empty() {
            let before = self.setting(ACCOUNTS_SETTING)?;
            self.save_git_accounts(&git_accounts)?;
            moved |= before != self.setting(ACCOUNTS_SETTING)?;
        }
        if let Some(account) = self.zotero_account()? {
            let before = self.setting(ZOTERO_SETTING)?;
            self.save_zotero_account(&account)?;
            moved |= before != self.setting(ZOTERO_SETTING)?;
        }
        for (path, token) in self.plain_link_tokens()? {
            let stored = self.protect_link_token(None, &token);
            moved |= stored != token;
            self.with(|connection| connection.execute("UPDATE git_links SET token = ?2 WHERE project_path = ?1", params![path, stored]))?;
        }
        Ok(moved)
    }

    pub fn move_keys_to_keychain(&self) {
        match self.move_keys() {
            Ok(true) => {
                let cleaned = self.with(|connection| connection.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);"));
                if let Err(error) = cleaned {
                    eprintln!("Old keys could not be cleared from the database: {error}");
                }
            }
            Ok(false) => {}
            Err(error) => eprintln!("Keys could not be moved to the keychain: {error}"),
        }
    }
}
