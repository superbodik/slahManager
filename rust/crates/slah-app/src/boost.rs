use std::rc::Rc;
use std::time::Duration;

use slah_core::boost::BoostState;
use slah_core::localization::Localizer;
use slah_core::settings::Settings;
use slah_core::tweaks::Category;
use slah_windows::boost::{VibranceBooster, normalize_name};
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::context::AppContext;
use crate::tweak_checks;
use crate::{AppWindow, BoostOption};

const OPTIONS: [&str; 8] = ["boost.master", "boost.timer", "boost.priority", "boost.power", "boost.wifi", "boost.traffic", "boost.memory", "boost.vibrance"];

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    render_options(ui, context);
    render_games(ui, context);
    show_state(ui, context, &context.boost_state());

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_boost_toggle_option(move |index| {
        toggle_context.update_settings(|settings| flip(settings, index as usize));
        toggle_context.sync_boost_options();
        if let Some(ui) = weak.upgrade() {
            render_options(&ui, &toggle_context);
        }
    });

    let weak = ui.as_weak();
    let add_context = context.clone();
    ui.on_boost_add_game(move |name| {
        let normalized = normalize_name(name.as_str());
        if normalized.is_empty() {
            return;
        }
        add_context.update_settings(|settings| {
            let entry = format!("{normalized}.exe");
            if !settings.custom_games.iter().any(|game| game.eq_ignore_ascii_case(&entry)) {
                settings.custom_games.push(entry);
            }
        });
        add_context.sync_boost_options();
        if let Some(ui) = weak.upgrade() {
            ui.set_boost_new_game(SharedString::new());
            render_games(&ui, &add_context);
        }
    });

    let weak = ui.as_weak();
    let remove_context = context.clone();
    ui.on_boost_remove_game(move |name| {
        remove_context.update_settings(|settings| settings.custom_games.retain(|game| game.as_str() != name.as_str()));
        remove_context.sync_boost_options();
        if let Some(ui) = weak.upgrade() {
            render_games(&ui, &remove_context);
        }
    });

    let weak = ui.as_weak();
    let fix_context = context.clone();
    ui.on_boost_fix(move || fix(&fix_context, weak.clone()));

    let timer = Timer::default();
    let weak = ui.as_weak();
    let poll_context = context.clone();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = weak.upgrade() {
            show_state(&ui, &poll_context, &poll_context.boost_state());
        }
    });
    std::mem::forget(timer);

    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let percent = VibranceBooster::screen_percent();
        let _ = weak.upgrade_in_event_loop(move |ui| ui.set_boost_screen_vibrance(percent.unwrap_or(-2)));
    });
}

fn flip(settings: &mut Settings, index: usize) {
    match index {
        0 => settings.game_boost_enabled = !settings.game_boost_enabled,
        1 => settings.boost_timer_resolution = !settings.boost_timer_resolution,
        2 => settings.boost_process_priority = !settings.boost_process_priority,
        3 => settings.boost_cpu_power = !settings.boost_cpu_power,
        4 => settings.boost_pause_wifi_scan = !settings.boost_pause_wifi_scan,
        5 => settings.boost_limit_traffic = !settings.boost_limit_traffic,
        6 => settings.boost_clean_memory = !settings.boost_clean_memory,
        7 => settings.cs2_vibrance = !settings.cs2_vibrance,
        _ => {}
    }
}

fn values(settings: &Settings) -> [bool; 8] {
    [
        settings.game_boost_enabled,
        settings.boost_timer_resolution,
        settings.boost_process_priority,
        settings.boost_cpu_power,
        settings.boost_pause_wifi_scan,
        settings.boost_limit_traffic,
        settings.boost_clean_memory,
        settings.cs2_vibrance,
    ]
}

pub fn render_options(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    let checked = values(&context.settings());
    let master = checked[0];

    let rows: Vec<BoostOption> = OPTIONS
        .iter()
        .enumerate()
        .map(|(index, key)| BoostOption {
            index: index as i32,
            title: text.get(key).into(),
            description: text.get(&format!("{key}.description")).into(),
            checked: checked[index],
            enabled: index == 0 || master,
        })
        .collect();
    ui.set_boost_options(ModelRc::new(VecModel::from(rows)));
    show_vibrance(ui, &text);
}

fn show_vibrance(ui: &AppWindow, text: &Localizer) {
    let screen = ui.get_boost_screen_vibrance();
    ui.set_boost_vibrance_note(if screen >= 0 {
        text.format("boost.vibrance.now", &[&screen.to_string()]).into()
    } else if screen == -2 {
        text.get("boost.vibrance.unsupported").into()
    } else {
        SharedString::new()
    });
}

fn render_games(ui: &AppWindow, context: &AppContext) {
    let games: Vec<SharedString> = context.settings().custom_games.iter().map(|game| SharedString::from(game.as_str())).collect();
    ui.set_boost_games(ModelRc::new(VecModel::from(games)));
}

