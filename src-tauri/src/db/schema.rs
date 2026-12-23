use crate::drive::file_history;

pub const SCHEMA: [&str; 21] = [
    "CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS projects (
        path TEXT PRIMARY KEY,
        entrypoint TEXT NOT NULL DEFAULT 'main.typ',
        cloud_project_id TEXT,
        last_synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS base_files (
        project_path TEXT NOT NULL,
        file_path TEXT NOT NULL,
        hash TEXT NOT NULL,
        content BLOB,
        PRIMARY KEY (project_path, file_path)
    )",
    "CREATE TABLE IF NOT EXISTS document_links (
        path TEXT PRIMARY KEY,
        document_id TEXT NOT NULL,
        base_hash TEXT NOT NULL,
        role TEXT NOT NULL,
        base_content TEXT,
        synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS thumbnails (
        path TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        data TEXT NOT NULL,
        source_modified INTEGER NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS previews (
        path TEXT NOT NULL,
        entrypoint TEXT NOT NULL,
        content TEXT NOT NULL,
        saved_at INTEGER NOT NULL,
        PRIMARY KEY (path, entrypoint)
    )",
    "CREATE TABLE IF NOT EXISTS cloud_cache (
        key TEXT PRIMARY KEY,
        payload TEXT NOT NULL,
        cached_at TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS folder_colors (
        path TEXT PRIMARY KEY,
        color TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS shortcuts (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        path TEXT NOT NULL,
        created_at TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS citation_syncs (
        id TEXT PRIMARY KEY,
        target_path TEXT NOT NULL,
        library_id TEXT NOT NULL,
        library_name TEXT NOT NULL,
        collection_key TEXT,
        collection_name TEXT,
        file_name TEXT NOT NULL,
        item_count INTEGER NOT NULL DEFAULT 0,
        last_synced_at TEXT,
        UNIQUE (target_path, file_name)
    )",
    "CREATE TABLE IF NOT EXISTS git_links (
        project_path TEXT PRIMARY KEY,
        repo_url TEXT NOT NULL,
        branch TEXT NOT NULL,
        folder TEXT NOT NULL DEFAULT '',
        token TEXT,
        uses_account INTEGER NOT NULL DEFAULT 0,
        excluded_paths TEXT,
        base_commit TEXT,
        last_synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS git_link_files (
        project_path TEXT NOT NULL,
        path TEXT NOT NULL,
        blob_sha TEXT NOT NULL,
        content_hash TEXT NOT NULL,
        PRIMARY KEY (project_path, path)
    )",
    "CREATE TABLE IF NOT EXISTS reference_items (
        id TEXT PRIMARY KEY,
        citation_key TEXT NOT NULL,
        csl TEXT NOT NULL,
        source TEXT NOT NULL,
        updated_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS reference_collections (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS reference_memberships (
        item_id TEXT NOT NULL,
        collection_id TEXT NOT NULL,
        PRIMARY KEY (item_id, collection_id)
    )",
    "CREATE TABLE IF NOT EXISTS mirror_items (
        account_key TEXT NOT NULL,
        space TEXT NOT NULL,
        kind TEXT NOT NULL,
        cloud_id TEXT NOT NULL,
        path TEXT NOT NULL,
        synced_path TEXT NOT NULL,
        name TEXT NOT NULL,
        folder_id TEXT,
        cloud_updated_at TEXT,
        local_modified INTEGER,
        PRIMARY KEY (account_key, space, kind, cloud_id)
    )",
    "CREATE INDEX IF NOT EXISTS mirror_items_path ON mirror_items (path)",
    "CREATE TABLE IF NOT EXISTS device_tags (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        color TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS device_tag_items (
        tag_id TEXT NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (tag_id, path)
    )",
    file_history::TABLE,
    file_history::PATH_INDEX,
];

pub const MIGRATIONS: [&str; 10] = [
    "ALTER TABLE document_links ADD COLUMN synced_at TEXT",
    "ALTER TABLE projects RENAME COLUMN space_id TO cloud_project_id",
    "ALTER TABLE git_links ADD COLUMN provider TEXT NOT NULL DEFAULT 'github'",
    "ALTER TABLE git_links ADD COLUMN username TEXT",
    "ALTER TABLE git_links ADD COLUMN host_key TEXT",
    "ALTER TABLE git_links ADD COLUMN use_app_key INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE projects ADD COLUMN account_key TEXT",
    "ALTER TABLE document_links ADD COLUMN account_key TEXT",
    "ALTER TABLE mirror_items ADD COLUMN content_hash TEXT",
    "ALTER TABLE mirror_items ADD COLUMN delete_requested INTEGER NOT NULL DEFAULT 0",
];
