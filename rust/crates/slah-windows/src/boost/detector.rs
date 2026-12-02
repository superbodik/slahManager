use std::collections::HashSet;

use slah_core::boost::GameProcess;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsWindowVisible};
use windows::core::{BOOL, PWSTR};

use super::locations;

pub fn scan(custom_names: &[String]) -> Vec<GameProcess> {
    let custom: HashSet<String> = custom_names.iter().map(|name| locations::normalize_name(name).to_lowercase()).collect();
    let windowed = windowed_processes();
    let mut games = Vec::new();

    for (id, exe) in processes() {
        if id <= 4 {
            continue;
        }
        let name = locations::normalize_name(&exe);
        let path = image_path(id).unwrap_or_default();

        if custom.contains(&name.to_lowercase()) {
            games.push(GameProcess { id, name: format!("{name}.exe"), path });
            continue;
        }

        if !path.is_empty() && locations::is_library_path(&path) && !locations::is_excluded_name(&name) && windowed.contains(&id) {
            games.push(GameProcess { id, name: format!("{name}.exe"), path });
        }
    }

    games
}

fn processes() -> Vec<(u32, String)> {
    let mut list = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return list;
        };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let length = entry.szExeFile.iter().position(|unit| *unit == 0).unwrap_or(entry.szExeFile.len());
            list.push((entry.th32ProcessID, String::from_utf16_lossy(&entry.szExeFile[..length])));
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    list
}

fn image_path(id: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size);
        let _ = CloseHandle(handle);
        result.ok().map(|_| String::from_utf16_lossy(&buffer[..size as usize]))
    }
}

fn windowed_processes() -> HashSet<u32> {
    let mut set: HashSet<u32> = HashSet::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut set as *mut HashSet<u32> as isize));
    }
    set
}

unsafe extern "system" fn collect(window: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let set = &mut *(data.0 as *mut HashSet<u32>);
        let owned = GetWindow(window, GW_OWNER).map(|owner| !owner.is_invalid()).unwrap_or(false);
        if IsWindowVisible(window).as_bool() && !owned {
            let mut id = 0u32;
            GetWindowThreadProcessId(window, Some(&mut id));
            set.insert(id);
        }
    }
    BOOL(1)
}
