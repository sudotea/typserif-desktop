use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use super::layout::is_inside;
use super::records::{self, Kind, Record};
use super::renames::{move_records, topmost};
use super::space::SpaceSync;
use crate::db::Store;
use crate::drive::workspace::workspace_path;

#[derive(Serialize, Clone)]
pub struct MissingItem {
    space: String,
    kind: &'static str,
    cloud_id: String,
    path: String,
    items: usize,
    candidates: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Renamed,
    Trash,
    Restore,
}

#[derive(Deserialize)]
pub struct MissingAnswer {
    space: String,
    kind: String,
    cloud_id: String,
    action: Action,
    new_path: Option<String>,
}

impl SpaceSync<'_> {
    pub fn waits_for_answer(&self, kind: Kind, path: &str) -> bool {
        let may_be_renamed = match kind {
            Kind::Folder => self.missing_kinds.contains(&Kind::Folder) || self.missing_kinds.contains(&Kind::Project),
            _ => self.missing_kinds.contains(&kind),
        };
        may_be_renamed && self.is_new(path)
    }

    pub fn collect_missing(&mut self) {
        if !self.writable || self.shared {
            return;
        }
        let missing: Vec<Record> = self.records.iter().filter(|record| self.is_unexplained(record)).cloned().collect();
        let items: Vec<Record> = missing.iter().filter(|record| record.kind != Kind::Folder).cloned().collect();
        let count_inside = |path: &str| items.iter().filter(|item| is_inside(&item.path, path)).count();
        let questions = topmost(missing.into_iter().filter(|record| count_inside(&record.path) > 0).collect());
        if questions.is_empty() {
            return;
        }

        self.missing_kinds = questions.iter().chain(&items).map(|record| record.kind).collect();
        let entries = self.new_entries();
        for record in questions {
            let mut candidates = self.matching_paths(&record, &entries);
            for entry in entries.iter().filter(|entry| entry.kind == record.kind) {
                if !candidates.contains(&entry.path) {
                    candidates.push(entry.path.clone());
                }
            }
            self.report.missing.push(MissingItem {
                space: self.key.clone(),
                kind: record.kind.as_str(),
                items: count_inside(&record.path),
                cloud_id: record.cloud_id,
                path: record.path,
                candidates,
            });
        }
    }
}

fn check_new_path(app: &AppHandle, store: &Store, known: &[Record], record: &Record, new_path: &str) -> Result<(), String> {
    if !workspace_path(app, store, new_path)?.exists() {
        return Err(format!("'{new_path}' is no longer there"));
    }
    for moved in known.iter().filter(|moved| is_inside(&moved.path, &record.path)) {
        let target = format!("{new_path}{}", &moved.path[record.path.len()..]);
        if known.iter().any(|other| other.path == target) || store.linked_to_any_account(&target)? {
            return Err(format!("'{target}' is already in sync with another item"));
        }
    }
    Ok(())
}

fn apply_answer(app: &AppHandle, store: &Store, asked: &[MissingItem], answer: &MissingAnswer) -> Result<(), String> {
    let known = records::load(store, &answer.space)?;
    let kind = Kind::parse(&answer.kind);
    let Some(record) = known.iter().find(|record| Some(record.kind) == kind && record.cloud_id == answer.cloud_id) else {
        return Ok(());
    };
    if workspace_path(app, store, &record.path)?.exists() {
        return Ok(());
    }
    match answer.action {
        Action::Trash => records::request_delete(store, &record.path, true),
        Action::Restore => {
            store.forget_tracked_paths(&record.path)?;
            records::forget_inside(store, &record.path)
        }
        Action::Renamed => {
            let new_path = answer.new_path.as_deref().ok_or("Choose the renamed file")?;
            let offered = asked.iter().any(|item| item.cloud_id == answer.cloud_id && item.candidates.iter().any(|path| path == new_path));
            if !offered {
                return Err(format!("'{new_path}' cannot be used for this item"));
            }
            check_new_path(app, store, &known, record, new_path)?;
            move_records(store, &record.path, new_path)
        }
    }
}

pub fn apply_answers(app: &AppHandle, store: &Store, asked: &[MissingItem], answers: &[MissingAnswer]) -> Result<(), String> {
    for answer in answers {
        apply_answer(app, store, asked, answer)?;
    }
    Ok(())
}
