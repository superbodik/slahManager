use std::path::Path;

use winreg::RegKey;

use super::InstallTargets;

const PUBLISHER: &str = "slahManager";
const ABOUT: &str = "https://slahmanager.pp.ua";

pub fn register(targets: &InstallTargets, version: &str) -> Result<(), String> {
    let executable = targets.executable();
    let (key, _) = RegKey::predef(targets.registry_root).create_subkey(targets.registry_key).map_err(text)?;
    let size = std::fs::metadata(&executable).map(|data| (data.len() / 1024) as u32).unwrap_or(0);
    key.set_value("DisplayName", &"slahManager").map_err(text)?;
    key.set_value("DisplayVersion", &version).map_err(text)?;
    key.set_value("Publisher", &PUBLISHER).map_err(text)?;
    key.set_value("URLInfoAbout", &ABOUT).map_err(text)?;
    key.set_value("InstallLocation", &targets.folder.to_string_lossy().as_ref()).map_err(text)?;
    key.set_value("DisplayIcon", &executable.to_string_lossy().as_ref()).map_err(text)?;
    key.set_value("UninstallString", &uninstall_command(&executable)).map_err(text)?;
    key.set_value("NoModify", &1u32).map_err(text)?;
    key.set_value("NoRepair", &1u32).map_err(text)?;
    key.set_value("EstimatedSize", &size).map_err(text)?;
    Ok(())
}

pub fn remove(targets: &InstallTargets) {
    let _ = RegKey::predef(targets.registry_root).delete_subkey_all(targets.registry_key);
}

pub fn installed_version() -> Option<String> {
    let targets = InstallTargets::current();
    let key = RegKey::predef(targets.registry_root).open_subkey(targets.registry_key).ok()?;
    targets.executable().exists().then(|| key.get_value::<String, _>("DisplayVersion").ok()).flatten()
}

pub fn refresh_version(version: &str) {
    let targets = InstallTargets::current();
    let running_installed = std::env::current_exe().is_ok_and(|current| current == targets.executable());
    if running_installed && installed_version().is_some_and(|installed| installed != version) {
        let _ = register(&targets, version);
    }
}

fn uninstall_command(executable: &Path) -> String {
    format!("\"{}\" --uninstall", executable.to_string_lossy())
}

fn text(error: std::io::Error) -> String {
    error.to_string()
}
