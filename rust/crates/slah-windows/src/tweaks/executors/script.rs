use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::ScriptOperation;

use crate::powershell;

const STATE: &str = "state";

pub fn is_applied(operation: &ScriptOperation) -> Result<bool, String> {
    let output = run(operation, &operation.check, None)?;
    Ok(output.lines().map(str::trim).filter(|line| !line.is_empty()).last().is_some_and(|line| line.eq_ignore_ascii_case("True")))
}

pub fn capture(operation: &ScriptOperation) -> Result<Snapshot, String> {
    let mut snapshot = Snapshot::default();
    snapshot.set(STATE, run(operation, &operation.capture, None)?.trim().to_string());
    Ok(snapshot)
}

pub fn apply(operation: &ScriptOperation) -> Result<(), String> {
    run(operation, &operation.apply, None).map(|_| ())
}

pub fn restore(operation: &ScriptOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    run(operation, &operation.restore, snapshot.and_then(|snapshot| snapshot.get(STATE))).map(|_| ())
}

fn run(operation: &ScriptOperation, body: &str, state: Option<&str>) -> Result<String, String> {
    let state_line = match state {
        Some(value) if !value.is_empty() => format!("$state = {}; ", powershell::quote(value)),
        _ => "$state = $null; ".to_string(),
    };
    powershell::run(&format!("{state_line}{}; {body}", operation.prelude))
}
