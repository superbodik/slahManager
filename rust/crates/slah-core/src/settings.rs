use std::fs;

use serde::{Deserialize, Serialize};

use crate::localization::Language;
use crate::paths;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: Language,
    pub create_restore_point: bool,
    pub run_in_tray: bool,
    pub game_boost_enabled: bool,
    pub boost_timer_resolution: bool,
    pub boost_process_priority: bool,
    pub boost_cpu_power: bool,
    pub boost_pause_wifi_scan: bool,
    pub boost_limit_traffic: bool,
    pub boost_clean_memory: bool,
    pub cs2_vibrance: bool,
    pub cs2_vibrance_level: i32,
    pub custom_games: Vec<String>,
    pub active_preset: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            create_restore_point: true,
            run_in_tray: true,
            game_boost_enabled: false,
            boost_timer_resolution: true,
            boost_process_priority: true,
            boost_cpu_power: true,
            boost_pause_wifi_scan: false,
            boost_limit_traffic: false,
            boost_clean_memory: false,
            cs2_vibrance: false,
            cs2_vibrance_level: 80,
            custom_games: Vec::new(),
            active_preset: None,
        }
    }
}

impl Settings {
    pub fn load() -> Option<Self> {
        fs::read_to_string(paths::settings_file())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = paths::settings_file();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        fs::write(path, text)
    }
}
