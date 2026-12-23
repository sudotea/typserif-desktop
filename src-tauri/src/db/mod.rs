mod document_links;
mod folders;
mod keychain_move;
mod previews;
mod private_files;
mod projects;
mod schema;
mod secrets;
mod settings;
mod tracked_paths;

use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use document_links::DocumentLink;
use schema::{MIGRATIONS, SCHEMA};
pub use secrets::{Secrets, MARKER};

use crate::drive::file_history;

pub struct Store {
    connection: Mutex<Connection>,
    secrets: Secrets,
}

fn visible(account_key: &Option<String>) -> bool {
    match (account_key, crate::accounts::saved::active_key()) {
        (Some(owner), Some(active)) => *owner == active,
        _ => true,
    }
}

impl Store {
    pub fn secrets(&self) -> &Secrets {
        &self.secrets
    }

    pub fn open(app: &AppHandle) -> Result<Self, String> {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("Cannot resolve data directory: {}", e))?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        private_files::make_private(&dir);

        let database = dir.join("typst-desktop.db");
        let connection = Connection::open(&database).map_err(|e| e.to_string())?;
        connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .map_err(|e| e.to_string())?;
        private_files::make_database_private(&database);
        Self::prepare(connection, Secrets::system())
    }

    #[cfg(test)]
    pub fn in_memory(secrets: Secrets) -> Self {
        Self::prepare(Connection::open_in_memory().unwrap(), secrets).unwrap()
    }

    fn prepare(connection: Connection, secrets: Secrets) -> Result<Self, String> {
        connection
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| e.to_string())?;
        connection
            .pragma_update(None, "synchronous", "NORMAL")
            .map_err(|e| e.to_string())?;
        connection
            .pragma_update_and_check(None, "secure_delete", "ON", |_| Ok(()))
            .map_err(|e| e.to_string())?;

        for statement in SCHEMA {
            connection.execute(statement, []).map_err(|e| e.to_string())?;
        }

        for statement in MIGRATIONS {
            let _ = connection.execute(statement, []);
        }
        let _ = file_history::remove_old_versions(&connection, chrono::Utc::now());

        Ok(Store {
            connection: Mutex::new(connection),
            secrets,
        })
    }

    pub(crate) fn with<T>(&self, run: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "Local database lock poisoned".to_string())?;
        run(&connection).map_err(|e| e.to_string())
    }

    pub(crate) fn in_transaction<T>(&self, run: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        self.with(|connection| {
            let transaction = connection.unchecked_transaction()?;
            let result = run(&transaction)?;
            transaction.commit()?;
            Ok(result)
        })
    }
}
