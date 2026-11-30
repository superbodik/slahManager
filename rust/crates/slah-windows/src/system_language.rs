use slah_core::localization::Language;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

const PRIMARY_RUSSIAN: u16 = 0x19;
const PRIMARY_UKRAINIAN: u16 = 0x22;
const PRIMARY_BELARUSIAN: u16 = 0x23;

pub fn preferred() -> Language {
    let primary = unsafe { GetUserDefaultUILanguage() } & 0x3FF;
    match primary {
        PRIMARY_RUSSIAN | PRIMARY_UKRAINIAN | PRIMARY_BELARUSIAN => Language::Russian,
        _ => Language::English,
    }
}
