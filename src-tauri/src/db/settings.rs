use rusqlite::{params, OptionalExtension};

use super::Store;
use crate::drive::workspace::Settings;

pub const SETTINGS_KEY: &str = "settings";

fn account_secret(account_key: &str) -> String {
    format!("account:{account_key}")
}

fn active_secret(settings: &Settings) -> String {
    match &settings.account_email {
        Some(email) => account_secret(&crate::accounts::saved::account_key(&settings.server_url, email)),
        None => account_secret(settings.server_url.trim_end_matches('/')),
    }
}

impl Store {
    pub fn setting(&self, key: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row("SELECT value FROM settings WHERE key = ?1", params![key], |row| row.get(0))
                .optional()
        })
    }

    pub fn save_setting(&self, key: &str, value: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
        })
        .map(|_| ())
    }

    pub fn forget_setting(&self, key: &str) -> Result<(), String> {
        self.with(|connection| connection.execute("DELETE FROM settings WHERE key = ?1", params![key])).map(|_| ())
    }

    fn stored_settings(&self) -> Result<Option<Settings>, String> {
        self.setting(SETTINGS_KEY)?
            .map(|raw| serde_json::from_str(&raw).map_err(|error| format!("Stored settings are invalid: {error}")))
            .transpose()
    }

    pub fn settings(&self) -> Result<Option<Settings>, String> {
        let Some(mut settings) = self.stored_settings()? else { return Ok(None) };
        settings.device_token = settings.device_token.map(|token| self.secrets.reveal(token));
        for account in &mut settings.saved_accounts {
            account.device_token = self.secrets.reveal(std::mem::take(&mut account.device_token));
        }
        Ok(Some(settings))
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let previous = self.stored_settings().ok().flatten();
        let mut stored = settings.clone();
        stored.device_token = settings.device_token.as_deref().map(|token| self.secrets.protect(&active_secret(settings), token));
        for account in &mut stored.saved_accounts {
            let name = account_secret(&account.key());
            account.device_token = match &stored.device_token {
                Some(active_token) if name == active_secret(settings) => active_token.clone(),
                _ => self.secrets.protect(&name, &account.device_token),
            };
        }
        let raw = serde_json::to_string(&stored).map_err(|error| error.to_string())?;
        self.save_setting(SETTINGS_KEY, &raw)?;

        let kept = tokens(&stored);
        for token in previous.iter().flat_map(tokens).filter(|token| !kept.contains(token)) {
            self.secrets.forget(token);
        }
        Ok(())
    }
}

fn tokens(settings: &Settings) -> Vec<&str> {
    settings.saved_accounts.iter().map(|account| account.device_token.as_str()).chain(settings.device_token.as_deref()).collect()
}

#[cfg(test)]
mod tests {
    use crate::db::secrets::{Secrets, MARKER};
    use crate::db::Store;
    use crate::drive::workspace::Settings;

    fn signed_in_settings() -> Settings {
        serde_json::from_value(serde_json::json!({
            "workspace_root": "/work",
            "server_url": "https://example.org",
            "device_token": "first",
            "account_email": "ada@example.org",
            "saved_accounts": [
                { "server_url": "https://example.org", "device_token": "first", "email": "ada@example.org", "username": "ada" },
                { "server_url": "https://example.org", "device_token": "second", "email": "bob@example.org", "username": "bob" }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn sign_in_keys_are_kept_outside_the_database() {
        let store = Store::in_memory(Secrets::in_memory(true));
        store.save_settings(&signed_in_settings()).unwrap();
        let raw = store.setting("settings").unwrap().unwrap();
        assert!(raw.contains(MARKER) && !raw.contains("\"first\"") && !raw.contains("\"second\""));

        let settings = store.settings().unwrap().unwrap();
        assert_eq!(settings.device_token.as_deref(), Some("first"));
        assert_eq!(settings.saved_accounts[1].device_token, "second");
    }

    #[test]
    fn a_new_sign_in_replaces_the_old_key() {
        let store = Store::in_memory(Secrets::in_memory(true));
        let mut settings = signed_in_settings();
        store.save_settings(&settings).unwrap();
        settings.device_token = Some("newer".to_string());
        store.save_settings(&settings).unwrap();
        let saved = store.settings().unwrap().unwrap();
        assert_eq!(saved.device_token.as_deref(), Some("newer"));
        assert_eq!(saved.saved_accounts[0].device_token, "newer");
    }

    #[test]
    fn sign_in_keys_stay_in_the_database_without_a_keychain() {
        let store = Store::in_memory(Secrets::in_memory(false));
        store.save_settings(&signed_in_settings()).unwrap();
        assert_eq!(store.settings().unwrap().unwrap().device_token.as_deref(), Some("first"));
    }

    #[test]
    fn keys_of_removed_accounts_are_deleted() {
        let store = Store::in_memory(Secrets::in_memory(true));
        let mut settings = signed_in_settings();
        store.save_settings(&settings).unwrap();
        settings.saved_accounts.remove(1);
        store.save_settings(&settings).unwrap();
        assert_eq!(store.secrets.names(), ["account:https://example.org#ada@example.org"]);
    }

    #[test]
    fn the_page_gets_only_the_key_of_the_active_account() {
        let shown = serde_json::to_string(&signed_in_settings().for_page()).unwrap();
        assert!(shown.contains("\"first\"") && !shown.contains("\"second\""));
    }
}
