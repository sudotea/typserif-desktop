use std::cell::OnceCell;
use std::collections::HashMap;

use super::local_tree::LocalEntry;
use super::records::{self, KnownPaths, Record};
use super::space::SpaceSync;

#[derive(Default)]
pub struct RecordedPaths(HashMap<String, usize>);

impl RecordedPaths {
    pub fn add(&mut self, path: &str) {
        *self.0.entry(path.to_string()).or_default() += 1;
    }

    pub fn remove(&mut self, path: &str) {
        if let Some(count) = self.0.get_mut(path) {
            *count -= 1;
            if *count == 0 {
                self.0.remove(path);
            }
        }
    }

    pub fn contains(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
}

#[derive(Default)]
pub struct LocalMemory {
    pub recorded: RecordedPaths,
    known_paths: OnceCell<Option<KnownPaths>>,
    entries: OnceCell<Vec<LocalEntry>>,
}

impl LocalMemory {
    pub fn for_records(records: &[Record]) -> Self {
        let mut memory = LocalMemory::default();
        records.iter().for_each(|record| memory.recorded.add(&record.path));
        memory
    }

    pub fn forget_disk(&mut self) {
        self.known_paths.take();
        self.entries.take();
    }
}

impl SpaceSync<'_> {
    pub fn known_paths(&self) -> Option<&KnownPaths> {
        self.local.known_paths.get_or_init(|| records::known_paths(self.layout.store).ok()).as_ref()
    }

    pub fn is_known_project(&self, path: &str) -> bool {
        self.known_paths().is_some_and(|known| known.projects.contains(path))
    }

    pub fn local_entries(&self) -> &[LocalEntry] {
        self.local.entries.get_or_init(|| self.read_local_entries())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_recorded_until_its_last_record_is_gone() {
        let mut recorded = RecordedPaths::default();
        recorded.add("Sync/a.typ");
        recorded.add("Sync/a.typ");
        recorded.remove("Sync/a.typ");
        assert!(recorded.contains("Sync/a.typ"));
        recorded.remove("Sync/a.typ");
        assert!(!recorded.contains("Sync/a.typ"));
    }
}
