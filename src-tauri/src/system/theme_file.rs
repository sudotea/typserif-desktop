use std::path::Path;

const THEME_EXTENSIONS: [&str; 2] = ["yml", "yaml"];

fn is_theme_file(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()).is_some_and(|extension| THEME_EXTENSIONS.contains(&extension.to_lowercase().as_str()))
}

#[tauri::command(async)]
pub fn save_theme_file(destination: String, text: String) -> Result<(), String> {
    let path = Path::new(&destination);
    if !is_theme_file(path) {
        return Err("Save the theme as a .yml or .yaml file".to_string());
    }
    std::fs::write(path, text).map_err(|error| format!("Could not save the theme: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_yaml_files_are_themes() {
        assert!(is_theme_file(Path::new("/tmp/nord.yml")));
        assert!(is_theme_file(Path::new("/tmp/nord.YAML")));
        assert!(!is_theme_file(Path::new("/tmp/nord.sh")));
        assert!(!is_theme_file(Path::new("/tmp/nord")));
    }
}
