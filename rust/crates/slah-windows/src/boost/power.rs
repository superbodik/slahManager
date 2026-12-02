use serde::{Deserialize, Serialize};
use slah_core::log;

use crate::{journal, power_api};

const JOURNAL: &str = "boost-journal.json";
const PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const PCI_EXPRESS: &str = "501a4d13-42af-4429-9fd1-a8218c268e20";
const USB: &str = "2a737441-1930-4402-8d77-b2bebba308a3";
const TARGETS: [(&str, &str, u32); 4] = [
    (PROCESSOR, "893dee8e-2bef-41e0-89c6-b55d0929964c", 100),
    (PROCESSOR, "0cc5b647-c1df-4637-891a-dec35c318583", 100),
    (PCI_EXPRESS, "ee12f906-d277-404b-b6da-e5fa1a576df5", 0),
    (USB, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", 0),
];

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    subgroup: String,
    setting: String,
    original_ac_value: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Journal {
    scheme: String,
    entries: Vec<Entry>,
}

#[derive(Default)]
pub struct PowerBooster {
    applied: bool,
}

impl PowerBooster {
    pub fn is_applied(&self) -> bool {
        self.applied
    }

    pub fn apply(&mut self) -> Result<(), String> {
        if self.applied {
            return Ok(());
        }
        let scheme = power_api::active_scheme()?;
        let mut entries = Vec::new();
        for (subgroup, setting, _) in TARGETS {
            let (group, id) = (power_api::parse(subgroup)?, power_api::parse(setting)?);
            if let Some(original) = power_api::read_ac(&scheme, &group, &id) {
                entries.push(Entry { subgroup: subgroup.to_string(), setting: setting.to_string(), original_ac_value: original });
            }
        }
        journal::save(JOURNAL, &Journal { scheme: guid_text(&scheme), entries });

        for (subgroup, setting, value) in TARGETS {
            let (group, id) = (power_api::parse(subgroup)?, power_api::parse(setting)?);
            if power_api::read_ac(&scheme, &group, &id).is_some() {
                if let Err(error) = power_api::write_ac(&scheme, &group, &id, value) {
                    self.restore();
                    return Err(error);
                }
            }
        }
        power_api::activate(&scheme);
        self.applied = true;
        Ok(())
    }

    pub fn restore(&mut self) {
        self.applied = false;
        let Some(saved) = journal::load::<Journal>(JOURNAL) else {
            return;
        };
        if let Ok(scheme) = power_api::parse(&saved.scheme) {
            for entry in &saved.entries {
                if let (Ok(group), Ok(id)) = (power_api::parse(&entry.subgroup), power_api::parse(&entry.setting)) {
                    if let Err(error) = power_api::write_ac(&scheme, &group, &id, entry.original_ac_value) {
                        log::error(&format!("Could not restore a power setting: {error}"));
                    }
                }
            }
        }
        if let Ok(active) = power_api::active_scheme() {
            power_api::activate(&active);
        }
        journal::delete(JOURNAL);
    }
}

fn guid_text(guid: &windows::core::GUID) -> String {
    format!("{guid:?}").to_ascii_lowercase()
}
