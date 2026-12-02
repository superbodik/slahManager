use std::fs;
use std::path::{Path, PathBuf};

use crate::{log, paths};

const OLD_SUFFIX: &str = "old";

pub fn install(downloaded: &Path) -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let old = old_path(&current);
    let _ = fs::remove_file(&old);
    fs::rename(&current, &old).map_err(|error| format!("Could not move the running app: {error}"))?;
    if let Err(error) = fs::copy(downloaded, &current) {
        let _ = fs::rename(&old, &current);
        return Err(format!("Could not copy the update: {error}"));
    }
    log::info(&format!("Installed update from {}", downloaded.display()));
    Ok(current)
}

pub fn cleanup_previous() {
    if let Ok(current) = std::env::current_exe() {
        let _ = fs::remove_file(old_path(&current));
    }
    let Ok(entries) = fs::read_dir(paths::updates_folder()) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().contains(".exe") {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn old_path(current: &Path) -> PathBuf {
    let mut name = current.as_os_str().to_os_string();
    name.push(".");
    name.push(OLD_SUFFIX);
    PathBuf::from(name)
}
