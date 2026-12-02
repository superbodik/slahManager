use std::path::PathBuf;

pub const DATA_OVERRIDE_VARIABLE: &str = "SLAHMANAGER_DATA";

pub fn data_root() -> PathBuf {
    match std::env::var_os(DATA_OVERRIDE_VARIABLE) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => {
            let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
            base.join("slahManager")
        }
    }
}

pub fn settings_file() -> PathBuf {
    data_root().join("settings.json")
}

pub fn logs_folder() -> PathBuf {
    data_root().join("logs")
}

pub fn backups_folder() -> PathBuf {
    data_root().join("backups")
}

pub fn updates_folder() -> PathBuf {
    data_root().join("updates")
}
