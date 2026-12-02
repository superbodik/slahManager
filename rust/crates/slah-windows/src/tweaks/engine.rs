use slah_core::backup::{BackupStore, Snapshot, TweakBackup};
use slah_core::log;
use slah_core::tweaks::TweakDefinition;

use super::executors;

#[derive(Default)]
pub struct TweakEngine {
    backups: BackupStore,
}

impl TweakEngine {
    pub fn is_applied(&self, tweak: &TweakDefinition) -> bool {
        let mut applied = true;
        for operation in &tweak.operations {
            match executors::is_applied(operation) {
                Ok(true) => {}
                Ok(false) => {
                    applied = false;
                    break;
                }
                Err(error) => {
                    log::error(&format!("State check failed for {}: {error}", tweak.id));
                    applied = false;
                    break;
                }
            }
        }
        applied
    }

    pub fn apply(&self, tweak: &TweakDefinition) -> Result<(), String> {
        let mut snapshots: Vec<Snapshot> = Vec::with_capacity(tweak.operations.len());
        for operation in &tweak.operations {
            match executors::capture(operation) {
                Ok(snapshot) => snapshots.push(snapshot),
                Err(error) => {
                    log::error(&format!("Capture failed for {}: {error}", tweak.id));
                    return Err(error);
                }
            }
        }

        let existing = self.backups.load(&tweak.id);
        let created = existing.as_ref().is_none_or(|backup| backup.snapshots.len() != snapshots.len());
        if created {
            let backup = TweakBackup { tweak_id: tweak.id.clone(), created_utc: String::new(), snapshots: snapshots.clone() };
            self.backups.save(&backup).map_err(|error| error.to_string())?;
        }

        for operation in &tweak.operations {
            if let Err(error) = executors::apply(operation) {
                log::error(&format!("Apply failed for {}: {error}", tweak.id));
                self.rollback(tweak, &snapshots);
                if created {
                    self.backups.delete(&tweak.id);
                }
                return Err(explain(error));
            }
        }

        log::info(&format!("Applied {}", tweak.id));
        Ok(())
    }

    pub fn revert(&self, tweak: &TweakDefinition) -> Result<(), String> {
        if !tweak.reversible {
            return Err("error.permanent".to_string());
        }

        let backup = self.backups.load(&tweak.id).filter(|backup| backup.snapshots.len() == tweak.operations.len());
        for (index, operation) in tweak.operations.iter().enumerate() {
            let snapshot = backup.as_ref().map(|backup| &backup.snapshots[index]);
            if let Err(error) = executors::restore(operation, snapshot) {
                log::error(&format!("Revert failed for {}: {error}", tweak.id));
                return Err(explain(error));
            }
        }

        self.backups.delete(&tweak.id);
        log::info(&format!("Reverted {}", tweak.id));
        Ok(())
    }

    pub fn has_backup(&self, tweak_id: &str) -> bool {
        self.backups.load(tweak_id).is_some()
    }

    fn rollback(&self, tweak: &TweakDefinition, snapshots: &[Snapshot]) {
        for (operation, snapshot) in tweak.operations.iter().zip(snapshots) {
            if let Err(error) = executors::restore(operation, Some(snapshot)) {
                log::error(&format!("Rollback step failed for {}: {error}", tweak.id));
            }
        }
    }
}

fn explain(error: String) -> String {
    if !error.contains("(os error 5)") {
        return error;
    }
    if crate::elevation::is_elevated() { "error.protected".to_string() } else { "error.needsAdmin".to_string() }
}
