use std::collections::{HashMap, HashSet};

use super::layout::is_inside;
use super::local_tree::LocalEntry;
use super::records::{Kind, Record};
use super::space::SpaceSync;
use crate::db::Store;
use crate::drive::workspace::{collect_files, content_hash};
use crate::join_path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Content {
    Same,
    Empty,
    Different,
}

fn compare_hashes(known: Option<&str>, found: &str) -> Content {
    if known != Some(found) {
        Content::Different
    } else if found == content_hash(b"") {
        Content::Empty
    } else {
        Content::Same
    }
}

fn compare_file_sets(known: &HashMap<String, String>, found: &HashMap<String, String>) -> Content {
    let empty = content_hash(b"");
    if known != found {
        Content::Different
    } else if found.values().all(|hash| *hash == empty) {
        Content::Empty
    } else {
        Content::Same
    }
}

fn extension(path: &str) -> String {
    path.rsplit_once('.').map(|(_, extension)| extension.to_lowercase()).unwrap_or_default()
}

fn certain_matches(matches: &[Vec<String>]) -> Vec<(usize, String)> {
    let mut times_matched: HashMap<&str, usize> = HashMap::new();
    for path in matches.iter().flatten() {
        *times_matched.entry(path).or_default() += 1;
    }
    matches
        .iter()
        .enumerate()
        .filter_map(|(index, paths)| match paths.as_slice() {
            [path] if times_matched[path.as_str()] == 1 => Some((index, path.clone())),
            _ => None,
        })
        .collect()
}

pub fn topmost(records: Vec<Record>) -> Vec<Record> {
    let paths: Vec<String> = records.iter().map(|record| record.path.clone()).collect();
    records
        .into_iter()
        .filter(|record| !paths.iter().any(|path| *path != record.path && is_inside(&record.path, path)))
        .collect()
}

pub fn move_records(store: &Store, from: &str, to: &str) -> Result<(), String> {
    store.forget_unlinked_projects(to)?;
    store.move_tracked_paths(from, to)?;
    store.move_folder_colors(from, to)
}

