use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use slah_core::log;
use slah_core::welcome::FirstRunPlan;
use slah_windows::startup;
use slint::{ComponentHandle, Weak};

use crate::context::AppContext;
use crate::shared::Shared;
use crate::{AppWindow, boost, presets, settings_page, tweak_batch};

const CHECK_LIMIT: Duration = Duration::from_secs(90);
const CHECK_POLL: Duration = Duration::from_millis(250);

pub fn run(ui: &AppWindow, context: &Rc<AppContext>, plan: FirstRunPlan) {
    log::info(&format!("First run setup started: {plan:?}"));

    if plan.enable_game_boost {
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
        boost::render_options(ui, context);
        presets::show(ui, context);
    }

    let text = context.text();
    let waiting = text.get("welcome.progress.checking");
    let restore_message = text.get("preset.restorePoint");
    let progress = text.get("preset.progress");
    let summary = text.get("welcome.progress.done");
    let drivers_message = text.get("welcome.progress.drivers");
    let names = context
        .catalog()
        .all()
        .iter()
        .map(|tweak| (tweak.id.clone(), tweak.display_name(&text)))
        .collect();
    drop(text);

    let shared = context.shared();
    let restore_point = context.settings().create_restore_point;
    let weak = ui.as_weak();
    ui.set_preset_applying("first-run".into());

    std::thread::spawn(move || {
        if plan.enable_startup {
            match startup::set_enabled(true) {
                Ok(()) => settings_page::load_startup(weak.clone()),
                Err(error) => log::error(&format!("First run startup task: {error}")),
            }
        }

        let mut result = String::new();
        if plan.apply_recommended {
            show(&weak, waiting);
            let pending = recommended(&shared);
            if !pending.is_empty() && shared.restore_point.is_pending(restore_point) {
                show(&weak, restore_message);
            }
            shared.restore_point.ensure(restore_point);
            let failed = tweak_batch::apply(&shared, &weak, &pending, &names, &progress);
            result = summary
                .replace("{0}", &(pending.len() - failed.len()).to_string())
                .replace("{1}", &failed.len().to_string());
        }

        log::info("First run setup finished");
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.set_preset_applying(Default::default());
            if plan.install_drivers {
                ui.set_preset_status(drivers_message.into());
                ui.invoke_install_drivers_now();
            } else {
                ui.set_preset_status(result.into());
            }
        });
    });
}

fn show(ui: &Weak<AppWindow>, message: String) {
    let _ = ui.upgrade_in_event_loop(move |ui| ui.set_preset_status(message.into()));
}

fn recommended(shared: &Arc<Shared>) -> Vec<String> {
    let ids: Vec<String> = shared.catalog.all().iter().filter(|tweak| tweak.recommended).map(|tweak| tweak.id.clone()).collect();
    let started = Instant::now();
    while started.elapsed() < CHECK_LIMIT && ids.iter().any(|id| shared.state(id).checking) {
        std::thread::sleep(CHECK_POLL);
    }

    ids.into_iter()
        .filter(|id| {
            let state = shared.state(id);
            !state.checking && !state.applied && shared.is_available(id)
        })
        .collect()
}
