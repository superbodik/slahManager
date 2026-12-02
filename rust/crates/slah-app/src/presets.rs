use std::rc::Rc;

use slah_core::presets::Preset;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::context::AppContext;
use crate::tweak_checks;
use crate::{AppWindow, PresetCard};

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    show(ui, context);

    let weak = ui.as_weak();
    let context = context.clone();
    ui.on_apply_preset(move |id| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let Some(preset) = context.presets().iter().find(|preset| preset.id == id.as_str()).cloned() else {
            return;
        };
        run(&ui, &context, preset);
    });
}

fn run(ui: &AppWindow, context: &Rc<AppContext>, preset: Preset) {
    let text = context.text();
    let name = preset.text(&text).map(|entry| entry.name.clone()).unwrap_or_default();
    let shared = context.shared();
    let restore_point = context.settings().create_restore_point;

    save_settings(context, &preset);
    context.sync_boost_options();
    show(ui, context);
    ui.set_busy(true);

    let pending: Vec<String> = preset
        .tweaks
        .iter()
        .filter(|id| shared.is_available(id) && !shared.state(id).applied && !shared.state(id).busy)
        .cloned()
        .collect();

    let names: std::collections::HashMap<String, String> = pending
        .iter()
        .filter_map(|id| shared.catalog.find(id).map(|tweak| (id.clone(), tweak.display_name(&text))))
        .collect();
    let progress_template = text.get("preset.progress");
    let done_template = text.get("preset.done");
    let nothing = text.format("preset.nothing", &[&name]);
    let weak = ui.as_weak();
    drop(text);

    if pending.is_empty() {
        ui.set_busy(false);
        ui.set_preset_status(nothing.into());
        return;
    }

    std::thread::spawn(move || {
        shared.restore_point.ensure(restore_point);
        let total = pending.len();
        let mut failed = 0;

        for (index, id) in pending.iter().enumerate() {
            let Some(tweak) = shared.catalog.find(id).cloned() else {
                continue;
            };
            let message = progress_template.replace("{0}", &(index + 1).to_string()).replace("{1}", &total.to_string()).replace("{2}", names.get(id).map(String::as_str).unwrap_or(id));
            let _ = weak.upgrade_in_event_loop(move |ui| ui.set_preset_status(message.into()));

            shared.update(id, |state| state.busy = true);
            tweak_checks::refresh(&weak);
            let result = shared.engine.apply(&tweak);
            let applied = shared.engine.is_applied(&tweak);
            if result.is_err() || !applied {
                failed += 1;
            }
            shared.update(id, |state| {
                state.busy = false;
                state.applied = applied;
                state.error = result.err().unwrap_or_default();
            });
            tweak_checks::refresh(&weak);
        }

        let summary = done_template.replace("{0}", &name).replace("{1}", &(total - failed).to_string()).replace("{2}", &failed.to_string());
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.set_busy(false);
            ui.set_preset_status(summary.into());
        });
    });
}

fn save_settings(context: &AppContext, preset: &Preset) {
    context.update_settings(|settings| {
        settings.active_preset = Some(preset.id.clone());
        if let Some(boost) = &preset.boost {
            settings.game_boost_enabled = boost.enabled;
            settings.boost_timer_resolution = boost.timer_resolution;
            settings.boost_process_priority = boost.process_priority;
            settings.boost_cpu_power = boost.cpu_power;
            settings.boost_pause_wifi_scan = boost.pause_wifi_scan;
            settings.boost_limit_traffic = boost.limit_traffic;
            settings.boost_clean_memory = boost.clean_memory;
            settings.cs2_vibrance = boost.cs2_vibrance;
        }
    });
}

fn show(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    let active = context.settings().active_preset.clone();

    let cards: Vec<PresetCard> = context
        .presets()
        .iter()
        .map(|preset| {
            let entry = preset.text(&text);
            let count = preset.tweaks.iter().filter(|id| context.catalog().find(id).is_some()).count();
            PresetCard {
                id: SharedString::from(preset.id.as_str()),
                name: entry.map(|entry| entry.name.clone()).unwrap_or_default().into(),
                tag: SharedString::from(preset.tag.as_str()),
                description: entry.map(|entry| entry.description.clone()).unwrap_or_default().into(),
                detail: text.format("overview.presets.tweaks", &[&count.to_string()]).into(),
                active: active.as_deref() == Some(preset.id.as_str()),
            }
        })
        .collect();

    ui.set_presets(ModelRc::new(VecModel::from(cards)));
}
