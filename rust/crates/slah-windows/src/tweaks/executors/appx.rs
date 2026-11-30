use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::AppxOperation;

use crate::{elevation, powershell};

pub fn is_applied(operation: &AppxOperation) -> Result<bool, String> {
    let scope = if elevation::is_elevated() { "-AllUsers" } else { "" };
    let output = powershell::run(&format!(
        "$names = {}; @(Get-AppxPackage {scope} | Where-Object {{ $names -contains $_.Name }}).Count",
        powershell::array(&operation.packages)
    ))?;
    Ok(output.trim() == "0")
}

pub fn capture(_operation: &AppxOperation) -> Result<Snapshot, String> {
    Ok(Snapshot::default())
}

pub fn apply(operation: &AppxOperation) -> Result<(), String> {
    powershell::run(&format!(
        "$names = {}; foreach ($name in $names) {{ Get-AppxPackage -AllUsers -Name $name | ForEach-Object {{ Remove-AppxPackage -Package $_.PackageFullName -AllUsers -ErrorAction SilentlyContinue }}; Get-AppxProvisionedPackage -Online | Where-Object {{ $_.DisplayName -eq $name }} | ForEach-Object {{ Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName -ErrorAction SilentlyContinue | Out-Null }} }}",
        powershell::array(&operation.packages)
    ))
    .map(|_| ())
}

pub fn restore(_operation: &AppxOperation, _snapshot: Option<&Snapshot>) -> Result<(), String> {
    Err("Removed apps cannot be restored from here.".to_string())
}
