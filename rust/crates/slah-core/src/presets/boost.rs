use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BoostPreset {
    pub enabled: bool,
    pub timer_resolution: bool,
    pub process_priority: bool,
    pub cpu_power: bool,
    pub pause_wifi_scan: bool,
    pub limit_traffic: bool,
    pub clean_memory: bool,
    pub cs2_vibrance: bool,
}
