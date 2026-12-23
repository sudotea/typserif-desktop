use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use tauri::AppHandle;
use typst::foundations::{Bytes, Dict, Str, Value};

use super::drawing_images::drawing_svg;
use super::drawings::DRAWING_EXTENSION;
use super::workspace::{load_settings, workspace_root, Target};
use crate::cloud::mirror::extra_folders::{self, ExtraFolder};
use crate::cloud::mirror::layout::{safe_name, SHARED_FOLDER, TEAMS_FOLDER};
use crate::db::Store;

const INPUT_FOLDER: &str = ".typserif-drawings/";
const VALUES_FOLDER: &str = ".typserif-values/";
const LOOKED_UP_FILE: &str = ".typserif-drawings.list";
const LOOKED_UP_INPUT: &str = "typserif/drawings";
const INPUT_SUFFIX: &str = ".drawing";
const UTILS_IMPORT: &str = "@typserif/utils";
const LITERAL_CALL: &str = "drawing(\"";

fn literal_paths(text: &str) -> Vec<&str> {
    text.match_indices(LITERAL_CALL)
        .filter_map(|(index, _)| {
            let rest = &text[index + LITERAL_CALL.len()..];
            let (path, after) = rest.split_once('"')?;
            let ends_argument = after.trim_start().starts_with([')', ',']);
            (ends_argument && !path.contains('\\') && !path.contains('\n')).then_some(path)
        })
        .collect()
}

fn input_key(path: &str) -> String {
    let name = path.strip_suffix(INPUT_SUFFIX).unwrap_or(path);
    format!("/{}{INPUT_SUFFIX}", name.trim_start_matches('/'))
}

fn requested_keys(files: &HashMap<String, Vec<u8>>) -> BTreeSet<String> {
    let sources: Vec<&str> = files
        .iter()
        .filter(|(path, _)| path.ends_with(".typ"))
        .filter_map(|(_, data)| std::str::from_utf8(data).ok())
        .collect();
    if !sources.iter().any(|text| text.contains(UTILS_IMPORT)) {
        return BTreeSet::new();
    }
    sources.iter().flat_map(|text| literal_paths(text)).map(input_key).collect()
}

fn drive_of(app: &AppHandle, store: &Store, target: &Target) -> Option<(PathBuf, Vec<ExtraFolder>)> {
    let root = workspace_root(app, store).ok()?;
    let settings = load_settings(app, store).ok()?;
    settings.sync_folders.values().find_map(|folders| {
        let mirror_root = root.join(folders.folder.as_ref()?);
        let extras = extra_folders::load(app, store, &folders.extra_folders);
        drive_base(mirror_root, target, &extras).map(|base| (base, extras))
    })
}

fn drive_base(mirror_root: PathBuf, target: &Target, extras: &[ExtraFolder]) -> Option<PathBuf> {
    if extras.iter().any(|extra| target.root.starts_with(&extra.location)) {
        return Some(mirror_root);
    }
    let inside = target.root.strip_prefix(&mirror_root).ok()?;
    let mut parts = inside.components().map(|part| part.as_os_str().to_string_lossy().to_string());
    match parts.next().as_deref() {
        Some(SHARED_FOLDER) => None,
        Some(TEAMS_FOLDER) => parts.next().map(|team| mirror_root.join(TEAMS_FOLDER).join(team)),
        _ => Some(mirror_root),
    }
}

fn drawing_in_extra_folder(extras: &[ExtraFolder], key: &str) -> Option<PathBuf> {
    let (folder, rest) = key.trim_start_matches('/').split_once('/')?;
    let extra = extras.iter().find(|extra| extra.name == safe_name(folder))?;
    Some(drawing_file(Path::new(&extra.location), rest))
}

fn drawing_file(base: &Path, key: &str) -> PathBuf {
    let name = key.trim_start_matches('/').strip_suffix(INPUT_SUFFIX).unwrap_or(key);
    let mut file = base.to_path_buf();
    let parts: Vec<&str> = name.split('/').filter(|part| !part.is_empty()).collect();
    for (index, part) in parts.iter().enumerate() {
        let safe = safe_name(part);
        file.push(if index + 1 == parts.len() { format!("{safe}{DRAWING_EXTENSION}") } else { safe });
    }
    file
}

pub fn add_drawing_inputs(app: &AppHandle, store: &Store, target: &Target, files: &mut HashMap<String, Vec<u8>>) {
    let keys = requested_keys(files);
    if keys.is_empty() {
        return;
    }
    let Some((base, extras)) = drive_of(app, store, target) else { return };
    let is_personal = !base.parent().is_some_and(|parent| parent.ends_with(TEAMS_FOLDER));
    for key in &keys {
        let in_extra_folder = if is_personal { drawing_in_extra_folder(&extras, key) } else { None };
        let file = in_extra_folder.unwrap_or_else(|| drawing_file(&base, key));
        let Ok(scene) = std::fs::read(&file) else { continue };
        if let Some(svg) = drawing_svg(&file.to_string_lossy(), &scene) {
            files.insert(format!("{INPUT_FOLDER}{}", key.trim_start_matches('/')), svg);
        }
    }
    let listed: Vec<&str> = keys.iter().map(String::as_str).collect();
    files.insert(LOOKED_UP_FILE.to_string(), listed.join("\n").into_bytes());
}

pub fn add_values(files: &mut HashMap<String, Vec<u8>>, values: HashMap<String, String>) {
    files.extend(values.into_iter().map(|(name, value)| (format!("{VALUES_FOLDER}{name}"), value.into_bytes())));
}

pub fn sys_inputs(files: &HashMap<String, Bytes>) -> Dict {
    let mut entries: Vec<(String, Value)> = files
        .iter()
        .filter_map(|(path, data)| {
            if path == LOOKED_UP_FILE {
                return Some((LOOKED_UP_INPUT.to_string(), Value::Bytes(data.clone())));
            }
            if let Some(name) = path.strip_prefix(VALUES_FOLDER) {
                return Some((name.to_string(), Value::Str(Str::from(&*String::from_utf8_lossy(data)))));
            }
            path.strip_prefix(INPUT_FOLDER).map(|key| (format!("/{key}"), Value::Bytes(data.clone())))
        })
        .collect();
    entries.sort_by(|first, second| first.0.cmp(&second.0));
    entries.into_iter().map(|(key, value)| (Str::from(key), value)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fixed_drawing_paths() {
        let text = "#import \"@typserif/utils:0.1.0\": drawing\n#drawing(\"School/Math\", width: 50%)\n#drawing(\"Plan\" + name)";
        assert_eq!(literal_paths(text), vec!["School/Math"]);
        assert_eq!(input_key("/School/Math.drawing"), "/School/Math.drawing");
        assert_eq!(input_key("School/Math"), "/School/Math.drawing");
    }

    #[test]
    fn values_are_text_inputs() {
        let mut files = HashMap::new();
        add_values(&mut files, HashMap::from([("name".to_string(), "Ada".to_string())]));
        let files = files.into_iter().map(|(path, data)| (path, Bytes::new(data))).collect();
        assert_eq!(sys_inputs(&files).get("name").ok(), Some(&Value::Str("Ada".into())));
    }

    #[test]
    fn drawing_paths_become_sync_folder_files() {
        let file = drawing_file(Path::new("/work/Typserif"), "/School/Math: part 1.drawing");
        assert_eq!(file, PathBuf::from("/work/Typserif/School/Math- part 1.excalidraw"));
    }
}
