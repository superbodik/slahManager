use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Mutex;

use slah_core::localization::Localizer;
use slah_core::log;
use slah_core::updates::{self, UpdateClient, UpdateError, UpdateManifest};
use slah_windows::local_time;
use slint::{ComponentHandle, ModelRc, VecModel, Weak};

use crate::context::AppContext;
use crate::{AppWindow, TweakRow, UpdateStrings, UpdatesState, optimization, system, tweak_checks};

const VERSION: &str = env!("CARGO_PKG_VERSION");

static RESTART: Mutex<Option<PathBuf>> = Mutex::new(None);

#[derive(Clone, Copy, Default, PartialEq)]
enum Check {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Failed,
    Untrusted,
    GameRunning,
}

#[derive(Default)]
struct Flags {
    state: Check,
    manifest: Option<UpdateManifest>,
    progress: f32,
    last_checked: String,
}

thread_local! {
    static FLAGS: RefCell<Flags> = RefCell::new(Flags::default());
}

pub fn take_restart() -> Option<PathBuf> {
    RESTART.lock().ok().and_then(|mut path| path.take())
}

pub fn has_update() -> bool {
    FLAGS.with_borrow(|flags| newer_release(flags).is_some())
}

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    let weak = ui.as_weak();
    let check_context = context.clone();
    ui.on_check_updates(move || check(&weak, &check_context));

    let weak = ui.as_weak();
    let install_context = context.clone();
    ui.on_install_update(move || install(&weak, &install_context));

    let weak = ui.as_weak();
    let changed_context = context.clone();
    ui.on_updates_changed(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &changed_context);
            system::render(&ui, &changed_context);
        }
    });

    let weak = ui.as_weak();
    let received_context = context.clone();
    ui.on_manifest_received(move || {
        if let Some(ui) = weak.upgrade() {
            adopt(&received_context, &ui);
        }
    });

    if let Some(manifest) = UpdateClient::new(VERSION).load_cached() {
        FLAGS.with_borrow_mut(|flags| flags.manifest = Some(manifest));
        adopt(context, ui);
    }
    render(ui, context);
    check(&ui.as_weak(), context);
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    apply_strings(ui, &text);
    let shared = context.shared();

    let rows: Vec<TweakRow> = shared.patches().iter().map(|patch| optimization::row(patch, &shared, &text)).collect();
    ui.set_patches(ModelRc::new(VecModel::from(rows)));

    FLAGS.with_borrow(|flags| {
        let release = newer_release(flags);
        let notes = release
            .as_ref()
            .and_then(|release| release.notes.get(text.language().code()).or_else(|| release.notes.get("en")))
            .cloned()
            .unwrap_or_default();
        ui.set_updates(UpdatesState {
            version: VERSION.into(),
            status: status_text(flags, &text).into(),
            problem: matches!(flags.state, Check::Failed | Check::Untrusted | Check::GameRunning),
            available: release.is_some(),
            busy: matches!(flags.state, Check::Checking | Check::Downloading),
            downloading: flags.state == Check::Downloading,
            progress: flags.progress,
            notes: notes.into(),
            last_checked: if flags.last_checked.is_empty() {
                Default::default()
            } else {
                text.format("updates.lastChecked", &[&flags.last_checked]).into()
            },
        });
    });
}

fn newer_release(flags: &Flags) -> Option<slah_core::updates::AppRelease> {
    flags
        .manifest
        .as_ref()
        .and_then(|manifest| manifest.app.clone())
        .filter(|release| updates::is_newer(&release.version, VERSION))
}

fn status_text(flags: &Flags, text: &Localizer) -> String {
    let latest = newer_release(flags).map(|release| release.version).unwrap_or_default();
    match flags.state {
        Check::Idle => text.get("updates.state.idle"),
        Check::Checking => text.get("updates.state.checking"),
        Check::UpToDate => text.get("updates.state.uptodate"),
        Check::Available => text.format("updates.state.available", &[&latest]),
        Check::Downloading => text.format("updates.state.downloading", &[&((flags.progress * 100.0) as u32).to_string()]),
        Check::Failed => text.get("updates.state.failed"),
        Check::Untrusted => text.get("updates.state.untrusted"),
        Check::GameRunning => text.get("updates.state.gamerunning"),
    }
}

