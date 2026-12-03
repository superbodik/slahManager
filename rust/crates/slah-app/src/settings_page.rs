use std::cell::RefCell;
use std::rc::Rc;

use slah_core::localization::{Language, Localizer};
use slah_core::paths;
use slah_windows::{elevation, startup};
use slint::{ComponentHandle, Weak};

use crate::context::AppContext;
use crate::{AppTray, AppWindow, SettingsState, SettingsStrings, refresh, tweak_checks};

#[derive(Default)]
struct Flags {
    startup: bool,
    startup_busy: bool,
    reverting: bool,
    confirm_count: usize,
    status: String,
}

thread_local! {
    static FLAGS: RefCell<Flags> = RefCell::new(Flags::default());
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    apply_strings(ui, &context.text());
    FLAGS.with_borrow(|flags| {
        let settings = context.settings();
        ui.set_settings(SettingsState {
            language: if settings.language == Language::Russian { 0 } else { 1 },
            restore_point: settings.create_restore_point,
            run_in_tray: settings.run_in_tray,
            startup: flags.startup,
            startup_busy: flags.startup_busy,
            elevated: elevation::is_elevated(),
            reverting: flags.reverting,
            confirm: if flags.confirm_count == 0 {
                Default::default()
            } else {
                context.text().format("settings.confirmShort", &[&flags.confirm_count.to_string()]).into()
            },
            status: flags.status.clone().into(),
            version: env!("CARGO_PKG_VERSION").into(),
            data: paths::data_root().to_string_lossy().as_ref().into(),
        });
    });
}

pub fn bind(ui: &AppWindow, tray_icon: &Rc<AppTray>, context: &Rc<AppContext>) {
    render(ui, context);
    load_startup(ui.as_weak());

    let weak = ui.as_weak();
    let tray_handle = tray_icon.clone();
    let language_context = context.clone();
    ui.on_set_language(move |index| {
        let language = if index == 0 { Language::Russian } else { Language::English };
        language_context.set_language(language);
        FLAGS.with_borrow_mut(|flags| flags.status.clear());
        if let Some(ui) = weak.upgrade() {
            refresh::all(&ui, &tray_handle, &language_context);
        }
    });

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_toggle_restore_point(move || {
        toggle_context.update_settings(|settings| settings.create_restore_point = !settings.create_restore_point);
        redraw(&weak, &toggle_context);
    });

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_toggle_tray(move || {
        toggle_context.update_settings(|settings| settings.run_in_tray = !settings.run_in_tray);
        redraw(&weak, &toggle_context);
    });

    let weak = ui.as_weak();
    let startup_context = context.clone();
    ui.on_toggle_startup(move || toggle_startup(&weak, &startup_context));

    let weak = ui.as_weak();
    let revert_context = context.clone();
    ui.on_revert_request(move || {
        let count = revertable(&revert_context).len();
        FLAGS.with_borrow_mut(|flags| {
            flags.confirm_count = count;
            flags.status = if count == 0 { revert_context.text().get("settings.status.nothing") } else { String::new() };
        });
        redraw(&weak, &revert_context);
    });

    let weak = ui.as_weak();
    let cancel_context = context.clone();
    ui.on_revert_cancel(move || {
        FLAGS.with_borrow_mut(|flags| flags.confirm_count = 0);
        redraw(&weak, &cancel_context);
    });

    let weak = ui.as_weak();
    let confirm_context = context.clone();
    ui.on_revert_confirm(move || revert_all(&weak, &confirm_context));

    ui.on_open_logs(|| {
        let folder = paths::logs_folder();
        let _ = std::fs::create_dir_all(&folder);
        let _ = std::process::Command::new("explorer.exe").arg(folder).spawn();
    });

    let weak = ui.as_weak();
    let settled_context = context.clone();
    ui.on_settings_changed(move || redraw(&weak, &settled_context));
}

fn redraw(ui: &Weak<AppWindow>, context: &AppContext) {
    if let Some(ui) = ui.upgrade() {
        render(&ui, context);
    }
}

pub fn load_startup(ui: Weak<AppWindow>) {
    std::thread::spawn(move || {
        let enabled = startup::is_enabled();
        let _ = ui.upgrade_in_event_loop(move |ui| {
            FLAGS.with_borrow_mut(|flags| flags.startup = enabled);
            ui.invoke_settings_changed();
        });
    });
}

