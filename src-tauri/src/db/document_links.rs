use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::Store;

#[derive(Serialize, Clone)]
pub struct DocumentLink {
    pub document_id: String,
    pub base_hash: String,
    pub role: String,
    pub base_content: String,
    pub synced_at: Option<String>,
}

impl Store {
    pub fn save_document_link(
        &self,
        path: &str,
        document_id: &str,
        base_hash: &str,
        role: &str,
        base_content: &str,
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO document_links
                   (path, document_id, base_hash, role, base_content, synced_at, account_key)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(path) DO UPDATE SET
                   document_id = excluded.document_id,
                   base_hash = excluded.base_hash,
                   role = excluded.role,
                   base_content = excluded.base_content,
                   synced_at = excluded.synced_at,
                   account_key = excluded.account_key",
                params![
                    path,
                    document_id,
                    base_hash,
                    role,
                    base_content,
                    chrono::Utc::now().to_rfc3339(),
                    crate::accounts::saved::active_key()
                ],
            )?;
            Ok(())
        })
    }

    pub fn document_link(&self, path: &str) -> Result<Option<DocumentLink>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT document_id, base_hash, role, base_content, synced_at
                     FROM document_links WHERE path = ?1 AND (account_key IS NULL OR ?2 IS NULL OR account_key = ?2)",
                    params![path, crate::accounts::saved::active_key()],
                    |row| {
                        Ok(DocumentLink {
                            document_id: row.get(0)?,
                            base_hash: row.get(1)?,
                            role: row.get(2)?,
                            base_content: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                            synced_at: row.get(4)?,
                        })
                    },
                )
                .optional()
        })
    }

    pub fn linked_document_id(&self, path: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT document_id FROM document_links WHERE path = ?1 AND (account_key IS NULL OR ?2 IS NULL OR account_key = ?2)",
                    params![path, crate::accounts::saved::active_key()],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn document_synced_at(&self, path: &str) -> Result<Option<Option<String>>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT synced_at FROM document_links WHERE path = ?1 AND (account_key IS NULL OR ?2 IS NULL OR account_key = ?2)",
                    params![path, crate::accounts::saved::active_key()],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn all_document_links(&self) -> Result<Vec<(String, String, Option<String>)>, String> {
        self.with(|connection| {
            let mut statement = connection
                .prepare("SELECT path, document_id, synced_at FROM document_links WHERE account_key IS NULL OR ?1 IS NULL OR account_key = ?1")?;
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

    pub fn forget_document_link(&self, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM document_links WHERE path = ?1", params![path])?;
            Ok(())
        })
    }

    pub fn linked_to_any_account(&self, path: &str) -> Result<bool, String> {
        let found: Option<i64> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT 1 FROM document_links WHERE path = ?1
                     UNION SELECT 1 FROM projects WHERE path = ?1 AND cloud_project_id IS NOT NULL",
                    params![path],
                    |row| row.get(0),
                )
                .optional()
        })?;
        Ok(found.is_some())
    }

    pub fn claim_unowned_links(&self, account_key: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE projects SET account_key = ?1 WHERE account_key IS NULL AND cloud_project_id IS NOT NULL",
                params![account_key],
            )?;
            connection.execute("UPDATE document_links SET account_key = ?1 WHERE account_key IS NULL", params![account_key])?;
            Ok(())
        })
    }
}
