use windows::Win32::System::SystemInformation::GetLocalTime;

pub fn now() -> String {
    let time = unsafe { GetLocalTime() };
    format!("{:02}.{:02}.{} {:02}:{:02}", time.wDay, time.wMonth, time.wYear, time.wHour, time.wMinute)
}
