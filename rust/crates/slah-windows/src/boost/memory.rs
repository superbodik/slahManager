use std::time::{Duration, Instant};

use slah_core::log;

use crate::{ntdll, privilege};

const MEMORY_LIST_CLASS: i32 = 80;
const PURGE_STANDBY: i32 = 4;
const SLOTS: usize = 22;
const LOW_FREE: u64 = 256 << 20;
const MIN_STANDBY: u64 = 1 << 30;
const MIN_INTERVAL: Duration = Duration::from_secs(300);

#[derive(Default)]
pub struct MemoryBooster {
    privilege: Option<bool>,
    last: Option<Instant>,
    freed: u64,
    purges: u32,
}

impl MemoryBooster {
    pub fn freed_megabytes(&self) -> Option<u64> {
        (self.purges > 0).then_some(self.freed >> 20)
    }

    pub fn purge(&mut self) -> bool {
        if !self.ensure_privilege() {
            return false;
        }
        let before = read();
        let mut command = PURGE_STANDBY;
        let status = unsafe { ntdll::NtSetSystemInformation(MEMORY_LIST_CLASS, &mut command as *mut i32 as *mut core::ffi::c_void, 4) };
        self.last = Some(Instant::now());
        if status != 0 {
            log::error(&format!("Standby list purge failed with status 0x{status:08X}"));
            return false;
        }
        if let (Some(before), Some(after)) = (before, read()) {
            self.freed += after.0.saturating_sub(before.0);
        }
        self.purges += 1;
        true
    }

    pub fn purge_if_low(&mut self) -> bool {
        if self.last.is_some_and(|last| last.elapsed() < MIN_INTERVAL) || !self.ensure_privilege() {
            return false;
        }
        matches!(read(), Some((free, standby)) if free < LOW_FREE && standby > MIN_STANDBY) && self.purge()
    }

    pub fn reset(&mut self) {
        self.last = None;
        self.freed = 0;
        self.purges = 0;
    }

    fn ensure_privilege(&mut self) -> bool {
        *self.privilege.get_or_insert_with(|| {
            let enabled = privilege::enable("SeProfileSingleProcessPrivilege");
            if !enabled {
                log::error("The memory list privilege is not available");
            }
            enabled
        })
    }
}

fn read() -> Option<(u64, u64)> {
    let mut buffer = [0usize; SLOTS];
    let mut returned = 0u32;
    let status = unsafe {
        ntdll::NtQuerySystemInformation(MEMORY_LIST_CLASS, buffer.as_mut_ptr() as *mut core::ffi::c_void, (SLOTS * size_of::<usize>()) as u32, &mut returned)
    };
    if status != 0 {
        return None;
    }
    let page = 4096u64;
    let free = (buffer[0] as u64 + buffer[1] as u64) * page;
    let standby: u64 = buffer[5..13].iter().map(|count| *count as u64).sum::<u64>() * page;
    Some((free, standby))
}
