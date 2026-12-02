use serde::{Deserialize, Serialize};
use slah_core::log;

use super::nvapi;
use crate::journal;

const JOURNAL: &str = "vibrance-journal.json";
const NEUTRAL_PERCENT: i32 = 50;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    vendor: String,
    key: String,
    raw: i32,
}

#[derive(Default)]
pub struct VibranceBooster {
    applied_percent: Option<i32>,
}

impl VibranceBooster {
    pub fn applied_percent(&self) -> Option<i32> {
        self.applied_percent
    }

    pub fn is_applied(&self) -> bool {
        self.applied_percent.is_some()
    }

    pub fn screen_percent() -> Option<i32> {
        nvapi::displays().into_iter().find_map(|(_, handle)| nvapi::read(handle)).map(|info| percent(info.current, info.default))
    }

    pub fn apply(&mut self, level: i32) -> bool {
        if self.applied_percent == Some(level) {
            return true;
        }
        if self.is_applied() {
            self.restore();
        }
        let targets: Vec<(String, isize, nvapi::VibranceInfo)> =
            nvapi::displays().into_iter().filter_map(|(name, handle)| nvapi::read(handle).map(|info| (name, handle, info))).collect();
        if targets.is_empty() {
            return false;
        }
        let entries: Vec<Entry> = targets.iter().map(|(name, _, info)| Entry { vendor: "nvidia".to_string(), key: name.clone(), raw: info.current }).collect();
        journal::save(JOURNAL, &entries);

        let changed = targets
            .iter()
            .filter(|(_, handle, info)| {
                let raw = (level * info.default / NEUTRAL_PERCENT).clamp(info.min, info.max);
                nvapi::write(*handle, raw) && nvapi::read(*handle).is_some_and(|after| after.current == raw)
            })
            .count();
        if changed == 0 {
            self.restore();
            return false;
        }
        self.applied_percent = Some(level);
        log::info(&format!("Vibrance set to {level}% on {changed} display(s)"));
        true
    }

    pub fn restore(&mut self) {
        self.applied_percent = None;
        let Some(entries) = journal::load::<Vec<Entry>>(JOURNAL) else {
            return;
        };
        let displays = nvapi::displays();
        for entry in entries.iter().filter(|entry| entry.vendor == "nvidia") {
            let restored = displays.iter().find(|(name, _)| *name == entry.key).is_some_and(|(_, handle)| nvapi::write(*handle, entry.raw));
            if !restored {
                log::error(&format!("Could not restore vibrance on {}", entry.key));
            }
        }
        journal::delete(JOURNAL);
    }
}

fn percent(raw: i32, default: i32) -> i32 {
    if default == 0 { raw } else { raw * NEUTRAL_PERCENT / default }
}
