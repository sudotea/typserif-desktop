use std::io::{Read, Write};

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use rusqlite::{params, Connection, OptionalExtension};

use crate::drive::workspace::content_hash;

pub const TABLE: &str = "CREATE TABLE IF NOT EXISTS file_versions (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        path TEXT NOT NULL,
        kind TEXT NOT NULL,
        label TEXT,
        content BLOB NOT NULL,
        content_hash TEXT NOT NULL,
        created_at TEXT NOT NULL,
        updated_at TEXT
    )";
pub const PATH_INDEX: &str = "CREATE INDEX IF NOT EXISTS file_versions_path ON file_versions (path, id)";
pub const MOVE_PATHS: &str =
    "UPDATE file_versions SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'";
pub const FORGET_PATHS: &str = "DELETE FROM file_versions WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'";

pub const KIND_AUTO: &str = "auto";
pub const KIND_ORIGINAL: &str = "original";
pub const KIND_MANUAL: &str = "manual";
pub const KIND_RESTORE: &str = "restore";

pub const MAX_CONTENT_BYTES: usize = 2 * 1024 * 1024;
const MAX_VERSIONS_PER_FILE: i64 = 200;
const MERGE_MINUTES: i64 = 5;
const KEEP_DAYS: i64 = 90;

struct LatestVersion {
    id: i64,
    kind: String,
    label: Option<String>,
    content_hash: String,
    created_at: String,
}

fn timestamp(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn compress(content: &str) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    let written = encoder.write_all(content.as_bytes()).and_then(|_| encoder.finish());
    written.unwrap_or_default()
}

pub fn decompress(content: &[u8]) -> Result<String, String> {
    let mut text = String::new();
    ZlibDecoder::new(content).read_to_string(&mut text).map_err(|error| error.to_string())?;
    Ok(text)
}

fn latest(connection: &Connection, path: &str) -> rusqlite::Result<Option<LatestVersion>> {
    connection
        .query_row(
            "SELECT id, kind, label, content_hash, created_at FROM file_versions WHERE path = ?1 ORDER BY id DESC LIMIT 1",
            params![path],
            |row| {
                Ok(LatestVersion {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    label: row.get(2)?,
                    content_hash: row.get(3)?,
                    created_at: row.get(4)?,
                })
            },
        )
        .optional()
}

fn insert(connection: &Connection, path: &str, kind: &str, content: &str, now: DateTime<Utc>) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO file_versions (path, kind, content, content_hash, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![path, kind, compress(content), content_hash(content.as_bytes()), timestamp(now)],
    )?;
    connection.execute(
        "DELETE FROM file_versions WHERE path = ?1 AND label IS NULL
         AND id NOT IN (SELECT id FROM file_versions WHERE path = ?1 ORDER BY id DESC LIMIT ?2)",
        params![path, MAX_VERSIONS_PER_FILE],
    )?;
    Ok(())
}

fn can_merge(version: &LatestVersion, now: DateTime<Utc>) -> bool {
    version.kind == KIND_AUTO && version.label.is_none() && version.created_at >= timestamp(now - Duration::minutes(MERGE_MINUTES))
}

pub fn record_save(connection: &Connection, path: &str, before: Option<&str>, content: &str, now: DateTime<Utc>) -> rusqlite::Result<()> {
    if before == Some(content) || content.len() > MAX_CONTENT_BYTES {
        return Ok(());
    }
    let mut latest_version = latest(connection, path)?;
    if let Some(before) = before.filter(|text| !text.is_empty() && text.len() <= MAX_CONTENT_BYTES) {
        let is_known = latest_version.as_ref().is_some_and(|version| version.content_hash == content_hash(before.as_bytes()));
        if !is_known {
            insert(connection, path, KIND_ORIGINAL, before, now)?;
            latest_version = latest(connection, path)?;
        }
    }
    let hash = content_hash(content.as_bytes());
    match latest_version {
        Some(version) if version.content_hash == hash => Ok(()),
        Some(version) if can_merge(&version, now) => connection
            .execute(
                "UPDATE file_versions SET content = ?2, content_hash = ?3, updated_at = ?4 WHERE id = ?1",
                params![version.id, compress(content), hash, timestamp(now)],
            )
            .map(|_| ()),
        _ => insert(connection, path, KIND_AUTO, content, now),
    }
}

