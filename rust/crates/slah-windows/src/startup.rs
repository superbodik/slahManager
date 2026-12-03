use slah_core::log;

use crate::powershell;

pub const TRAY_ARGUMENT: &str = "--tray";

const TASK_NAME: &str = "slahManager";

pub fn is_enabled() -> bool {
    let script = format!(
        "if (Get-ScheduledTask -TaskName {} -ErrorAction SilentlyContinue) {{ 'yes' }}",
        powershell::quote(TASK_NAME)
    );
    match powershell::run(&script) {
        Ok(output) => output == "yes",
        Err(error) => {
            log::error(&format!("Startup task check failed: {error}"));
            false
        }
    }
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let script = if enabled { register_script(&current_path()?) } else { unregister_script() };
    match powershell::run(&script) {
        Ok(_) => {
            log::info(if enabled { "Startup task registered" } else { "Startup task removed" });
            Ok(())
        }
        Err(error) => {
            log::error(&format!("Startup task change failed: {error}"));
            Err(error)
        }
    }
}

pub fn register(path: &std::path::Path) -> Result<(), String> {
    powershell::run(&register_script(path)).map(|_| ())
}

fn current_path() -> Result<std::path::PathBuf, String> {
    std::env::current_exe().map_err(|error| error.to_string())
}

fn register_script(path: &std::path::Path) -> String {
    format!(
        "$action = New-ScheduledTaskAction -Execute {path} -Argument {argument}; \
         $user = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name; \
         $trigger = New-ScheduledTaskTrigger -AtLogOn -User $user; \
         $principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Highest; \
         $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero); \
         Register-ScheduledTask -TaskName {name} -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Out-Null",
        path = powershell::quote(&path.to_string_lossy()),
        argument = powershell::quote(TRAY_ARGUMENT),
        name = powershell::quote(TASK_NAME),
    )
}

fn unregister_script() -> String {
    let name = powershell::quote(TASK_NAME);
    format!("if (Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue) {{ Unregister-ScheduledTask -TaskName {name} -Confirm:$false }}")
}
