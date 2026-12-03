use std::path::PathBuf;

use slah_core::log;

use super::{InstallTargets, registration, shortcuts};
use crate::startup;

pub fn install(version: &str, desktop: bool, start_with_windows: bool) -> Result<PathBuf, String> {
    let targets = InstallTargets::current();
    let source = std::env::current_exe().map_err(|error| error.to_string())?;
    let destination = targets.executable();
    std::fs::create_dir_all(&targets.folder).map_err(|error| format!("Could not create {}: {error}", targets.folder.display()))?;

    if source != destination {
        if destination.exists() {
            let old = destination.with_extension("exe.old");
            let _ = std::fs::remove_file(&old);
            std::fs::rename(&destination, &old).map_err(|error| format!("Could not replace the installed app: {error}"))?;
        }
        std::fs::copy(&source, &destination).map_err(|error| format!("Could not copy the app: {error}"))?;
    }

    let [start_menu, on_desktop] = targets.shortcuts();
    shortcuts::create(&start_menu, &destination)?;
    if desktop {
        shortcuts::create(&on_desktop, &destination)?;
    } else {
        let _ = std::fs::remove_file(&on_desktop);
    }
    registration::register(&targets, version)?;

    if start_with_windows && !targets.test {
        startup::register(&destination)?;
    }

    log::info(&format!("Installed {version} to {}", targets.folder.display()));
    Ok(destination)
}
