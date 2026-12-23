use super::account_folders::OtherFolder;
use super::layout::{file_name, is_inside, local_name, parent_of};
use super::records::{self, Kind, Record};
use super::space::SpaceSync;
use crate::join_path;

fn place_in_drive(path: &str, other: &OtherFolder) -> String {
    let inside = path[other.path.len()..].trim_start_matches('/');
    if other.drive_folder.is_empty() {
        inside.to_string()
    } else {
        format!("{}/{inside}", other.drive_folder)
    }
}

impl SpaceSync<'_> {
    pub fn leave_folders_of(&mut self, others: &[OtherFolder]) {
        let misplaced: Vec<(Record, String)> = self
            .records
            .iter()
            .filter_map(|record| {
                let other = others.iter().find(|other| is_inside(&record.path, &other.path))?;
                Some((record.clone(), place_in_drive(&record.path, other)))
            })
            .collect();
        if misplaced.is_empty() {
            return;
        }
        let (mut folders, items): (Vec<_>, Vec<_>) = misplaced.into_iter().partition(|(record, _)| record.kind == Kind::Folder);
        for (record, place) in items {
            if let Err(error) = self.bring_home(&record, &place) {
                self.problem(&record.path, error);
            }
        }
        folders.sort_by_key(|(record, _)| std::cmp::Reverse(record.path.len()));
        for (record, _) in folders {
            self.forget(&record);
            self.remove_left_folder(&record.path, others);
        }
    }

    fn bring_home(&mut self, record: &Record, place: &str) -> Result<(), String> {
        let store = self.layout.store;
        if !self.layout.exists(&record.path) {
            self.forget(record);
            return Ok(());
        }
        if records::has_other_owner(store, &record.path)? {
            if store.document_link(&record.path)?.is_some() {
                records::forget_everywhere(store, &record.path)?;
                store.forget_document_link(&record.path)?;
            }
            self.forget(record);
            return Ok(());
        }
        let was_renamed = record.path != record.synced_path;
        let name = if was_renamed { file_name(&record.path) } else { local_name(record.kind, &record.name, Some(&record.path)) };
        let parent = [self.root.clone(), parent_of(place)].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("/");
        let target = self.layout.free_path(&parent, &name)?;
        self.layout.move_path(&record.path, &target)?;
        self.reload_records();
        Ok(())
    }

    fn remove_left_folder(&self, path: &str, others: &[OtherFolder]) {
        let is_sync_root = others.iter().any(|other| other.path == path);
        if is_sync_root || records::has_other_owner(self.layout.store, path).unwrap_or(true) {
            return;
        }
        if let Ok(full) = self.layout.full(path) {
            let _ = std::fs::remove_dir(full);
        }
    }

    pub fn is_only_for_other_accounts(&self, folder: &str) -> bool {
        !self.is_recorded(folder) && records::has_other_owner(self.layout.store, folder).unwrap_or(false) && !self.holds_new_items(folder)
    }

    fn holds_new_items(&self, folder: &str) -> bool {
        self.entries_inside(folder).iter().any(|entry| entry.kind != Kind::Folder && self.is_new(&entry.path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_keep_their_place_in_the_drive() {
        let main = OtherFolder { path: "Typserif".to_string(), drive_folder: String::new() };
        let extra = OtherFolder { path: "shortcut:1a".to_string(), drive_folder: "resume".to_string() };
        assert_eq!(place_in_drive("Typserif/Notes/a.typ", &main), "Notes/a.typ");
        assert_eq!(place_in_drive("shortcut:1a/cv.typ", &extra), "resume/cv.typ");
    }
}
