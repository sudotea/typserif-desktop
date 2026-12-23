use std::path::Path;

use super::layout::{DRAWING_EXTENSION, SHARED_FOLDER, TEAMS_FOLDER, TRASH_FOLDER};
use super::records::Kind;
use super::space::SpaceSync;
use crate::drive::workspace::{is_document_file, is_project_dir};
use crate::join_path;

const RESERVED_AT_ROOT: [&str; 3] = [TEAMS_FOLDER, SHARED_FOLDER, TRASH_FOLDER];

pub struct LocalEntry {
    pub kind: Kind,
    pub path: String,
}

impl SpaceSync<'_> {
    pub fn is_skipped(&self, parent: &str, name: &str) -> bool {
        let at_personal_root = self.key == "personal" && parent == self.layout.base;
        name.starts_with('.') || (at_personal_root && RESERVED_AT_ROOT.contains(&name))
    }

    pub fn local_kind(&self, path: &str, full: &Path) -> Option<Kind> {
        if full.is_symlink() && full.is_dir() && self.is_in_extra(path) {
            return None;
        }
        if full.is_dir() {
            let is_project = is_project_dir(full) || self.layout.store.has_project(path).unwrap_or(false);
            return Some(if is_project { Kind::Project } else { Kind::Folder });
        }
        if is_document_file(path) {
            return Some(Kind::Document);
        }
        (path.to_lowercase().ends_with(DRAWING_EXTENSION) && self.features.drawings).then_some(Kind::Drawing)
    }

    pub fn local_entries(&self) -> Vec<LocalEntry> {
        let mut entries = Vec::new();
        self.collect_entries(&self.layout.base, &mut entries);
        for extra in &self.extras {
            self.collect_entries(&extra.path, &mut entries);
        }
        entries
    }

    pub fn entries_inside(&self, folder: &str) -> Vec<LocalEntry> {
        let mut entries = Vec::new();
        self.collect_entries(folder, &mut entries);
        entries
    }

    fn collect_entries(&self, parent: &str, entries: &mut Vec<LocalEntry>) {
        let Ok(full) = self.layout.full(parent) else { return };
        let Ok(children) = std::fs::read_dir(full) else { return };
        for child in children.filter_map(|child| child.ok()) {
            let name = child.file_name().to_string_lossy().to_string();
            if self.is_skipped(parent, &name) {
                continue;
            }
            let path = join_path(parent, &name);
            let Some(kind) = self.local_kind(&path, &child.path()) else { continue };
            if kind == Kind::Folder {
                self.collect_entries(&path, entries);
            }
            entries.push(LocalEntry { kind, path });
        }
    }
}
