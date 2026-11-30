use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::{ServiceOperation, ServiceStartup};
use winreg::RegKey;
use winreg::enums::HKEY_LOCAL_MACHINE;

use crate::process;

const START: &str = "start";

pub fn is_applied(operation: &ServiceOperation) -> Result<bool, String> {
    Ok(read_start(&operation.name).is_none_or(|start| start == operation.startup.code()))
}

pub fn capture(operation: &ServiceOperation) -> Result<Snapshot, String> {
    let mut snapshot = Snapshot::default();
    snapshot.set(START, read_start(&operation.name).map(|start| start.to_string()).unwrap_or_default());
    Ok(snapshot)
}

pub fn apply(operation: &ServiceOperation) -> Result<(), String> {
    if read_start(&operation.name).is_none() {
        return Ok(());
    }
    configure(&operation.name, operation.startup.code())?;
    if operation.startup == ServiceStartup::Disabled {
        let _ = process::run("sc.exe", &["stop", &operation.name]);
    }
    Ok(())
}

pub fn restore(operation: &ServiceOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    if read_start(&operation.name).is_none() {
        return Ok(());
    }
    let saved = snapshot.and_then(|snapshot| snapshot.get(START)).and_then(|text| text.parse::<u32>().ok());
    let start = saved.unwrap_or_else(|| operation.default_startup.unwrap_or(ServiceStartup::Manual).code());
    configure(&operation.name, start)
}

fn read_start(name: &str) -> Option<u32> {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(format!("SYSTEM\\CurrentControlSet\\Services\\{name}"))
        .ok()?
        .get_value::<u32, _>("Start")
        .ok()
}

fn configure(name: &str, start: u32) -> Result<(), String> {
    let mode = match start {
        2 => "auto",
        3 => "demand",
        4 => "disabled",
        _ => return Ok(()),
    };
    let output = process::run("sc.exe", &["config", name, "start=", mode]).map_err(|error| error.to_string())?;
    if output.code == 0 {
        Ok(())
    } else {
        Err(format!("Could not configure service {name}: {}", output.stdout.trim()))
    }
}
