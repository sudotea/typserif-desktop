use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use walkdir::WalkDir;

use super::file_listing::is_hidden;

#[derive(Clone, Copy, PartialEq)]
struct Folder {
    created: Option<SystemTime>,
}

struct Known {
    folder: Folder,
    changes: u64,
    newest: Option<Option<DateTime<Utc>>>,
}

#[derive(Default)]
struct KnownChanges(HashMap<PathBuf, Known>);

impl KnownChanges {
    fn newest(&self, directory: &Path, folder: Folder) -> Option<Option<DateTime<Utc>>> {
        self.0.get(directory).filter(|known| known.folder == folder)?.newest
    }

    fn is_watched(&self, directory: &Path, folder: Folder) -> bool {
        self.0.get(directory).is_some_and(|known| known.folder == folder)
    }

    fn start(&mut self, directory: &Path, folder: Folder) {
        self.0.insert(directory.to_path_buf(), Known { folder, changes: 0, newest: None });
    }

    fn changes(&self, directory: &Path) -> Option<u64> {
        self.0.get(directory).map(|known| known.changes)
    }

    fn remember(&mut self, directory: &Path, changes_before: u64, newest: Option<DateTime<Utc>>) {
        if let Some(known) = self.0.get_mut(directory).filter(|known| known.changes == changes_before) {
            known.newest = Some(newest);
        }
    }

    fn changed(&mut self, path: &Path) {
        self.0.retain(|directory, _| directory != path);
        for (_, known) in self.0.iter_mut().filter(|(directory, _)| path.starts_with(directory)) {
            known.changes += 1;
            known.newest = None;
        }
    }

    fn forget_all(&mut self) {
        self.0.clear();
    }
}

fn known_changes() -> std::sync::MutexGuard<'static, KnownChanges> {
    static KNOWN: OnceLock<Mutex<KnownChanges>> = OnceLock::new();
    KNOWN.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

fn receive(event: notify::Result<Event>) {
    let mut known = known_changes();
    match event {
        Ok(event) if event.need_rescan() => known.forget_all(),
        Ok(event) if matches!(event.kind, EventKind::Access(_)) => {}
        Ok(event) => event.paths.iter().for_each(|path| known.changed(path)),
        Err(_) => known.forget_all(),
    }
}

fn watch(directory: &Path) -> bool {
    static WATCHER: OnceLock<Option<Mutex<RecommendedWatcher>>> = OnceLock::new();
    let watcher = WATCHER.get_or_init(|| notify::recommended_watcher(receive).ok().map(Mutex::new));
    let Some(watcher) = watcher else { return false };
    let mut watcher = watcher.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = watcher.unwatch(directory);
    watcher.watch(directory, RecursiveMode::Recursive).is_ok()
}

fn walk(directory: &Path) -> Option<DateTime<Utc>> {
    WalkDir::new(directory)
        .into_iter()
        .filter_entry(|entry| !is_hidden(entry))
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .max()
        .map(DateTime::from)
}

pub fn newest_change(directory: &Path) -> Option<DateTime<Utc>> {
    let Ok(directory) = std::fs::canonicalize(directory) else { return walk(directory) };
    let folder = Folder { created: std::fs::metadata(&directory).ok().and_then(|metadata| metadata.created().ok()) };
    if let Some(newest) = known_changes().newest(&directory, folder) {
        return newest;
    }
    let is_watched = known_changes().is_watched(&directory, folder);
    if !is_watched {
        if folder.created.is_none() || !watch(&directory) {
            return walk(&directory);
        }
        known_changes().start(&directory, folder);
    }
    let changes_before = known_changes().changes(&directory);
    let newest = walk(&directory);
    if let Some(changes_before) = changes_before {
        known_changes().remember(&directory, changes_before, newest);
    }
    newest
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: Folder = Folder { created: Some(SystemTime::UNIX_EPOCH) };

    fn known(directory: &Path, newest: DateTime<Utc>) -> KnownChanges {
        let mut known = KnownChanges::default();
        known.start(directory, FOLDER);
        known.remember(directory, 0, Some(newest));
        known
    }

    #[test]
    fn a_change_inside_the_project_is_noticed() {
        let project = Path::new("/work/thesis");
        let now = Utc::now();
        let mut changes = known(project, now);
        changes.changed(Path::new("/work/other/main.typ"));
        assert_eq!(changes.newest(project, FOLDER), Some(Some(now)));
        changes.changed(Path::new("/work/thesis/chapters/one.typ"));
        assert_eq!(changes.newest(project, FOLDER), None);
        assert!(changes.is_watched(project, FOLDER));
    }

    #[test]
    fn a_change_during_the_walk_is_not_missed() {
        let project = Path::new("/work/thesis");
        let mut changes = KnownChanges::default();
        changes.start(project, FOLDER);
        changes.changed(Path::new("/work/thesis/main.typ"));
        changes.remember(project, 0, Some(Utc::now()));
        assert_eq!(changes.newest(project, FOLDER), None);
    }

    #[test]
    fn a_replaced_project_folder_is_read_again() {
        let project = Path::new("/work/thesis");
        let mut changes = known(project, Utc::now());
        assert_eq!(changes.newest(project, Folder { created: None }), None);
        changes.changed(project);
        assert!(!changes.is_watched(project, FOLDER));
    }
}
