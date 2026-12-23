use std::io::Read;

use super::http::{agent, describe, endpoint};
use crate::drive::workspace::content_hash;

const MAX_FILE_BYTES: u64 = 200 * 1024 * 1024;

pub enum DocumentFile {
    Found(Vec<u8>),
    Unchanged,
    Missing,
    Unsupported,
}

fn matches_version(data: &[u8], version: Option<&str>) -> bool {
    version == Some(format!("\"{}\"", content_hash(data)).as_str())
}

pub fn pull_document_file(
    server_url: &str,
    token: &str,
    document_id: &str,
    name: &str,
    known_hash: Option<&str>,
) -> Result<DocumentFile, String> {
    let mut request = agent()
        .get(&endpoint(server_url, &format!("/documents/{}/file", document_id)))
        .query("name", name)
        .set("Authorization", &format!("Bearer {}", token));
    if let Some(hash) = known_hash {
        request = request.set("If-None-Match", &format!("\"{}\"", hash));
    }

    let response = match request.call() {
        Ok(response) if response.status() == 304 => return Ok(DocumentFile::Unchanged),
        Ok(response) => response,
        Err(ureq::Error::Status(403 | 404, _)) => return Ok(DocumentFile::Missing),
        Err(error) => return Err(describe(error)),
    };
    let version = response.header("ETag").map(str::to_string);
    let mut data = Vec::new();
    response
        .into_reader()
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|error| error.to_string())?;
    if data.len() as u64 > MAX_FILE_BYTES {
        return Ok(DocumentFile::Missing);
    }
    if !matches_version(&data, version.as_deref()) {
        return Ok(DocumentFile::Unsupported);
    }
    Ok(DocumentFile::Found(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_from_servers_without_the_route_are_refused() {
        let page = b"<!doctype html>";
        assert!(matches_version(page, Some(&format!("\"{}\"", content_hash(page)))));
        for version in [None, Some("\"18a2b-bf6\""), Some("W/\"18a2b-bf6\"")] {
            assert!(!matches_version(page, version));
        }
    }
}
