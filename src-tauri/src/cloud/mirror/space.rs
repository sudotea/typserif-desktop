use serde::Serialize;

use super::cloud::{Connection, Snapshot};
use super::account_folders::OtherFolder;
use super::extra_folders::ExtraFolder;
use super::layout::{Layout, DRAWING_EXTENSION};
use super::missing::MissingItem;
use super::records::{self, Kind, Record};

#[derive(Serialize, Default, Clone)]
pub struct MirrorReport {
    pub downloaded: usize,
    pub uploaded: usize,
    pub renamed: usize,
    pub trashed_here: usize,
    pub trashed_in_cloud: usize,
    pub folders_created: usize,
    pub waiting: usize,
    pub missing: Vec<MissingItem>,
    pub problems: Vec<String>,
}

impl MirrorReport {
    pub fn add(&mut self, other: MirrorReport) {
        self.downloaded += other.downloaded;
        self.uploaded += other.uploaded;
        self.renamed += other.renamed;
        self.trashed_here += other.trashed_here;
        self.trashed_in_cloud += other.trashed_in_cloud;
        self.folders_created += other.folders_created;
        self.waiting += other.waiting;
        self.missing.extend(other.missing);
        self.problems.extend(other.problems);
    }
}

#[derive(Clone, Copy)]
pub struct Features {
    pub renames: bool,
    pub drawings: bool,
}

pub struct SpaceSync<'a> {
    pub layout: Layout<'a>,
    pub cloud: &'a Connection<'a>,
    pub key: String,
    pub root: String,
    pub extras: Vec<ExtraFolder>,
    pub writable: bool,
    pub shared: bool,
    pub features: Features,
    pub snapshot: Snapshot,
    pub records: Vec<Record>,
    pub missing_kinds: Vec<Kind>,
    pub report: MirrorReport,
}

impl SpaceSync<'_> {
    pub fn problem(&mut self, context: &str, error: String) {
        let problem = self.with_real_locations(format!("{context}: {error}"));
        if !self.report.problems.contains(&problem) {
            self.report.problems.push(problem);
        }
    }

    pub fn remember(&mut self, record: Record) {
        if self.records.contains(&record) {
            return;
        }
        if let Err(error) = records::save(self.layout.store, &self.key, &record) {
            self.problem(&record.path, error);
        }
        self.records.retain(|existing| !(existing.kind == record.kind && existing.cloud_id == record.cloud_id));
        self.records.push(record);
    }

    pub fn forget(&mut self, record: &Record) {
        if let Err(error) = records::forget(self.layout.store, &self.key, record) {
            self.problem(&record.path, error);
        }
        self.records.retain(|existing| !(existing.kind == record.kind && existing.cloud_id == record.cloud_id));
    }

    pub fn reload_records(&mut self) {
        match records::load(self.layout.store, &self.key) {
            Ok(loaded) => self.records = loaded,
            Err(error) => self.problem("mirror records", error),
        }
    }

    pub fn is_recorded(&self, path: &str) -> bool {
        self.records.iter().any(|record| record.path == path)
    }

    pub fn is_new(&self, path: &str) -> bool {
        let store = self.layout.store;
        let is_drawing = path.to_lowercase().ends_with(DRAWING_EXTENSION);
        !self.is_recorded(path)
            && !store.linked_to_any_account(path).unwrap_or(true)
            && !(is_drawing && records::has_other_owner(store, path).unwrap_or(true))
    }

    pub fn in_cloud(&self, record: &Record) -> bool {
        match record.kind {
            Kind::Folder => self.snapshot.folder(&record.cloud_id).is_some(),
            _ => self.snapshot.find(record.kind, &record.cloud_id).is_some(),
        }
    }

    pub fn is_unexplained(&self, record: &Record) -> bool {
        !record.delete_requested && self.in_cloud(record) && !self.layout.exists(&record.path)
    }

    pub fn run(mut self, others: &[OtherFolder]) -> MirrorReport {
        self.reload_records();
        self.leave_folders_of(others);
        if let Some(error) = self.snapshot.drawings_error.clone().filter(|_| self.features.drawings) {
            self.problem("Drawings were not synced", error);
        }
        self.connect_extra_folders();
        self.follow_renames();
        self.reconcile();
        self.collect_missing();
        self.discover();
        self.report
    }
}
