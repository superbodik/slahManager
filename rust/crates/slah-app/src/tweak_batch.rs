use std::collections::HashMap;

use slint::Weak;

use crate::AppWindow;
use crate::shared::Shared;
use crate::tweak_checks;

pub fn apply(shared: &Shared, ui: &Weak<AppWindow>, ids: &[String], names: &HashMap<String, String>, progress: &str) -> Vec<String> {
    let total = ids.len();
    let mut failed: Vec<String> = Vec::new();

    for (index, id) in ids.iter().enumerate() {
        let Some(tweak) = shared.catalog.find(id).cloned() else {
            continue;
        };
        let display = names.get(id).cloned().unwrap_or_else(|| id.clone());
        let message = progress
            .replace("{0}", &(index + 1).to_string())
            .replace("{1}", &total.to_string())
            .replace("{2}", &display);
        let _ = ui.upgrade_in_event_loop(move |ui| ui.set_preset_status(message.into()));

        shared.update(id, |state| state.busy = true);
        tweak_checks::refresh(ui);
        let result = shared.engine.apply(&tweak);
        let applied = shared.engine.is_applied(&tweak);
        if result.is_err() || !applied {
            failed.push(display);
        }
        shared.update(id, |state| {
            state.busy = false;
            state.applied = applied;
            state.error = result.err().unwrap_or_default();
        });
        tweak_checks::refresh(ui);
    }

    failed
}
