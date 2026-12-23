use serde::Deserialize;
use serde_json::{json, Value};

use super::records::Kind;
use crate::cloud::sync::{self, CloudFolder, ListedItem, SyncList};
use crate::drive::drawing_images::{embedded_images, with_images, without_images};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

#[derive(Clone)]
pub struct CloudItem {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub updated_at: String,
}

pub struct Snapshot {
    pub folders: Vec<CloudFolder>,
    pub items: Vec<CloudItem>,
    pub drawings_error: Option<String>,
}

impl From<SyncList> for Snapshot {
    fn from(list: SyncList) -> Self {
        let of_kind = |kind: Kind, items: Vec<ListedItem>| {
            items.into_iter().map(move |item| CloudItem { kind, id: item.id, name: item.name, folder_id: item.folder_id, updated_at: item.updated_at })
        };
        let items = of_kind(Kind::Document, list.documents)
            .chain(of_kind(Kind::Project, list.projects))
            .chain(of_kind(Kind::Drawing, list.drawings))
            .collect();
        Snapshot { folders: list.folders, items, drawings_error: None }
    }
}

impl Snapshot {
    pub fn find(&self, kind: Kind, id: &str) -> Option<&CloudItem> {
        self.items.iter().find(|item| item.kind == kind && item.id == id)
    }

    pub fn is_complete_for(&self, kind: Kind) -> bool {
        kind != Kind::Drawing || self.drawings_error.is_none()
    }

    fn add_drawings(&mut self, listed: Result<Vec<DrawingSummary>, String>) {
        match listed {
            Ok(drawings) => self.items.extend(drawings.into_iter().map(|drawing| CloudItem {
                kind: Kind::Drawing,
                id: drawing.id,
                name: drawing.title,
                folder_id: drawing.folder_id,
                updated_at: drawing.updated_at,
            })),
            Err(error) => self.drawings_error = Some(error),
        }
    }

    pub fn remove(&mut self, kind: Kind, id: &str) {
        match kind {
            Kind::Folder => self.folders.retain(|folder| folder.id != id),
            _ => self.items.retain(|item| !(item.kind == kind && item.id == id)),
        }
    }

    pub fn folder(&self, id: &str) -> Option<&CloudFolder> {
        self.folders.iter().find(|folder| folder.id == id)
    }
}

#[derive(Deserialize)]
struct DrawingSummary {
    id: String,
    title: String,
    folder_id: Option<String>,
    updated_at: String,
}

pub struct Connection<'a> {
    pub server_url: &'a str,
    pub token: &'a str,
}