pub fn record_checkpoint(connection: &Connection, path: &str, kind: &str, content: &str, now: DateTime<Utc>) -> rusqlite::Result<()> {
    match latest(connection, path)? {
        Some(version) if version.content_hash == content_hash(content.as_bytes()) => connection
            .execute("UPDATE file_versions SET kind = ?2 WHERE id = ?1", params![version.id, kind])
            .map(|_| ()),
        _ => insert(connection, path, kind, content, now),
    }
}

pub fn remove_old_versions(connection: &Connection, now: DateTime<Utc>) -> rusqlite::Result<usize> {
    connection.execute(
        "DELETE FROM file_versions WHERE label IS NULL AND COALESCE(updated_at, created_at) < ?1",
        params![timestamp(now - Duration::days(KEEP_DAYS))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATH: &str = "thesis/main.typ";

    fn database() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute(TABLE, []).unwrap();
        connection
    }

    fn texts(connection: &Connection, path: &str) -> Vec<(String, String)> {
        let mut statement = connection.prepare("SELECT kind, content FROM file_versions WHERE path = ?1 ORDER BY id").unwrap();
        let rows = statement.query_map(params![path], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))).unwrap();
        rows.map(|row| row.unwrap()).map(|(kind, content)| (kind, decompress(&content).unwrap())).collect()
    }

    fn version(kind: &str, content: &str) -> (String, String) {
        (kind.to_string(), content.to_string())
    }

    #[test]
    fn close_saves_share_a_version_and_the_original_is_kept() {
        let connection = database();
        let start = Utc::now();
        record_save(&connection, PATH, Some("one"), "two", start).unwrap();
        record_save(&connection, PATH, Some("two"), "three", start + Duration::minutes(1)).unwrap();
        assert_eq!(texts(&connection, PATH), vec![version(KIND_ORIGINAL, "one"), version(KIND_AUTO, "three")]);
        record_save(&connection, PATH, Some("three"), "four", start + Duration::minutes(10)).unwrap();
        assert_eq!(texts(&connection, PATH).len(), 3);
    }

    #[test]
    fn changes_from_outside_get_their_own_version() {
        let connection = database();
        let start = Utc::now();
        record_save(&connection, PATH, None, "one", start).unwrap();
        record_save(&connection, PATH, Some("synced"), "two", start).unwrap();
        assert_eq!(texts(&connection, PATH), vec![version(KIND_AUTO, "one"), version(KIND_ORIGINAL, "synced"), version(KIND_AUTO, "two")]);
    }

    #[test]
    fn a_checkpoint_is_not_overwritten_by_the_next_save() {
        let connection = database();
        let now = Utc::now();
        record_save(&connection, PATH, None, "one", now).unwrap();
        record_checkpoint(&connection, PATH, KIND_MANUAL, "one", now).unwrap();
        record_save(&connection, PATH, Some("one"), "two", now).unwrap();
        assert_eq!(texts(&connection, PATH), vec![version(KIND_MANUAL, "one"), version(KIND_AUTO, "two")]);
    }

    #[test]
    fn history_follows_a_renamed_folder_and_ages_out() {
        let connection = database();
        let now = Utc::now();
        record_save(&connection, PATH, None, "one", now - Duration::days(KEEP_DAYS + 1)).unwrap();
        connection.execute(MOVE_PATHS, params!["thesis", "book"]).unwrap();
        assert_eq!(texts(&connection, "book/main.typ").len(), 1);
        assert_eq!(remove_old_versions(&connection, now).unwrap(), 1);
    }
}