fn toggle_startup(ui: &Weak<AppWindow>, context: &AppContext) {
    let target = FLAGS.with_borrow(|flags| !flags.startup);
    let working = context.text().get("settings.status.startupWorking");
    let failed = context.text().get("settings.status.startupFailed");
    FLAGS.with_borrow_mut(|flags| {
        flags.startup_busy = true;
        flags.status = working;
    });
    redraw(ui, context);

    let weak = ui.clone();
    std::thread::spawn(move || {
        let result = startup::set_enabled(target);
        let enabled = startup::is_enabled();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            FLAGS.with_borrow_mut(|flags| {
                flags.startup_busy = false;
                flags.startup = enabled;
                flags.status = match result {
                    Ok(()) => String::new(),
                    Err(error) => failed.replace("{0}", &error),
                };
            });
            ui.invoke_settings_changed();
        });
    });
}

fn revertable(context: &AppContext) -> Vec<String> {
    let shared = context.shared();
    context
        .catalog()
        .all()
        .iter()
        .cloned()
        .chain(shared.patches())
        .filter(|tweak| tweak.reversible && shared.engine.has_backup(&tweak.id))
        .map(|tweak| tweak.id)
        .collect()
}

fn revert_all(ui: &Weak<AppWindow>, context: &AppContext) {
    let shared = context.shared();
    let queue = revertable(context);
    let text = context.text();
    let progress = text.get("settings.status.reverting");
    let done = text.get("settings.status.reverted");
    let done_failed = text.get("settings.status.revertedFailed");
    let names: std::collections::HashMap<String, String> = queue
        .iter()
        .filter_map(|id| shared.find(id).map(|tweak| (id.clone(), tweak.display_name(&text))))
        .collect();
    drop(text);

    FLAGS.with_borrow_mut(|flags| {
        flags.confirm_count = 0;
        flags.reverting = true;
    });
    redraw(ui, context);

    let weak = ui.clone();
    std::thread::spawn(move || {
        let total = queue.len();
        let mut reverted = 0;
        let mut failed = 0;
        for (index, id) in queue.iter().enumerate() {
            let Some(tweak) = shared.find(id) else {
                continue;
            };
            let message = progress
                .replace("{0}", &(index + 1).to_string())
                .replace("{1}", &total.to_string())
                .replace("{2}", names.get(id).map(String::as_str).unwrap_or(id));
            let _ = weak.upgrade_in_event_loop(move |ui| {
                FLAGS.with_borrow_mut(|flags| flags.status = message);
                ui.invoke_settings_changed();
            });

            match shared.engine.revert(&tweak) {
                Ok(()) => reverted += 1,
                Err(_) => failed += 1,
            }
            tweak_checks::check(&shared, id);
            tweak_checks::refresh(&weak);
        }

        let summary = if failed == 0 {
            done.replace("{0}", &reverted.to_string())
        } else {
            done_failed.replace("{0}", &reverted.to_string()).replace("{1}", &failed.to_string())
        };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            FLAGS.with_borrow_mut(|flags| {
                flags.reverting = false;
                flags.status = summary;
            });
            ui.invoke_settings_changed();
        });
    });
}

fn apply_strings(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<SettingsStrings>();
    let get = |key: &str| text.get(key).into();

    strings.set_section_general(get("settings.section.general"));
    strings.set_language(get("settings.language"));
    strings.set_language_description(get("settings.language.description"));
    strings.set_restore_point(get("settings.restorePoint"));
    strings.set_restore_point_description(get("settings.restorePoint.description"));
    strings.set_tray(get("settings.tray"));
    strings.set_tray_description(get("settings.tray.description"));
    strings.set_startup(get("settings.startup"));
    strings.set_startup_description(get("settings.startup.description"));
    strings.set_section_maintenance(get("settings.section.maintenance"));
    strings.set_revert(get("settings.revertAll"));
    strings.set_revert_description(get("settings.revertAll.description"));
    strings.set_revert_button(get("settings.revertAll.button"));
    strings.set_cancel(get("settings.cancel"));
    strings.set_logs(get("settings.logs"));
    strings.set_logs_description(get("settings.logs.description"));
    strings.set_logs_button(get("settings.logs.button"));
    strings.set_section_about(get("settings.section.about"));
    strings.set_version(get("settings.version"));
    strings.set_data(get("settings.data"));
}
