use slah_core::log;
use windows::Win32::NetworkManagement::NetManagement::{NetUserSetInfo, USER_INFO_0, USER_INFO_1003, USER_INFO_1011};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use crate::elevation;

pub const PRESET_USER: &str = "Player";

pub fn can_personalize() -> bool {
    elevation::is_elevated() && std::env::var("USERNAME").is_ok_and(|name| name.eq_ignore_ascii_case(PRESET_USER))
}

pub fn personalize(name: &str, password: &str) -> Result<(), String> {
    let name = name.trim();

    if !password.is_empty() {
        let mut value = wide(password);
        let info = USER_INFO_1003 { usri1003_password: PWSTR(value.as_mut_ptr()) };
        set(1003, std::ptr::from_ref(&info).cast())?;
    }

    let mut full = wide(name);
    let info = USER_INFO_1011 { usri1011_full_name: PWSTR(full.as_mut_ptr()) };
    let _ = set(1011, std::ptr::from_ref(&info).cast());

    if !name.eq_ignore_ascii_case(PRESET_USER) {
        let mut renamed = wide(name);
        let info = USER_INFO_0 { usri0_name: PWSTR(renamed.as_mut_ptr()) };
        set(0, std::ptr::from_ref(&info).cast())?;
    }
    Ok(())
}

fn set(level: u32, buffer: *const u8) -> Result<(), String> {
    let user = HSTRING::from(PRESET_USER);
    let mut parameter = 0;
    let status = unsafe { NetUserSetInfo(PCWSTR::null(), &user, level, buffer, Some(&mut parameter)) };
    if status == 0 {
        return Ok(());
    }

    let message = format!("NetUserSetInfo level {level} failed with {status}, parameter {parameter}");
    log::error(&message);
    Err(message)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
