use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use slah_core::localization::Localizer;
use slah_core::log;
use slah_windows::instance::InstanceGuard;
use slah_windows::installer;
use slint::{ComponentHandle, Weak};

use super::language;
use crate::{option_rows, SetupOption, SetupText, SetupWindow, frame};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
enum Stage {
    Ready,
    Working,
    Done(PathBuf),
    Failed(String),
}

struct State {
    stage: Stage,
    desktop: bool,
    startup: bool,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { stage: Stage::Ready, desktop: true, startup: true }) };
}

pub fn run() -> Result<(), slint::PlatformError> {
    let ui = SetupWindow::new()?;
    let text = Rc::new(language::localizer());
    render(&ui, &text);

    let weak = ui.as_weak();
    let toggle_text = text.clone();
    ui.on_toggle(move |index| {
        STATE.with_borrow_mut(|state| match index {
            0 => state.desktop = !state.desktop,
            _ => state.startup = !state.startup,
        });
        if let Some(ui) = weak.upgrade() {
            render(&ui, &toggle_text);
        }
    });

    let weak = ui.as_weak();
    let primary_text = text.clone();
    ui.on_primary(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        match STATE.with_borrow(|state| state.stage.clone()) {
            Stage::Done(installed) => {
                if let Err(error) = std::process::Command::new(installed).spawn() {
                    log::error(&format!("Could not open the installed app: {error}"));
                }
                let _ = ui.hide();
            }
            Stage::Ready | Stage::Failed(_) => start(&ui, &primary_text),
            Stage::Working => {}
        }
    });

    let weak = ui.as_weak();
    ui.on_secondary(move || {
        if let Some(ui) = weak.upgrade() {
            let _ = ui.hide();
        }
    });

    let weak = ui.as_weak();
    ui.show()?;
    frame::darken(ui.window());

    let refresh = slint::Timer::default();
    let seen = RefCell::new(false);
    refresh.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(200), move || {
        let finished = STATE.with_borrow(|state| matches!(state.stage, Stage::Done(_) | Stage::Failed(_)));
        if finished != seen.replace(finished) {
            if let Some(ui) = weak.upgrade() {
                render(&ui, &text);
            }
        }
    });

    slint::run_event_loop()
}

fn start(ui: &SetupWindow, text: &Localizer) {
    let (desktop, startup) = STATE.with_borrow_mut(|state| {
        state.stage = Stage::Working;
        (state.desktop, state.startup)
    });
    render(ui, text);
    finish_in_background(ui.as_weak(), desktop, startup);
}

fn finish_in_background(ui: Weak<SetupWindow>, desktop: bool, startup: bool) {
    std::thread::spawn(move || {
        InstanceGuard::close_running();
        let result = installer::install(VERSION, desktop, startup);
        if let Err(error) = &result {
            log::error(&format!("Installation failed: {error}"));
        }
        let _ = ui.upgrade_in_event_loop(move |_| {
            STATE.with_borrow_mut(|state| {
                state.stage = match result {
                    Ok(path) => Stage::Done(path),
                    Err(error) => Stage::Failed(error),
                };
            });
        });
    });
}

fn render(ui: &SetupWindow, text: &Localizer) {
    STATE.with_borrow(|state| {
        let done = matches!(state.stage, Stage::Done(_));
        let working = matches!(state.stage, Stage::Working);
        let status = match &state.stage {
            Stage::Ready => String::new(),
            Stage::Working => text.get("setup.working"),
            Stage::Done(path) => text.format("setup.done", &[&path.parent().map(|folder| folder.display().to_string()).unwrap_or_default()]),
            Stage::Failed(error) => text.format("setup.failed", &[error]),
        };

        ui.set_content(SetupText {
            title: text.get("setup.title").into(),
            subtitle: text.format("setup.subtitle", &[VERSION]).into(),
            status: status.into(),
            problem: matches!(state.stage, Stage::Failed(_)),
            primary: text.get(if done { "setup.open" } else { "setup.install" }).into(),
            secondary: text.get(if done { "setup.close" } else { "settings.cancel" }).into(),
            busy: working,
        });

        let options = if done {
            Vec::new()
        } else {
            vec![
                option(text, "setup.desktop", state.desktop),
                option(text, "setup.startup", state.startup),
            ]
        };
        if let Some(model) = option_rows::update(ui.get_options(), options) {
            ui.set_options(model);
        }
    });
}

fn option(text: &Localizer, key: &str, checked: bool) -> SetupOption {
    SetupOption { title: text.get(key).into(), description: text.get(&format!("{key}.description")).into(), checked }
}
