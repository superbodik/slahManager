use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::ScheduledTaskOperation;

use crate::powershell;

const STATE: &str = "state";
const MISSING: &str = "Missing";
const DISABLED: &str = "Disabled";

pub fn is_applied(operation: &ScheduledTaskOperation) -> Result<bool, String> {
    let state = read_state(operation)?;
    Ok(state == MISSING || state == DISABLED)
}

pub fn capture(operation: &ScheduledTaskOperation) -> Result<Snapshot, String> {
    let mut snapshot = Snapshot::default();
    snapshot.set(STATE, read_state(operation)?);
    Ok(snapshot)
}

pub fn apply(operation: &ScheduledTaskOperation) -> Result<(), String> {
    if read_state(operation)? == MISSING {
        return Ok(());
    }
    powershell::run(&format!("Disable-ScheduledTask {} | Out-Null", target(operation))).map(|_| ())
}

pub fn restore(operation: &ScheduledTaskOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    let previous = snapshot.and_then(|snapshot| snapshot.get(STATE));
    if matches!(previous, Some(MISSING) | Some(DISABLED)) || read_state(operation)? == MISSING {
        return Ok(());
    }
    powershell::run(&format!("Enable-ScheduledTask {} | Out-Null", target(operation))).map(|_| ())
}

fn read_state(operation: &ScheduledTaskOperation) -> Result<String, String> {
    powershell::run(&format!(
        "$task = Get-ScheduledTask {} -ErrorAction SilentlyContinue; if ($null -eq $task) {{ '{MISSING}' }} else {{ $task.State.ToString() }}",
        target(operation)
    ))
}

fn target(operation: &ScheduledTaskOperation) -> String {
    format!("-TaskPath {} -TaskName {}", powershell::quote(&operation.path), powershell::quote(&operation.name))
}
