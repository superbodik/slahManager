use std::os::windows::process::CommandExt;
use std::process::Command;

use super::InstallTargets;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn remove_folder_after_exit(targets: &InstallTargets) -> Result<(), String> {
    let folder = &targets.folder;
    let named = folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("slahManager"));
    if !named || !targets.executable().exists() {
        return Err(format!("Refusing to delete {}", folder.display()));
    }
    let command = format!("ping -n 4 127.0.0.1 >nul & rmdir /s /q \"{}\"", folder.display());
    Command::new("cmd.exe")
        .raw_arg(format!("/c {command}"))
        .current_dir(std::env::temp_dir())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
