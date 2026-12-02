use serde::{Deserialize, Serialize};
use slah_core::log;
use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};

use crate::{journal, powershell};

const JOURNAL: &str = "traffic-journal.json";
const PREFIX: &str = "slahManager-";
const UPLOAD_LIMIT: u64 = 2_000_000;
const DELIVERY_KEY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization";
const DELIVERY_VALUE: &str = "DOPercentageMaxBackgroundBandwidth";
const DELIVERY_WHILE_PLAYING: u32 = 10;
const APPS: [&str; 12] = [
    "qbittorrent.exe", "utorrent.exe", "bittorrent.exe", "transmission-qt.exe", "deluge.exe", "tixati.exe", "biglybt.exe",
    "OneDrive.exe", "GoogleDriveFS.exe", "Dropbox.exe", "MEGAsync.exe", "YandexDisk2.exe",
];

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Journal {
    delivery_percent: Option<u32>,
}

#[derive(Default)]
pub struct TrafficBooster {
    applied: bool,
}

impl TrafficBooster {
    pub fn is_applied(&self) -> bool {
        self.applied
    }

    pub fn apply(&mut self) -> Result<(), String> {
        if self.applied {
            return Ok(());
        }
        journal::save(JOURNAL, &Journal { delivery_percent: read_delivery() });
        self.applied = true;
        let apps = APPS.iter().map(|app| app.to_string()).collect::<Vec<_>>();
        let script = format!(
            "{} foreach ($app in {}) {{ New-NetQosPolicy -Name ({} + $app) -AppPathNameMatchCondition $app -ThrottleRateActionBitsPerSecond {UPLOAD_LIMIT} -NetworkProfile All | Out-Null }}",
            remove_script(),
            powershell::array(&apps),
            powershell::quote(PREFIX)
        );
        powershell::run(&script)?;
        write_delivery(Some(DELIVERY_WHILE_PLAYING));
        Ok(())
    }

    pub fn restore(&mut self) {
        let saved = journal::load::<Journal>(JOURNAL);
        if saved.is_none() && !self.applied {
            return;
        }
        self.applied = false;
        if let Err(error) = powershell::run(&remove_script()) {
            log::error(&format!("Could not remove QoS policies: {error}"));
        }
        if let Some(saved) = saved {
            write_delivery(saved.delivery_percent);
            journal::delete(JOURNAL);
        }
    }
}

fn remove_script() -> String {
    format!(
        "Get-NetQosPolicy -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -like {} }} | Remove-NetQosPolicy -Confirm:$false;",
        powershell::quote(&format!("{PREFIX}*"))
    )
}

fn read_delivery() -> Option<u32> {
    RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(DELIVERY_KEY).ok()?.get_value::<u32, _>(DELIVERY_VALUE).ok()
}

fn write_delivery(value: Option<u32>) {
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    let result = match value {
        Some(percent) => root.create_subkey(DELIVERY_KEY).and_then(|(key, _)| key.set_value(DELIVERY_VALUE, &percent)),
        None => match root.open_subkey_with_flags(DELIVERY_KEY, KEY_READ | KEY_WRITE) {
            Ok(key) => key.delete_value(DELIVERY_VALUE).or(Ok(())),
            Err(_) => Ok(()),
        },
    };
    if let Err(error) = result {
        log::error(&format!("Delivery Optimization bandwidth change failed: {error}"));
    }
}
