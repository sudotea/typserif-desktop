use serde::Deserialize;

use super::folders::CloudFolder;
use super::http::{agent, describe, endpoint};

#[derive(Deserialize)]
pub struct ListedItem {
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct SyncList {
    pub folders: Vec<CloudFolder>,
    pub documents: Vec<ListedItem>,
    pub projects: Vec<ListedItem>,
    pub drawings: Vec<ListedItem>,
}

pub fn sync_list(server_url: &str, token: &str, shared: bool) -> Result<SyncList, String> {
    agent()
        .get(&endpoint(server_url, "/sync-list"))
        .query("shared", if shared { "true" } else { "false" })
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(describe)?
        .into_json()
        .map_err(|error| error.to_string())
}
