use std::sync::atomic::{AtomicBool, Ordering};

use slah_core::log;

use crate::{elevation, powershell};

const SCRIPT: &str = "$drive = $env:SystemDrive + '\\'; Enable-ComputerRestore -Drive $drive; Checkpoint-Computer -Description 'slahManager' -RestorePointType 'MODIFY_SETTINGS'";

#[derive(Default)]
pub struct RestorePoint {
    attempted: AtomicBool,
}

impl RestorePoint {
    pub fn ensure(&self, enabled: bool) {
        if !enabled || !elevation::is_elevated() || self.attempted.swap(true, Ordering::SeqCst) {
            return;
        }
        match powershell::run(SCRIPT) {
            Ok(_) => log::info("Restore point created"),
            Err(error) => log::error(&format!("Restore point failed: {error}")),
        }
    }
}
