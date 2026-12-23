use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

use super::http::{agent, describe, endpoint};

#[derive(Deserialize, Serialize, Clone)]
pub struct CloudFile {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub folder_id: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct CloudFileContent {
    pub name: String,
    #[serde(default)]
    pub mime_type: String,
    pub content: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Deserialize)]
struct ReplacedFile {
    updated_at: Option<String>,
}

pub fn list_account_files(
    server_url: &str,
    token: &str,
    folder_id: Option<&str>,
) -> Result<Vec<CloudFile>, String> {
    let mut request = agent()
        .get(&endpoint(server_url, "/files"))
        .set("Authorization", &format!("Bearer {}", token));

    if let Some(folder) = folder_id {
        request = request.query("folder_id", folder);
    }

    request
        .call()
        .map_err(describe)?
        .into_json::<Vec<CloudFile>>()
        .map_err(|e| e.to_string())
}

pub fn upload_account_file(
    server_url: &str,
    token: &str,
    name: &str,
    mime_type: &str,
    data: &[u8],
    folder_id: Option<&str>,
) -> Result<CloudFile, String> {
    agent()
        .post(&endpoint(server_url, "/files"))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({
            "name": name,
            "mime_type": mime_type,
            "encoding": "base64",
            "content": BASE64.encode(data),
            "folder_id": folder_id,
        }))
        .map_err(describe)?
        .into_json::<CloudFile>()
        .map_err(|e| e.to_string())
}

pub fn pull_account_file(
    server_url: &str,
    token: &str,
    file_id: &str,
) -> Result<CloudFileContent, String> {
    agent()
        .get(&endpoint(server_url, &format!("/files/{}", file_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<CloudFileContent>()
        .map_err(|e| e.to_string())
}

pub fn replace_account_file(server_url: &str, token: &str, file_id: &str, content: &str, base: &str) -> Result<Option<String>, String> {
    let response = agent()
        .put(&endpoint(server_url, &format!("/files/{}/data", file_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "content": content, "base": base }));
    match response {
        Ok(saved) => {
            let file = saved.into_json::<ReplacedFile>().map_err(|error| error.to_string())?;
            Ok(Some(file.updated_at.unwrap_or_default()))
        }
        Err(ureq::Error::Status(409, _)) => Ok(None),
        Err(error) => Err(describe(error)),
    }
}

pub fn delete_account_file(server_url: &str, token: &str, file_id: &str) -> Result<(), String> {
    agent()
        .delete(&endpoint(server_url, &format!("/files/{}", file_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?;
    Ok(())
}

pub fn rename_account_file(
    server_url: &str,
    token: &str,
    file_id: &str,
    name: &str,
) -> Result<CloudFile, String> {
    agent()
        .patch(&endpoint(server_url, &format!("/files/{}", file_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "name": name }))
        .map_err(describe)?
        .into_json::<CloudFile>()
        .map_err(|e| e.to_string())
}

pub fn move_account_file(
    server_url: &str,
    token: &str,
    file_id: &str,
    folder_id: Option<&str>,
) -> Result<CloudFile, String> {
    agent()
        .patch(&endpoint(server_url, &format!("/files/{}/move", file_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "folder_id": folder_id }))
        .map_err(describe)?
        .into_json::<CloudFile>()
        .map_err(|e| e.to_string())
}
