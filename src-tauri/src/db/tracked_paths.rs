use rusqlite::params;

use super::Store;
use crate::drive::file_history;

impl Store {
    pub fn move_tracked_paths(&self, from: &str, to: &str) -> Result<(), String> {
        const MOVES: [&str; 9] = [
            "UPDATE projects SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE base_files SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE citation_syncs SET target_path = ?2 || substr(target_path, length(?1) + 1) WHERE target_path = ?1 OR substr(target_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE git_links SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE git_link_files SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE document_links SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE mirror_items SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE device_tag_items SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            file_history::MOVE_PATHS,
        ];
        self.in_transaction(|connection| {
            for statement in MOVES {
                connection.execute(statement, params![from, to])?;
            }
            Ok(())
        })
    }

    pub fn move_file_history(&self, from: &str, to: &str) -> Result<(), String> {
        self.with(|connection| connection.execute(file_history::MOVE_PATHS, params![from, to])).map(|_| ())
    }

    pub fn forget_file_history(&self, path: &str) -> Result<(), String> {
        self.with(|connection| connection.execute(file_history::FORGET_PATHS, params![path])).map(|_| ())
    }

    pub fn forget_tracked_paths(&self, path: &str) -> Result<(), String> {
        const FORGETS: [&str; 3] = [
            "DELETE FROM projects WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM base_files WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM document_links WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
        ];
        self.in_transaction(|connection| {
            for statement in FORGETS {
                connection.execute(statement, params![path])?;
            }
            Ok(())
        })
    }

    pub fn unlink_documents_inside(&self, folder: &str) -> Result<(), String> {
        self.with(|connection| connection.execute("DELETE FROM document_links WHERE substr(path, 1, length(?1) + 1) = ?1 || '/'", params![folder])).map(|_| ())
    }

    pub fn unlink_tracked_paths(&self, path: &str) -> Result<(), String> {
        const UNLINKS: [&str; 3] = [
            "UPDATE projects SET cloud_project_id = NULL, last_synced_at = NULL, account_key = NULL WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM base_files WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM document_links WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
        ];
        self.in_transaction(|connection| {
            for statement in UNLINKS {
                connection.execute(statement, params![path])?;
            }
            Ok(())
        })
    }

    pub fn forget_unlinked_projects(&self, path: &str) -> Result<(), String> {
        const FORGETS: [&str; 2] = [
            "DELETE FROM base_files WHERE project_path IN (
                SELECT path FROM projects
                WHERE cloud_project_id IS NULL AND (path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/')
             )",
            "DELETE FROM projects
             WHERE cloud_project_id IS NULL AND (path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/')",
        ];
        self.in_transaction(|connection| {
            for statement in FORGETS {
                connection.execute(statement, params![path])?;
            }
            Ok(())
        })
    }
}
