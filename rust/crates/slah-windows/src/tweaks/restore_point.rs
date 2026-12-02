use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use slah_core::log;

use crate::{elevation, powershell};

const SCRIPT: &str = "$drive = $env:SystemDrive + '\'; Enable-ComputerRestore -Drive $drive; Checkpoint-Computer -Description 'slahManager' -RestorePointType 'MODIFY_SETTINGS'";
const TIMEOUT: Duration = Duration::from_secs(240);

#[derive(Default)]
pub struct RestorePoint {
    attempted: AtomicBool,
}

impl RestorePoint {
    pub fn is_pending(&self, enabled: bool) -> bool {
        enabled && elevation::is_elevated() && !self.attempted.load(Ordering::SeqCst)
    }

    pub fn ensure(&self, enabled: bool) {
        if !enabled || !elevation::is_elevated() || self.attempted.swap(true, Ordering::SeqCst) {
            return;
        }
        let started = Instant::now();
        log::info("Creating a restore point");
        match powershell::run_with_timeout(SCRIPT, TIMEOUT) {
            Ok(_) => log::info(&format!("Restore point created in {} s", started.elapsed().as_secs())),
            Err(error) => log::error(&format!("Restore point failed after {} s: {error}", started.elapsed().as_secs())),
        }
    }
}
