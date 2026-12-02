use slah_core::log;
use windows::Win32::NetworkManagement::IpHelper::{GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::WinSock::AF_UNSPEC;

use crate::{journal, process};

const JOURNAL: &str = "wifi-journal.json";
const WIRELESS: u32 = 71;

#[derive(Default)]
pub struct WifiBooster {
    applied: bool,
}

impl WifiBooster {
    pub fn is_applied(&self) -> bool {
        self.applied
    }

    pub fn apply(&mut self) -> bool {
        if self.applied {
            return true;
        }
        let connected = wireless_interfaces();
        if connected.is_empty() {
            return true;
        }
        journal::save(JOURNAL, &connected);
        let paused: Vec<String> = connected.into_iter().filter(|name| set_autoconfig(name, false)).collect();
        if paused.is_empty() {
            journal::delete(JOURNAL);
            return false;
        }
        journal::save(JOURNAL, &paused);
        self.applied = true;
        true
    }

    pub fn restore(&mut self) {
        self.applied = false;
        let Some(interfaces) = journal::load::<Vec<String>>(JOURNAL) else {
            return;
        };
        for name in &interfaces {
            set_autoconfig(name, true);
        }
        journal::delete(JOURNAL);
    }
}

fn set_autoconfig(name: &str, enabled: bool) -> bool {
    let value = if enabled { "enabled=yes" } else { "enabled=no" };
    let interface = format!("interface={name}");
    match process::run("netsh.exe", &["wlan", "set", "autoconfig", value, &interface]) {
        Ok(output) if output.code == 0 => true,
        Ok(output) => {
            log::error(&format!("netsh could not change Wi-Fi scanning on {name}: {}", output.stdout.trim()));
            false
        }
        Err(error) => {
            log::error(&format!("Wi-Fi scanning change failed on {name}: {error}"));
            false
        }
    }
}

fn wireless_interfaces() -> Vec<String> {
    let mut names = Vec::new();
    unsafe {
        let mut size = 16_384u32;
        let mut buffer = vec![0u8; size as usize];
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
        let mut status = GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        if status == 111 {
            buffer = vec![0u8; size as usize];
            status = GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        }
        if status != 0 {
            return names;
        }
        let mut current = buffer.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !current.is_null() {
            let adapter = &*current;
            if adapter.IfType == WIRELESS && adapter.OperStatus == IfOperStatusUp {
                if let Ok(name) = adapter.FriendlyName.to_string() {
                    names.push(name);
                }
            }
            current = adapter.Next;
        }
    }
    names
}
