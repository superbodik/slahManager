use std::rc::Rc;

use slah_core::presets::Preset;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::context::AppContext;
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

        apply_settings(&context, &preset);
        let name = preset.text(&context.text()).map(|entry| entry.name.clone()).unwrap_or_default();
        ui.set_preset_status(context.text().format("preset.applied.settings", &[&name]).into());
        show(&ui, &context);
    });
}

fn apply_settings(context: &AppContext, preset: &Preset) {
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
