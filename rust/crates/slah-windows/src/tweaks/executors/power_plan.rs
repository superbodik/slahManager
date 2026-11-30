use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::PowerPlanOperation;

use crate::process;

const SCHEME: &str = "scheme";
const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

pub fn is_applied(operation: &PowerPlanOperation) -> Result<bool, String> {
    Ok(active_scheme().is_some_and(|scheme| scheme.eq_ignore_ascii_case(&operation.target_guid)))
}

pub fn capture(_operation: &PowerPlanOperation) -> Result<Snapshot, String> {
    let mut snapshot = Snapshot::default();
    snapshot.set(SCHEME, active_scheme().unwrap_or_else(|| BALANCED.to_string()));
    Ok(snapshot)
}

pub fn apply(operation: &PowerPlanOperation) -> Result<(), String> {
    if !scheme_exists(&operation.target_guid) {
        run(&["/duplicatescheme", &operation.source_guid, &operation.target_guid])?;
        run(&["/changename", &operation.target_guid, &operation.name])?;
    }
    run(&["/setactive", &operation.target_guid])
}

pub fn restore(operation: &PowerPlanOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    let previous = snapshot.and_then(|snapshot| snapshot.get(SCHEME)).filter(|guid| !guid.is_empty() && scheme_exists(guid));
    run(&["/setactive", previous.unwrap_or(BALANCED)])?;
    if scheme_exists(&operation.target_guid) {
        run(&["/delete", &operation.target_guid])?;
    }
    Ok(())
}

fn active_scheme() -> Option<String> {
    let output = process::run("powercfg.exe", &["/getactivescheme"]).ok()?;
    find_guid(&output.stdout)
}

fn scheme_exists(guid: &str) -> bool {
    process::run("powercfg.exe", &["/list"]).map(|output| output.stdout.to_ascii_lowercase().contains(&guid.to_ascii_lowercase())).unwrap_or(false)
}

fn run(arguments: &[&str]) -> Result<(), String> {
    let output = process::run("powercfg.exe", arguments).map_err(|error| error.to_string())?;
    if output.code == 0 {
        Ok(())
    } else {
        Err(format!("powercfg {} failed: {} {}", arguments[0], output.stdout.trim(), output.stderr.trim()))
    }
}

fn find_guid(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len().saturating_sub(35)).find_map(|start| {
        let candidate: String = chars[start..start + 36].iter().collect();
        is_guid(&candidate).then_some(candidate)
    })
}

fn is_guid(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(index, character)| match index {
            8 | 13 | 18 | 23 => character == '-',
            _ => character.is_ascii_hexdigit(),
        })
}
