use super::layout::{is_inside, safe_name};
use super::records::{Kind, Record};
use super::space::SpaceSync;
use crate::cloud::sync;
use crate::drive::shortcuts::SHORTCUT_PREFIX;
use crate::join_path;

impl SpaceSync<'_> {
    pub fn is_extra_root(&self, path: &str) -> bool {
        self.extras.iter().any(|extra| extra.path == path)
    }

    pub fn is_in_extra(&self, path: &str) -> bool {
        self.extras.iter().any(|extra| is_inside(path, &extra.path))
    }

    pub fn root_of(&self, path: &str) -> String {
        self.extras.iter().find(|extra| is_inside(path, &extra.path)).map(|extra| extra.path.clone()).unwrap_or_else(|| self.root.clone())
    }

    pub fn with_real_locations(&self, text: String) -> String {
        self.extras
            .iter()
            .filter(|extra| extra.path.starts_with(SHORTCUT_PREFIX))
            .fold(text, |text, extra| text.replace(&extra.path, &extra.location))
    }

    pub fn connect_extra_folders(&mut self) {
        for extra in self.extras.clone() {
            if let Err(error) = self.connect_extra_folder(&extra.path) {
                self.problem(&extra.path, error);
            }
        }
    }

    pub fn connect_extra_folder(&mut self, path: &str) -> Result<String, String> {
        if let Some(record) = self.records.iter().find(|record| record.kind == Kind::Folder && record.path == path) {
            return Ok(record.cloud_id.clone());
        }
        let name = self.extras.iter().find(|extra| extra.path == path).map(|extra| extra.name.clone()).ok_or("This folder is not kept in sync")?;
        let existing = self.snapshot.folders.iter().find(|folder| folder.parent_id.is_none() && safe_name(&folder.name) == name).cloned();
        let folder = match existing {
            Some(folder) => {
                self.take_over_folder(&folder.id, &name, path)?;
                folder
            }
            None => {
                let created = sync::create_folder(self.cloud.server_url, self.cloud.token, &name, None)?;
                self.report.folders_created += 1;
                self.snapshot.folders.push(created.clone());
                created
            }
        };
        self.remember(Record::new(Kind::Folder, &folder.id, path, &folder.name, None));
        Ok(folder.id)
    }

    fn take_over_folder(&mut self, cloud_id: &str, name: &str, path: &str) -> Result<(), String> {
        let recorded = self.records.iter().find(|record| record.kind == Kind::Folder && record.cloud_id == cloud_id).map(|record| record.path.clone());
        let Some(known_path) = recorded else { return Ok(()) };
        if self.layout.exists(&known_path) {
            return Err(format!("Your drive already has a folder named '{name}'. Rename one of them"));
        }
        if self.move_record(&known_path, path) {
            Ok(())
        } else {
            Err(format!("The folder '{name}' in your drive could not be connected"))
        }
    }

    pub fn holds_extra_folder(&self, cloud_id: &str) -> bool {
        self.records.iter().filter(|record| record.kind == Kind::Folder && self.is_extra_root(&record.path)).any(|record| {
            let mut current = self.snapshot.folder(&record.cloud_id);
            for _ in 0..=self.snapshot.folders.len() {
                let Some(folder) = current else { return false };
                if folder.id == cloud_id {
                    return true;
                }
                current = folder.parent_id.as_deref().and_then(|parent| self.snapshot.folder(parent));
            }
            false
        })
    }

    pub fn holds_items_on_disk(&self, folder: &str) -> bool {
        let Ok(full) = self.layout.full(folder) else { return false };
        let Ok(children) = std::fs::read_dir(full) else { return false };
        children.filter_map(|child| child.ok()).any(|child| {
            let name = child.file_name().to_string_lossy().to_string();
            if self.is_skipped(folder, &name) {
                return false;
            }
            let path = join_path(folder, &name);
            match self.local_kind(&path, &child.path()) {
                Some(Kind::Folder) => self.holds_items_on_disk(&path),
                Some(_) => true,
                None => false,
            }
        })
    }
}
