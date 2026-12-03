use std::path::Path;

use crate::powershell;

pub fn create(link: &Path, target: &Path) -> Result<(), String> {
    if let Some(folder) = link.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    let target_text = powershell::quote(&target.to_string_lossy());
    let working = target.parent().map(|folder| folder.to_string_lossy().into_owned()).unwrap_or_default();
    let script = format!(
        "$link = (New-Object -ComObject WScript.Shell).CreateShortcut({}); $link.TargetPath = {target_text}; $link.WorkingDirectory = {}; $link.IconLocation = {target_text} + ',0'; $link.Save()",
        powershell::quote(&link.to_string_lossy()),
        powershell::quote(&working),
    );
    powershell::run(&script).map(|_| ())
}
