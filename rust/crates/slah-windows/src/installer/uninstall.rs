use slah_core::tweaks::Catalog;
use slah_core::{log, paths};

use super::{InstallTargets, cleanup, registration};
use crate::tweaks::TweakEngine;
use crate::{boost, startup};

pub fn uninstall(revert_tweaks: bool, remove_data: bool) -> Result<usize, String> {
    let targets = InstallTargets::current();
    let mut failed = 0;

    if !targets.test {
        boost::restore_leftovers();
        if revert_tweaks {
            failed = revert_all();
        }
        let _ = startup::set_enabled(false);
    }

    for shortcut in targets.shortcuts() {
        let _ = std::fs::remove_file(shortcut);
    }
    registration::remove(&targets);
    log::info(&format!("Uninstalled, {failed} tweaks could not be reverted"));

    let isolated = !targets.test || std::env::var_os("SLAHMANAGER_DATA").is_some();
    if remove_data && failed == 0 && isolated {
        let _ = std::fs::remove_dir_all(paths::data_root());
    }
    Ok(failed)
}

pub fn remove_files() -> Result<(), String> {
    let targets = InstallTargets::current();
    if !targets.executable().exists() {
        return Ok(());
    }
    cleanup::remove_folder_after_exit(&targets)
}

fn revert_all() -> usize {
    let engine = TweakEngine::default();
    Catalog::load()
        .all()
        .iter()
        .filter(|tweak| tweak.reversible && engine.has_backup(&tweak.id))
        .filter(|tweak| engine.revert(tweak).is_err())
        .count()
}