fn show_state(ui: &AppWindow, context: &AppContext, state: &BoostState) {
    let text = context.text();
    let enabled = context.settings().game_boost_enabled;
    let (title, detail) = describe(state, enabled, &text);
    ui.set_boost_status_title(title.into());
    ui.set_boost_status_detail(detail.into());
    ui.set_boost_status_active(state.active && !state.games.is_empty());
    show_vibrance(ui, &text);
}

pub fn describe(state: &BoostState, enabled: bool, text: &Localizer) -> (String, String) {
    if !enabled {
        return (text.get("boost.status.off"), text.get("boost.hint.off"));
    }
    if !state.active || state.games.is_empty() {
        let title = if state.active { text.get("boost.status.restoring") } else { text.get("boost.status.waiting") };
        return (title, text.get("boost.hint.waiting"));
    }

    let names = state.games.iter().map(|game| game.name.as_str()).collect::<Vec<_>>().join(", ");
    let mut parts = Vec::new();
    if let Some(timer) = state.timer_milliseconds {
        parts.push(text.format("boost.live.timer", &[&format!("{timer:.2}")]));
    }
    if state.priority_applied {
        parts.push(text.get("boost.live.priority"));
    }
    if state.power_applied {
        parts.push(text.get("boost.live.power"));
    } else if state.power_blocked {
        parts.push(text.get("boost.live.powerBlocked"));
    }
    if state.wifi_paused {
        parts.push(text.get("boost.live.wifi"));
    } else if state.wifi_blocked {
        parts.push(text.get("boost.live.wifiBlocked"));
    }
    if state.traffic_limited && !state.traffic_blocked {
        parts.push(text.get("boost.live.traffic"));
    } else if state.traffic_blocked {
        parts.push(text.get("boost.live.trafficBlocked"));
    }
    if let Some(freed) = state.memory_freed_megabytes {
        parts.push(text.format("boost.live.memory", &[&freed.to_string()]));
    }
    if let Some(vibrance) = state.vibrance_percent {
        parts.push(text.format("boost.live.vibrance", &[&vibrance.to_string()]));
    } else if state.vibrance_blocked {
        parts.push(text.get("boost.live.vibranceBlocked"));
    }
    if parts.is_empty() {
        parts.push(text.get("boost.live.none"));
    }

    (text.format("boost.status.active", &[&names]), parts.join("  ·  "))
}

fn fix(context: &AppContext, ui: slint::Weak<AppWindow>) {
    let shared = context.shared();
    let pending: Vec<String> = context
        .catalog()
        .all()
        .iter()
        .filter(|tweak| matches!(tweak.category, Category::Input | Category::Network))
        .filter(|tweak| shared.is_available(&tweak.id) && !shared.state(&tweak.id).applied && !shared.state(&tweak.id).busy)
        .map(|tweak| tweak.id.clone())
        .collect();

    context.update_settings(|settings| {
        settings.game_boost_enabled = true;
        settings.boost_timer_resolution = true;
        settings.boost_process_priority = true;
        settings.boost_cpu_power = true;
        settings.boost_pause_wifi_scan = true;
        settings.boost_limit_traffic = true;
        settings.boost_clean_memory = true;
    });
    context.sync_boost_options();

    let text = context.text();
    let nothing = text.get("boost.fix.nothing");
    let done = text.get("boost.fix.done");
    let done_failed = text.get("boost.fix.doneFailed");
    let working = if shared.restore_point.is_pending(context.settings().create_restore_point) {
        text.get("preset.restorePoint")
    } else {
        text.get("tweak.status.working")
    };
    drop(text);

    if let Some(window) = ui.upgrade() {
        render_options(&window, context);
        if pending.is_empty() {
            window.set_boost_fix_status(nothing.into());
            return;
        }
        window.set_boost_fixing(true);
        window.set_boost_fix_status(working.into());
    }

    let restore_point = context.settings().create_restore_point;
    std::thread::spawn(move || {
        shared.restore_point.ensure(restore_point);
        let mut applied = 0;
        let mut failed = 0;
        for id in &pending {
            let Some(tweak) = shared.catalog.find(id).cloned() else {
                continue;
            };
            shared.update(id, |state| state.busy = true);
            let result = shared.engine.apply(&tweak);
            let now = shared.engine.is_applied(&tweak);
            if result.is_ok() && now { applied += 1 } else { failed += 1 }
            shared.update(id, |state| {
                state.busy = false;
                state.applied = now;
                state.error = result.err().unwrap_or_default();
            });
            tweak_checks::refresh(&ui);
        }
        let message = if failed == 0 {
            done.replace("{0}", &applied.to_string())
        } else {
            done_failed.replace("{0}", &applied.to_string()).replace("{1}", &failed.to_string())
        };
        let _ = ui.upgrade_in_event_loop(move |ui| {
            ui.set_boost_fixing(false);
            ui.set_boost_fix_status(message.into());
        });
    });
}
