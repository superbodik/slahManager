use crate::settings::Settings;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoostOptions {
    pub enabled: bool,
    pub timer_resolution: bool,
    pub process_priority: bool,
    pub cpu_power: bool,
    pub pause_wifi_scan: bool,
    pub limit_traffic: bool,
    pub clean_memory: bool,
    pub cs2_vibrance: bool,
    pub vibrance_level: i32,
    pub custom_games: Vec<String>,
}

impl BoostOptions {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            enabled: settings.game_boost_enabled,
            timer_resolution: settings.boost_timer_resolution,
            process_priority: settings.boost_process_priority,
            cpu_power: settings.boost_cpu_power,
            pause_wifi_scan: settings.boost_pause_wifi_scan,
            limit_traffic: settings.boost_limit_traffic,
            clean_memory: settings.boost_clean_memory,
            cs2_vibrance: settings.cs2_vibrance,
            vibrance_level: settings.cs2_vibrance_level,
            custom_games: settings.custom_games.clone(),
        }
    }
}
