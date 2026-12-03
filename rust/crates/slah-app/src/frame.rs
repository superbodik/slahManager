use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn darken(window: &slint::Window) {
    with_handle(window, slah_windows::window_theme::apply_dark_frame);
}

pub fn bring_to_front(window: &slint::Window) {
    with_handle(window, slah_windows::window_theme::bring_to_front);
}

fn with_handle(window: &slint::Window, action: fn(isize)) {
    let window = window.window_handle();
    let Ok(handle) = window.window_handle() else {
        return;
    };

    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        action(win32.hwnd.get());
    }
}
