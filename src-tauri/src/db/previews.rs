use rusqlite::{params, OptionalExtension};

use super::Store;

const MAX_PREVIEWS: i64 = 30;

impl Store {
    pub fn thumbnail(&self, path: &str, modified: i64) -> Result<Option<(String, String)>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT kind, data FROM thumbnails
                     WHERE path = ?1 AND source_modified >= ?2",
                    params![path, modified],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )
                .optional()
        })
    }

    pub fn save_thumbnail(
        &self,
        path: &str,
        kind: &str,
        data: &str,
        modified: i64,
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO thumbnails (path, kind, data, source_modified)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(path) DO UPDATE SET
                   kind = excluded.kind,
                   data = excluded.data,
                   source_modified = excluded.source_modified",
                params![path, kind, data, modified],
            )?;
            Ok(())
        })
    }

    pub fn clear_thumbnails(&self) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM thumbnails", [])?;
            Ok(())
        })
    }

    pub fn preview(&self, path: &str, entrypoint: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT content FROM previews WHERE path = ?1 AND entrypoint = ?2",
                    params![path, entrypoint],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn save_preview(&self, path: &str, entrypoint: &str, content: &str) -> Result<(), String> {
        let saved_at = chrono::Utc::now().timestamp_millis();
        self.with(|connection| {
            connection.execute(
                "INSERT OR REPLACE INTO previews (path, entrypoint, content, saved_at) VALUES (?1, ?2, ?3, ?4)",
                params![path, entrypoint, content, saved_at],
            )?;
            connection.execute(
                "DELETE FROM previews WHERE rowid NOT IN (SELECT rowid FROM previews ORDER BY saved_at DESC LIMIT ?1)",
                params![MAX_PREVIEWS],
            )?;
            Ok(())
        })
    }

    pub fn move_previews(&self, from: &str, to: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE OR REPLACE previews
                 SET path = ?2 || substr(path, length(?1) + 1)
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![from, to],
            )?;
            Ok(())
        })
    }

    pub fn forget_previews(&self, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "DELETE FROM previews
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![path],
            )?;
            Ok(())
        })
    }

    pub fn cloud_cache(&self, key: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT payload FROM cloud_cache WHERE key = ?1",
                    params![key],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn save_cloud_cache(&self, key: &str, payload: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO cloud_cache (key, payload, cached_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET
                   payload = excluded.payload,
                   cached_at = excluded.cached_at",
                params![key, payload, chrono::Utc::now().to_rfc3339()],
            )?;
            Ok(())
        })
    }
}
