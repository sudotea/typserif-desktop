use std::path::Path;

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    if path.exists() {
        if let Err(error) = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)) {
            eprintln!("Could not make {} private: {error}", path.display());
        }
    }
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) {}

pub fn make_private(folder: &Path) {
    set_mode(folder, 0o700);
}

pub fn make_database_private(database: &Path) {
    for ending in ["", "-wal", "-shm"] {
        set_mode(Path::new(&format!("{}{ending}", database.display())), 0o600);
    }
}
