use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;

use crate::AppWindow;

pub fn darken(ui: &AppWindow) {
    with_handle(ui, slah_windows::window_theme::apply_dark_frame);
}

pub fn bring_to_front(ui: &AppWindow) {
    with_handle(ui, slah_windows::window_theme::bring_to_front);
}

fn with_handle(ui: &AppWindow, action: fn(isize)) {
    let window = ui.window().window_handle();
    let Ok(handle) = window.window_handle() else {
        return;
    };

    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        action(win32.hwnd.get());
    }
}
