use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::System::Power::{
    PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex, PowerSetActiveScheme, PowerWriteACValueIndex,
    PowerWriteDCValueIndex,
};
use windows::core::GUID;

pub fn parse(text: &str) -> Result<GUID, String> {
    GUID::try_from(text).map_err(|_| format!("Bad GUID {text}"))
}

pub fn active_scheme() -> Result<GUID, String> {
    unsafe {
        let mut pointer: *mut GUID = std::ptr::null_mut();
        let status = PowerGetActiveScheme(None, &mut pointer);
        if status.0 != 0 || pointer.is_null() {
            return Err(format!("PowerGetActiveScheme failed with {}", status.0));
        }
        let scheme = *pointer;
        let _ = LocalFree(Some(HLOCAL(pointer as *mut core::ffi::c_void)));
        Ok(scheme)
    }
}

pub fn read_ac(scheme: &GUID, subgroup: &GUID, setting: &GUID) -> Option<u32> {
    let mut value = 0u32;
    let status = unsafe { PowerReadACValueIndex(None, Some(scheme), Some(subgroup), Some(setting), &mut value) };
    (status.0 == 0).then_some(value)
}

pub fn read_dc(scheme: &GUID, subgroup: &GUID, setting: &GUID) -> Option<u32> {
    let mut value = 0u32;
    let status = unsafe { PowerReadDCValueIndex(None, Some(scheme), Some(subgroup), Some(setting), &mut value) };
    (status == 0).then_some(value)
}

pub fn write_ac(scheme: &GUID, subgroup: &GUID, setting: &GUID, value: u32) -> Result<(), String> {
    let status = unsafe { PowerWriteACValueIndex(None, scheme, Some(subgroup), Some(setting), value) };
    if status.0 == 0 { Ok(()) } else { Err(format!("PowerWriteACValueIndex failed with {}", status.0)) }
}

pub fn write_dc(scheme: &GUID, subgroup: &GUID, setting: &GUID, value: u32) -> Result<(), String> {
    let status = unsafe { PowerWriteDCValueIndex(None, scheme, Some(subgroup), Some(setting), value) };
    if status == 0 { Ok(()) } else { Err(format!("PowerWriteDCValueIndex failed with {status}")) }
}

pub fn activate(scheme: &GUID) {
    unsafe {
        let _ = PowerSetActiveScheme(None, Some(scheme));
    }
}
