use slah_core::localization::Localizer;
use slint::ComponentHandle;

use crate::{AppWindow, Strings};

pub fn apply(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<Strings>();
    let get = |key: &str| text.get(key).into();

    strings.set_nav_overview(get("nav.overview"));
    strings.set_nav_boost(get("nav.boost"));
    strings.set_nav_optimization(get("nav.optimization"));
    strings.set_nav_system(get("nav.system"));
    strings.set_status_label(get("status.label"));
    strings.set_status_cpu(get("status.cpu"));
    strings.set_status_gpu(get("status.gpu"));
    strings.set_status_ram(get("status.ram"));
    strings.set_overview_title(get("overview.title"));
    strings.set_presets_label(get("overview.presets.label"));
    strings.set_presets_hint(get("overview.presets.hint"));
    strings.set_preset_apply(get("overview.presets.apply"));
    strings.set_preset_active(get("overview.presets.active"));
    strings.set_preset_reapply(get("preset.reapply"));
    strings.set_preset_applying(get("preset.applying"));
    strings.set_hardware_label(get("overview.hardware.label"));
    strings.set_optimization_title(get("optimization.title"));
    strings.set_optimization_subtitle(get("optimization.subtitle"));
    strings.set_system_title(get("system.title"));
    strings.set_system_subtitle(get("system.subtitle"));
    strings.set_boost_title(get("nav.boost"));
    strings.set_boost_subtitle(get("boost.subtitle"));
    strings.set_boost_fix(get("boost.fix.button"));
    strings.set_boost_options_label(get("boost.section.options"));
    strings.set_boost_games_label(get("boost.section.games"));
    strings.set_boost_games_description(get("boost.games.description"));
    strings.set_boost_games_add(get("boost.games.add"));
    strings.set_boost_games_remove(get("boost.games.remove"));
    strings.set_boost_games_example(get("boost.games.example"));
    strings.set_wip_title(get("wip.title"));
    strings.set_wip_text(get("wip.text"));
    strings.set_metric_load(get("hardware.load"));
    strings.set_metric_temperature(get("hardware.temperature"));
    strings.set_metric_fan(get("hardware.fan"));
    strings.set_metric_memory(get("hardware.memory"));
    strings.set_metric_power(get("hardware.gpuPower"));
    strings.set_hardware_cpu(get("hardware.cpu"));
    strings.set_hardware_gpu(get("hardware.gpu"));
    strings.set_tag_restart(get("tweak.tag.restart"));
    strings.set_tag_permanent(get("tweak.tag.permanent"));
}
