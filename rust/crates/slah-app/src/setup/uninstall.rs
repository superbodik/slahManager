use std::cell::RefCell;
use std::rc::Rc;

use slah_core::localization::Localizer;
use slah_core::log;
use slah_windows::instance::InstanceGuard;
use slah_windows::installer;
use slint::{ComponentHandle};

use super::language;
use crate::{option_rows, SetupOption, SetupText, SetupWindow, frame};

#[derive(Clone)]
enum Stage {
    Ready,
    Working,
    Done(usize),
    Failed(String),
}

struct State {
    stage: Stage,
    revert: bool,
    remove_data: bool,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { stage: Stage::Ready, revert: true, remove_data: false }) };
}

pub fn run() -> Result<(), slint::PlatformError> {
    let ui = SetupWindow::new()?;
    let text = Rc::new(language::localizer());
    render(&ui, &text);

    let weak = ui.as_weak();
    let toggle_text = text.clone();
    ui.on_toggle(move |index| {
        STATE.with_borrow_mut(|state| match index {
            0 => state.revert = !state.revert,
            _ => state.remove_data = !state.remove_data,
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
            Stage::Done(_) => {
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

    slint::run_event_loop()?;

    if STATE.with_borrow(|state| matches!(state.stage, Stage::Done(_))) {
        if let Err(error) = installer::remove_files() {
            log::error(&format!("Could not remove the program folder: {error}"));
        }
    }
    Ok(())
}

fn start(ui: &SetupWindow, text: &Localizer) {
    let (revert, remove_data) = STATE.with_borrow_mut(|state| {
        state.stage = Stage::Working;
        (state.revert, state.remove_data)
    });
    render(ui, text);

    let running = text.get("uninstall.running");
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = if InstanceGuard::close_running() {
            installer::uninstall(revert, remove_data)
        } else {
            Err(running)
        };
        if let Err(error) = &result {
            log::error(&format!("Uninstall failed: {error}"));
        }
        let _ = weak.upgrade_in_event_loop(move |_| {
            STATE.with_borrow_mut(|state| {
                state.stage = match result {
                    Ok(failed) => Stage::Done(failed),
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
            Stage::Working => text.get("uninstall.working"),
            Stage::Done(0) => text.get("uninstall.done"),
            Stage::Done(failed) => text.format("uninstall.done.failed", &[&failed.to_string()]),
            Stage::Failed(error) => text.format("uninstall.failed", &[error]),
        };

        ui.set_content(SetupText {
            title: text.get("uninstall.title").into(),
            subtitle: text.get("uninstall.subtitle").into(),
            status: status.into(),
            problem: matches!(state.stage, Stage::Failed(_)) || matches!(state.stage, Stage::Done(failed) if failed > 0),
            primary: text.get(if done { "setup.close" } else { "uninstall.button" }).into(),
            secondary: if done { Default::default() } else { text.get("settings.cancel").into() },
            busy: working,
        });

        let options = if done {
            Vec::new()
        } else {
            vec![
                option(text, "uninstall.revert", state.revert),
                option(text, "uninstall.data", state.remove_data),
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
