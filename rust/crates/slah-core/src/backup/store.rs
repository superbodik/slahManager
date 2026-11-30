use std::fs;
use std::path::PathBuf;

use super::TweakBackup;
use crate::{clock, log, paths};

#[derive(Default)]
pub struct BackupStore;

impl BackupStore {
    pub fn load(&self, tweak_id: &str) -> Option<TweakBackup> {
        let text = fs::read_to_string(Self::path_for(tweak_id)).ok()?;
        match serde_json::from_str(&text) {
            Ok(backup) => Some(backup),
            Err(error) => {
                log::error(&format!("Could not read backup for {tweak_id}: {error}"));
                None
            }
        }
    }

    pub fn save(&self, backup: &TweakBackup) -> std::io::Result<()> {
        fs::create_dir_all(paths::backups_folder())?;
        let mut stored = backup.clone();
        if stored.created_utc.is_empty() {
            stored.created_utc = clock::utc_iso();
        }
        let text = serde_json::to_string_pretty(&stored).map_err(std::io::Error::other)?;
        fs::write(Self::path_for(&backup.tweak_id), text)
    }

    pub fn delete(&self, tweak_id: &str) {
        let _ = fs::remove_file(Self::path_for(tweak_id));
    }

    fn path_for(tweak_id: &str) -> PathBuf {
        paths::backups_folder().join(format!("{tweak_id}.json"))
    }
}
