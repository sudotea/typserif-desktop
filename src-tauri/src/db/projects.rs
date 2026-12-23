use std::collections::HashMap;

use rusqlite::{params, OptionalExtension};

use super::{visible, Store};
use crate::drive::workspace::ProjectMeta;

impl Store {
    pub fn meta(&self, project: &str) -> Result<ProjectMeta, String> {
        let row: Option<(String, Option<String>, Option<String>, Option<String>)> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT entrypoint, cloud_project_id, last_synced_at, account_key FROM projects WHERE path = ?1",
                    params![project],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()
        })?;

        let Some((entrypoint, cloud_project_id, last_synced_at, account_key)) = row else {
            return Ok(ProjectMeta::default());
        };
        let (cloud_project_id, last_synced_at) = if visible(&account_key) { (cloud_project_id, last_synced_at) } else { (None, None) };

        let base_hashes = self.with(|connection| {
            let mut statement = connection
                .prepare("SELECT file_path, hash FROM base_files WHERE project_path = ?1")?;
            let rows = statement.query_map(params![project], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;

            let mut map = HashMap::new();
            for row in rows {
                let (path, hash) = row?;
                map.insert(path, hash);
            }
            Ok(map)
        })?;

        Ok(ProjectMeta {
            entrypoint,
            cloud_project_id,
            last_synced_at,
            base_hashes,
        })
    }

    fn belongs_to_other_account(&self, connection: &rusqlite::Connection, project: &str, active: Option<&str>) -> rusqlite::Result<bool> {
        let owner: Option<Option<String>> = connection
            .query_row("SELECT account_key FROM projects WHERE path = ?1", params![project], |row| row.get(0))
            .optional()?;
        Ok(match (owner.flatten(), active) {
            (Some(owner), Some(active)) => owner != active,
            _ => false,
        })
    }

    pub fn has_project(&self, project: &str) -> Result<bool, String> {
        let found: Option<i64> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT 1 FROM projects WHERE path = ?1",
                    params![project],
                    |row| row.get(0),
                )
                .optional()
        })?;
        Ok(found.is_some())
    }

    pub fn save_meta(&self, project: &str, meta: &ProjectMeta) -> Result<(), String> {
        self.in_transaction(|connection| {
            let active = crate::accounts::saved::active_key();
            let owner = meta.cloud_project_id.as_ref().and(active.clone());
            connection.execute(
                "INSERT INTO projects (path, entrypoint, cloud_project_id, last_synced_at, account_key)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(path) DO UPDATE SET
                   entrypoint = excluded.entrypoint,
                   cloud_project_id = CASE WHEN ?6 THEN projects.cloud_project_id ELSE excluded.cloud_project_id END,
                   last_synced_at = CASE WHEN ?6 THEN projects.last_synced_at ELSE excluded.last_synced_at END,
                   account_key = CASE WHEN ?6 THEN projects.account_key ELSE excluded.account_key END",
                params![
                    project,
                    meta.entrypoint,
                    meta.cloud_project_id,
                    meta.last_synced_at,
                    owner,
                    meta.cloud_project_id.is_none() && self.belongs_to_other_account(connection, project, active.as_deref())?
                ],
            )?;

            for (file, hash) in &meta.base_hashes {
                connection.execute(
                    "INSERT INTO base_files (project_path, file_path, hash)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(project_path, file_path) DO UPDATE SET hash = excluded.hash",
                    params![project, file, hash],
                )?;
            }

            let mut statement = connection
                .prepare("SELECT file_path FROM base_files WHERE project_path = ?1")?;
            let existing: Vec<String> = statement
                .query_map(params![project], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<String>>>()?;

            for file in existing {
                if !meta.base_hashes.contains_key(&file) {
                    connection.execute(
                        "DELETE FROM base_files WHERE project_path = ?1 AND file_path = ?2",
                        params![project, file],
                    )?;
                }
            }

            Ok(())
        })
    }

    pub fn forget_project(&self, project: &str) -> Result<(), String> {
        if let Some(token) = self.stored_link_token(project)? {
            self.secrets.forget(&token);
        }
        self.in_transaction(|connection| {
            connection.execute(
                "DELETE FROM base_files WHERE project_path = ?1",
                params![project],
            )?;
            connection.execute("DELETE FROM projects WHERE path = ?1", params![project])?;
            connection.execute("DELETE FROM citation_syncs WHERE target_path = ?1", params![project])?;
            connection.execute("DELETE FROM git_link_files WHERE project_path = ?1", params![project])?;
            connection.execute("DELETE FROM git_links WHERE project_path = ?1", params![project])?;
            Ok(())
        })
    }

    pub fn rename_project(&self, from: &str, to: &str) -> Result<(), String> {
        self.in_transaction(|connection| {
            connection.execute(
                "UPDATE projects SET path = ?2 WHERE path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE base_files SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE citation_syncs SET target_path = ?2 WHERE target_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE git_links SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE git_link_files SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            Ok(())
        })
    }

    pub fn base_snapshot(&self, project: &str, file: &str) -> Result<Option<Vec<u8>>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT content FROM base_files WHERE project_path = ?1 AND file_path = ?2",
                    params![project, file],
                    |row| row.get::<_, Option<Vec<u8>>>(0),
                )
                .optional()
                .map(|value| value.flatten())
        })
    }

    pub fn save_base_snapshot(
        &self,
        project: &str,
        file: &str,
        hash: &str,
        content: &[u8],
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO base_files (project_path, file_path, hash, content)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(project_path, file_path) DO UPDATE SET
                   hash = excluded.hash,
                   content = excluded.content",
                params![project, file, hash, content],
            )?;
            Ok(())
        })
    }

    pub fn all_cloud_project_links(&self) -> Result<Vec<(String, String, Option<String>)>, String> {
        self.with(|connection| {
            let mut statement = connection.prepare(
                "SELECT path, cloud_project_id, last_synced_at FROM projects
                 WHERE cloud_project_id IS NOT NULL AND (account_key IS NULL OR ?1 IS NULL OR account_key = ?1)",
            )?;
            let rows = statement.query_map(params![crate::accounts::saved::active_key()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })
    }
}
