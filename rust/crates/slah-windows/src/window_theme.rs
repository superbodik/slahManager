use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
};

const CAPTION: u32 = 0x0007_0707;
const BORDER: u32 = 0x001D_1D1D;
const TEXT: u32 = 0x00EC_ECEC;

pub fn apply_dark_frame(handle: isize) {
    let window = HWND(handle as *mut core::ffi::c_void);
    let enabled: i32 = 1;

    unsafe {
        let _ = DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, &enabled as *const _ as *const _, 4);
        let _ = DwmSetWindowAttribute(window, DWMWA_CAPTION_COLOR, &CAPTION as *const _ as *const _, 4);
        let _ = DwmSetWindowAttribute(window, DWMWA_BORDER_COLOR, &BORDER as *const _ as *const _, 4);
        let _ = DwmSetWindowAttribute(window, DWMWA_TEXT_COLOR, &TEXT as *const _ as *const _, 4);
    }
}

pub fn bring_to_front(handle: isize) {
    unsafe {
        let _ = SetForegroundWindow(HWND(handle as *mut core::ffi::c_void));
    }
}
