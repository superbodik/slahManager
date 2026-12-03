use std::rc::Rc;

use slint::{ComponentHandle, Weak};

use crate::context::AppContext;
use crate::{AppTray, AppWindow, frame};

pub fn render(tray_icon: &AppTray, context: &AppContext) {
    let text = context.text();
    tray_icon.set_open_text(text.get("tray.open").into());
    tray_icon.set_exit_text(text.get("tray.exit").into());
}

pub fn bind(tray_icon: &AppTray, ui: &AppWindow, context: &Rc<AppContext>) {
    render(tray_icon, context);

    let weak = ui.as_weak();
    tray_icon.on_open_requested(move || restore(&weak));
    tray_icon.on_exit_requested(|| {
        let _ = slint::quit_event_loop();
    });
}

pub fn restore(ui: &Weak<AppWindow>) {
    let Some(ui) = ui.upgrade() else {
        return;
    };
    if ui.show().is_err() {
        return;
    }
    ui.window().set_minimized(false);
    frame::darken(ui.window());
    frame::bring_to_front(ui.window());
}

pub fn handle_close(ui: &AppWindow, context: &Rc<AppContext>) {
    let context = context.clone();
    ui.window().on_close_requested(move || {
        let keep_running = {
            let settings = context.settings();
            settings.run_in_tray && settings.game_boost_enabled
        };
        if !keep_running {
            let _ = slint::quit_event_loop();
        }
        slint::CloseRequestResponse::HideWindow
    });
}
