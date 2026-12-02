use std::collections::HashMap;

use slah_core::boost::GameProcess;
use slah_core::log;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    BELOW_NORMAL_PRIORITY_CLASS, GetPriorityClass, HIGH_PRIORITY_CLASS, IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
    OpenProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, PROCESS_CREATION_FLAGS, ProcessPowerThrottling, SetPriorityClass,
    SetProcessInformation,
};

#[derive(Default)]
pub struct PriorityBooster {
    changed: HashMap<u32, Option<u32>>,
}

impl PriorityBooster {
    pub fn any_applied(&self) -> bool {
        self.changed.values().any(Option::is_some)
    }

    pub fn apply(&mut self, games: &[GameProcess]) {
        self.changed.retain(|id, _| games.iter().any(|game| game.id == *id));
        for game in games {
            if !self.changed.contains_key(&game.id) {
                let original = boost(game);
                self.changed.insert(game.id, original);
            }
        }
    }

    pub fn restore_all(&mut self) {
        for (id, original) in self.changed.drain() {
            let Some(priority) = original else {
                continue;
            };
            unsafe {
                if let Ok(handle) = OpenProcess(PROCESS_SET_INFORMATION, false, id) {
                    let _ = SetPriorityClass(handle, PROCESS_CREATION_FLAGS(priority));
                    let _ = CloseHandle(handle);
                }
            }
        }
    }
}

fn boost(game: &GameProcess) -> Option<u32> {
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, false, game.id).ok()?;
        let current = GetPriorityClass(handle);
        let raise = [NORMAL_PRIORITY_CLASS.0, BELOW_NORMAL_PRIORITY_CLASS.0, IDLE_PRIORITY_CLASS.0].contains(&current);
        let original = if raise && SetPriorityClass(handle, HIGH_PRIORITY_CLASS).is_ok() { Some(current) } else { None };

        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: 0,
        };
        if SetProcessInformation(handle, ProcessPowerThrottling, &state as *const _ as *const core::ffi::c_void, size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32).is_err() {
            log::info(&format!("Power throttling could not be disabled for {}", game.name));
        }
        let _ = CloseHandle(handle);
        original
    }
}