impl Connection<'_> {
    fn request(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        crate::cloud::requests::request(self.server_url, self.token, method, path, body)
    }

    fn drawings(&self, query: &str) -> Result<Vec<DrawingSummary>, String> {
        serde_json::from_value(self.request("GET", &format!("/drawings{query}"), None)?).map_err(|e| e.to_string())
    }

    pub fn listed_snapshot(&self, shared: bool) -> Result<Snapshot, String> {
        sync::sync_list(self.server_url, self.token, shared).map(Snapshot::from)
    }

    pub fn owned_snapshot(&self) -> Result<Snapshot, String> {
        let folders = sync::list_folders(self.server_url, self.token)?;
        let folder_ids: Vec<Option<String>> = std::iter::once(None).chain(folders.iter().map(|folder| Some(folder.id.clone()))).collect();
        let mut snapshot = Snapshot { folders, items: Vec::new(), drawings_error: None };
        for folder_id in &folder_ids {
            for document in sync::list_documents(self.server_url, self.token, folder_id.as_deref())? {
                if document.role == "owner" {
                    snapshot.items.push(CloudItem { kind: Kind::Document, id: document.id, name: document.title, folder_id: document.folder_id, updated_at: document.updated_at });
                }
            }
            if snapshot.drawings_error.is_none() {
                let query = folder_id.as_ref().map(|id| format!("?folder_id={id}")).unwrap_or_default();
                snapshot.add_drawings(self.drawings(&query));
            }
        }
        for project in sync::list_cloud_projects(self.server_url, self.token)? {
            if project.role == "owner" {
                snapshot.items.push(CloudItem { kind: Kind::Project, id: project.id, name: project.name, folder_id: project.folder_id, updated_at: project.updated_at });
            }
        }
        Ok(snapshot)
    }

    pub fn shared_snapshot(&self) -> Result<Snapshot, String> {
        let shared = sync::list_shared(self.server_url, self.token)?;
        let mut items: Vec<CloudItem> = shared
            .documents
            .into_iter()
            .map(|document| CloudItem { kind: Kind::Document, id: document.id, name: document.title, folder_id: None, updated_at: document.updated_at })
            .collect();
        items.extend(
            shared
                .projects
                .into_iter()
                .map(|project| CloudItem { kind: Kind::Project, id: project.id, name: project.name, folder_id: None, updated_at: project.updated_at }),
        );
        let mut snapshot = Snapshot { folders: Vec::new(), items, drawings_error: None };
        let drawings = self.drawings("?shared=true");
        snapshot.add_drawings(drawings.map(|drawings| drawings.into_iter().map(|drawing| DrawingSummary { folder_id: None, ..drawing }).collect()));
        Ok(snapshot)
    }

    pub fn relocate(&self, kind: Kind, id: &str, folder_id: Option<&str>, name: &str) -> Result<(), String> {
        match kind {
            Kind::Folder => {
                sync::rename_folder(self.server_url, self.token, id, name)?;
                sync::move_folder(self.server_url, self.token, id, folder_id).map(|_| ())
            }
            Kind::Project => sync::relocate_cloud_project(self.server_url, self.token, id, folder_id, name),
            Kind::Document | Kind::Drawing => sync::relocate_document(self.server_url, self.token, id, folder_id, name),
        }
    }

    pub fn delete(&self, kind: Kind, id: &str) -> Result<(), String> {
        match kind {
            Kind::Folder => sync::delete_folder(self.server_url, self.token, id),
            Kind::Project => sync::delete_cloud_project(self.server_url, self.token, id),
            Kind::Document | Kind::Drawing => sync::delete_document(self.server_url, self.token, id),
        }
    }

    pub fn drawing_scene(&self, id: &str) -> Result<String, String> {
        let scene = self.request("GET", &format!("/drawings/{id}/scene"), None)?;
        Ok(match scene {
            Value::String(text) => text,
            other => serde_json::to_string_pretty(&other).map_err(|e| e.to_string())?,
        })
    }

    pub fn drawing_file(&self, id: &str) -> Result<String, String> {
        let scene = self.drawing_scene(id)?;
        let images = self.request("GET", &format!("/drawings/{id}/export"), None).unwrap_or(Value::Null);
        let svg = images.get("svg").and_then(Value::as_str);
        let png = images.get("png").and_then(Value::as_str).and_then(|encoded| BASE64.decode(encoded).ok());
        Ok(with_images(&scene, svg, png.as_deref()))
    }

    pub fn put_drawing_scene(&self, id: &str, scene: String) -> Result<(), String> {
        let images = embedded_images(scene.as_bytes());
        self.request("PUT", &format!("/drawings/{id}/scene"), Some(json!({ "scene": without_images(&scene) })))?;
        if let Some(svg) = images.svg.and_then(|svg| String::from_utf8(svg).ok()) {
            let png = images.png.map(|png| BASE64.encode(png));
            self.request("PUT", &format!("/drawings/{id}/export"), Some(json!({ "svg": svg, "png": png })))?;
        }
        Ok(())
    }

    pub fn create_drawing(&self, title: &str, folder_id: Option<&str>) -> Result<String, String> {
        sync::create_document(self.server_url, self.token, title, "", folder_id, "drawing").map(|document| document.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        Snapshot { folders: Vec::new(), items: Vec::new(), drawings_error: None }
    }

    #[test]
    fn a_failed_drawings_request_is_not_an_empty_list() {
        let mut failed = snapshot();
        failed.add_drawings(Err("timed out".to_string()));
        assert!(!failed.is_complete_for(Kind::Drawing));
        assert!(failed.is_complete_for(Kind::Document));
    }

    #[test]
    fn one_list_holds_every_kind_of_item() {
        let list: SyncList = serde_json::from_value(json!({
            "folders": [{ "id": "f", "name": "Notes", "parent_id": null }],
            "documents": [{ "id": "d", "name": "Paper", "folder_id": "f", "updated_at": "now" }],
            "projects": [{ "id": "p", "name": "Thesis", "folder_id": null, "updated_at": "now" }],
            "drawings": [{ "id": "s", "name": "Sketch", "folder_id": null, "updated_at": "now" }]
        }))
        .unwrap();
        let snapshot = Snapshot::from(list);
        assert!(snapshot.folder("f").is_some());
        assert_eq!(snapshot.find(Kind::Document, "d").unwrap().folder_id.as_deref(), Some("f"));
        assert!(snapshot.find(Kind::Project, "p").is_some() && snapshot.find(Kind::Drawing, "s").is_some());
        assert!(snapshot.is_complete_for(Kind::Drawing));
    }

    #[test]
    fn an_empty_drawings_list_is_complete() {
        let mut empty = snapshot();
        empty.add_drawings(Ok(Vec::new()));
        assert!(empty.is_complete_for(Kind::Drawing));
    }
}