fn adopt(context: &AppContext, ui: &AppWindow) {
    let patches = FLAGS.with_borrow(|flags| flags.manifest.as_ref().map(|manifest| manifest.patches.clone()).unwrap_or_default());
    let shared = context.shared();
    let hardware = context.hardware_slot();
    let ids = shared.set_patches(patches);

    if let Ok(profile) = hardware.lock() {
        for id in &ids {
            if let (Some(profile), Some(tweak)) = (profile.as_ref(), shared.find(id)) {
                let availability = tweak.requirements.evaluate(profile);
                shared.update(id, |state| state.availability = Some(availability));
            }
        }
    }

    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for id in &ids {
            tweak_checks::check(&shared, id);
        }
        tweak_checks::refresh(&weak);
    });
}

fn set_state(ui: &Weak<AppWindow>, context: &AppContext, state: Check) {
    FLAGS.with_borrow_mut(|flags| flags.state = state);
    if let Some(ui) = ui.upgrade() {
        render(&ui, context);
        system::render(&ui, context);
    }
}

fn check(ui: &Weak<AppWindow>, context: &AppContext) {
    if FLAGS.with_borrow(|flags| matches!(flags.state, Check::Checking | Check::Downloading)) {
        return;
    }
    set_state(ui, context, Check::Checking);

    let weak = ui.clone();
    std::thread::spawn(move || {
        let result = UpdateClient::new(VERSION).fetch();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            let received = result.is_ok();
            FLAGS.with_borrow_mut(|flags| match result {
                Ok(manifest) => {
                    flags.manifest = Some(manifest);
                    flags.last_checked = local_time::now();
                    flags.state = if newer_release(flags).is_some() { Check::Available } else { Check::UpToDate };
                }
                Err(UpdateError::Untrusted(reason)) => {
                    log::error(&format!("Update check rejected: {reason}"));
                    flags.state = Check::Untrusted;
                }
                Err(UpdateError::Failed(reason)) => {
                    log::error(&format!("Update check failed: {reason}"));
                    flags.state = if newer_release(flags).is_some() { Check::Available } else { Check::Failed };
                }
            });
            if received {
                ui.invoke_manifest_received();
            }
            ui.invoke_updates_changed();
        });
    });
}

fn install(ui: &Weak<AppWindow>, context: &AppContext) {
    let Some(release) = FLAGS.with_borrow(newer_release) else {
        return;
    };
    if !context.boost_state().games.is_empty() {
        set_state(ui, context, Check::GameRunning);
        return;
    }
    FLAGS.with_borrow_mut(|flags| flags.progress = 0.0);
    set_state(ui, context, Check::Downloading);

    let weak = ui.clone();
    std::thread::spawn(move || {
        let progress_ui = weak.clone();
        let mut shown = 0u32;
        let progress = std::sync::Mutex::new(&mut shown);
        let result = UpdateClient::new(VERSION)
            .download(&release, |value| {
                let percent = (value * 100.0) as u32;
                if let Ok(mut last) = progress.lock() {
                    if percent != **last {
                        **last = percent;
                        let _ = progress_ui.upgrade_in_event_loop(move |ui| {
                            FLAGS.with_borrow_mut(|flags| flags.progress = value);
                            ui.invoke_updates_changed();
                        });
                    }
                }
            })
            .and_then(|downloaded| updates::install(&downloaded).map_err(UpdateError::Failed));

        let _ = weak.upgrade_in_event_loop(move |ui| match result {
            Ok(installed) => {
                if let Ok(mut path) = RESTART.lock() {
                    *path = Some(installed);
                }
                let _ = slint::quit_event_loop();
            }
            Err(error) => {
                let (state, reason) = match error {
                    UpdateError::Untrusted(reason) => (Check::Untrusted, reason),
                    UpdateError::Failed(reason) => (Check::Failed, reason),
                };
                log::error(&format!("Update install failed: {reason}"));
                FLAGS.with_borrow_mut(|flags| flags.state = state);
                ui.invoke_updates_changed();
            }
        });
    });
}

fn apply_strings(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<UpdateStrings>();
    strings.set_app_label(text.get("updates.app.label").into());
    strings.set_check(text.get("updates.check").into());
    strings.set_install(text.get("updates.install").into());
    strings.set_patches_label(text.get("updates.patches.label").into());
    strings.set_patches_empty(text.get("updates.patches.empty").into());
}
