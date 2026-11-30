use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;

use crate::AppWindow;

pub fn darken(ui: &AppWindow) {
    let window = ui.window().window_handle();
    let Ok(handle) = window.window_handle() else {
        return;
    };

    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        slah_windows::window_theme::apply_dark_frame(win32.hwnd.get());
    }
}