impl SpaceSync<'_> {
    pub fn follow_renames(&mut self) {
        if !self.writable || self.shared {
            return;
        }
        self.follow_letter_case();
        self.follow_folders();
        self.follow_items();
    }

    pub fn move_record(&mut self, from: &str, to: &str) -> bool {
        let moved = move_records(self.layout.store, from, to);
        self.reload_records();
        match moved {
            Ok(()) => true,
            Err(error) => {
                self.problem(to, error);
                false
            }
        }
    }

    fn follow_letter_case(&mut self) {
        while let Some((from, to)) = self.next_letter_case_change() {
            if !self.move_record(&from, &to) {
                return;
            }
        }
    }

    fn next_letter_case_change(&self) -> Option<(String, String)> {
        let entries = self.local_entries();
        let listed: HashSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
        let unlisted: Vec<&Record> = self.records.iter().filter(|record| !listed.contains(record.path.as_str()) && self.layout.exists(&record.path)).collect();
        if unlisted.is_empty() {
            return None;
        }
        let by_lowercase: HashMap<String, &LocalEntry> = entries.iter().map(|entry| (entry.path.to_lowercase(), entry)).collect();
        unlisted
            .into_iter()
            .filter_map(|record| by_lowercase.get(&record.path.to_lowercase()).map(|entry| (record, entry)))
            .filter(|(record, entry)| record.kind == entry.kind && self.is_new(&entry.path))
            .min_by_key(|(record, _)| record.path.matches('/').count())
            .map(|(record, entry)| (record.path.clone(), entry.path.clone()))
    }

    fn follow_folders(&mut self) {
        let folders: Vec<Record> = self.records.iter().filter(|record| record.kind == Kind::Folder && self.is_unexplained(record)).cloned().collect();
        self.follow_matches(topmost(folders));
    }

    fn follow_items(&mut self) {
        let items: Vec<Record> = self.records.iter().filter(|record| record.kind != Kind::Folder && self.is_unexplained(record)).cloned().collect();
        self.follow_matches(items);
    }

    fn follow_matches(&mut self, missing: Vec<Record>) {
        if missing.is_empty() {
            return;
        }
        let entries = self.new_entries();
        let matches: Vec<Vec<String>> = missing.iter().map(|record| self.matching_paths(record, &entries)).collect();
        for (index, path) in certain_matches(&matches) {
            self.move_record(&missing[index].path, &path);
        }
    }

    pub fn new_entries(&self) -> Vec<LocalEntry> {
        self.local_entries().iter().filter(|entry| self.is_new(&entry.path)).cloned().collect()
    }

    pub fn matching_paths(&self, record: &Record, entries: &[LocalEntry]) -> Vec<String> {
        entries
            .iter()
            .filter(|entry| entry.kind == record.kind)
            .filter(|entry| {
                let content = if record.kind == Kind::Folder { self.compare_folder(record, &entry.path) } else { self.compare_item(record, &entry.path) };
                content == Content::Same
            })
            .map(|entry| entry.path.clone())
            .collect()
    }

    fn compare_folder(&self, folder: &Record, candidate: &str) -> Content {
        let mut result = Content::Empty;
        for item in self.records.iter().filter(|record| record.kind != Kind::Folder && is_inside(&record.path, &folder.path) && self.in_cloud(record)) {
            let path = format!("{candidate}{}", &item.path[folder.path.len()..]);
            if !self.layout.exists(&path) || !self.is_new(&path) {
                return Content::Different;
            }
            match self.compare_item(item, &path) {
                Content::Different => return Content::Different,
                Content::Same => result = Content::Same,
                Content::Empty => {}
            }
        }
        result
    }

    fn compare_item(&self, record: &Record, candidate: &str) -> Content {
        let store = self.layout.store;
        let known = match record.kind {
            Kind::Folder => return Content::Different,
            Kind::Project => {
                let known = store.meta(&record.path).map(|meta| meta.base_hashes).unwrap_or_default();
                return compare_file_sets(&known, &self.file_hashes(candidate));
            }
            Kind::Document if extension(&record.path) != extension(candidate) => return Content::Different,
            Kind::Document => store.document_link(&record.path).ok().flatten().map(|link| link.base_hash),
            Kind::Drawing => record.content_hash.clone(),
        };
        match self.layout.content_hash(candidate) {
            Some(found) => compare_hashes(known.as_deref(), &found),
            None => Content::Different,
        }
    }

    fn file_hashes(&self, project: &str) -> HashMap<String, String> {
        let files = self.layout.full(project).and_then(|full| collect_files(&full)).unwrap_or_default();
        files
            .into_iter()
            .map(|file| {
                let hash = self.layout.content_hash(&join_path(project, &file)).unwrap_or_default();
                (file, hash)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn files(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(name, content)| (name.to_string(), content_hash(content.as_bytes()))).collect()
    }

    #[test]
    fn one_clear_match_is_followed() {
        assert_eq!(certain_matches(&[paths(&["Sync/new.typ"])]), vec![(0, "Sync/new.typ".to_string())]);
    }

    #[test]
    fn several_copies_are_not_followed() {
        assert!(certain_matches(&[paths(&["Sync/one.typ", "Sync/two.typ"])]).is_empty());
    }

    #[test]
    fn one_file_for_two_missing_items_is_not_followed() {
        assert!(certain_matches(&[paths(&["Sync/new.typ"]), paths(&["Sync/new.typ"])]).is_empty());
    }

    #[test]
    fn empty_and_changed_files_are_no_match() {
        let text = content_hash(b"text");
        let empty = content_hash(b"");
        assert_eq!(compare_hashes(Some(&text), &text), Content::Same);
        assert_eq!(compare_hashes(Some(&empty), &empty), Content::Empty);
        assert_eq!(compare_hashes(Some(&text), &empty), Content::Different);
        assert_eq!(compare_hashes(None, &text), Content::Different);
    }

    #[test]
    fn projects_match_only_with_the_same_files() {
        let known = files(&[("main.typ", "text"), ("notes.typ", "")]);
        assert_eq!(compare_file_sets(&known, &known), Content::Same);
        assert_eq!(compare_file_sets(&known, &files(&[("main.typ", "text")])), Content::Different);
        assert_eq!(compare_file_sets(&HashMap::new(), &HashMap::new()), Content::Empty);
    }

    #[test]
    fn only_the_topmost_folders_are_kept() {
        let records = ["Sync/Notes", "Sync/Notes/Math", "Sync/Notes 2"].map(|path| Record::new(Kind::Folder, path, path, "name", None));
        let kept: Vec<String> = topmost(records.into()).into_iter().map(|record| record.path).collect();
        assert_eq!(kept, paths(&["Sync/Notes", "Sync/Notes 2"]));
    }
}
