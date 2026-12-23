use rusqlite::{params, Row};

use crate::db::Store;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Document,
    Project,
    Drawing,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::Document => "document",
            Kind::Project => "project",
            Kind::Drawing => "drawing",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "folder" => Some(Kind::Folder),
            "document" => Some(Kind::Document),
            "project" => Some(Kind::Project),
            "drawing" => Some(Kind::Drawing),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Record {
    pub kind: Kind,
    pub cloud_id: String,
    pub path: String,
    pub synced_path: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub cloud_updated_at: Option<String>,
    pub local_modified: Option<i64>,
    pub content_hash: Option<String>,
    pub delete_requested: bool,
}

impl Record {
    pub fn new(kind: Kind, cloud_id: &str, path: &str, name: &str, folder_id: Option<&str>) -> Self {
        Record {
            kind,
            cloud_id: cloud_id.to_string(),
            path: path.to_string(),
            synced_path: path.to_string(),
            name: name.to_string(),
            folder_id: folder_id.map(str::to_string),
            cloud_updated_at: None,
            local_modified: None,
            content_hash: None,
            delete_requested: false,
        }
    }
}

fn account() -> String {
    crate::accounts::saved::active_key().unwrap_or_default()
}

fn read_record(row: &Row) -> rusqlite::Result<Option<Record>> {
    let Some(kind) = Kind::parse(&row.get::<_, String>(0)?) else { return Ok(None) };
    Ok(Some(Record {
        kind,
        cloud_id: row.get(1)?,
        path: row.get(2)?,
        synced_path: row.get(3)?,
        name: row.get(4)?,
        folder_id: row.get(5)?,
        cloud_updated_at: row.get(6)?,
        local_modified: row.get(7)?,
        content_hash: row.get(8)?,
        delete_requested: row.get(9)?,
    }))
}

pub fn load(store: &Store, space: &str) -> Result<Vec<Record>, String> {
    let rows = store.with(|connection| {
        let mut statement = connection.prepare(
            "SELECT kind, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified, content_hash, delete_requested
             FROM mirror_items WHERE account_key = ?1 AND space = ?2",
        )?;
        let rows = statement.query_map(params![account(), space], read_record)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
    })?;
    Ok(rows.into_iter().flatten().collect())
}

pub fn request_delete(store: &Store, path: &str, requested: bool) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "UPDATE mirror_items SET delete_requested = ?2
             WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            params![path, requested],
        )?;
        Ok(())
    })
}

pub fn forget_inside(store: &Store, path: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "DELETE FROM mirror_items
             WHERE account_key = ?1 AND (path = ?2 OR substr(path, 1, length(?2) + 1) = ?2 || '/')",
            params![account(), path],
        )?;
        Ok(())
    })
}

pub fn has_other_owner(store: &Store, path: &str) -> Result<bool, String> {
    store.with(|connection| {
        connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM mirror_items WHERE path = ?1 AND account_key <> ?2)",
            params![path, account()],
            |row| row.get(0),
        )
    })
}

pub fn forget_everywhere(store: &Store, path: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute("DELETE FROM mirror_items WHERE path = ?1", params![path])?;
        Ok(())
    })
}

pub fn save(store: &Store, space: &str, record: &Record) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "INSERT INTO mirror_items (account_key, space, kind, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified, content_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(account_key, space, kind, cloud_id) DO UPDATE SET
               path = excluded.path,
               synced_path = excluded.synced_path,
               name = excluded.name,
               folder_id = excluded.folder_id,
               cloud_updated_at = excluded.cloud_updated_at,
               local_modified = excluded.local_modified,
               content_hash = excluded.content_hash",
            params![
                account(),
                space,
                record.kind.as_str(),
                record.cloud_id,
                record.path,
                record.synced_path,
                record.name,
                record.folder_id,
                record.cloud_updated_at,
                record.local_modified,
                record.content_hash
            ],
        )?;
        Ok(())
    })
}

pub fn forget(store: &Store, space: &str, record: &Record) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "DELETE FROM mirror_items WHERE account_key = ?1 AND space = ?2 AND kind = ?3 AND cloud_id = ?4",
            params![account(), space, record.kind.as_str(), record.cloud_id],
        )?;
        Ok(())
    })
}

pub fn shift_synced_paths(store: &Store, from: &str, to: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "UPDATE mirror_items SET synced_path = ?2 || substr(synced_path, length(?1) + 1)
             WHERE synced_path = ?1 OR substr(synced_path, 1, length(?1) + 1) = ?1 || '/'",
            params![from, to],
        )?;
        Ok(())
    })
}
