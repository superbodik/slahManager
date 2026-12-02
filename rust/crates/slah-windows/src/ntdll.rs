use core::ffi::c_void;

#[link(name = "ntdll")]
unsafe extern "system" {
    pub fn NtQueryTimerResolution(coarsest: *mut u32, finest: *mut u32, current: *mut u32) -> i32;
    pub fn NtSetTimerResolution(desired: u32, set: u8, current: *mut u32) -> i32;
    pub fn NtQuerySystemInformation(class: i32, information: *mut c_void, length: u32, returned: *mut u32) -> i32;
    pub fn NtSetSystemInformation(class: i32, information: *mut c_void, length: u32) -> i32;
}
