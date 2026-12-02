use super::GameProcess;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoostState {
    pub active: bool,
    pub games: Vec<GameProcess>,
    pub timer_milliseconds: Option<f64>,
    pub priority_applied: bool,
    pub power_applied: bool,
    pub power_blocked: bool,
    pub wifi_paused: bool,
    pub wifi_blocked: bool,
    pub traffic_limited: bool,
    pub traffic_blocked: bool,
    pub memory_freed_megabytes: Option<u64>,
    pub vibrance_percent: Option<i32>,
    pub vibrance_blocked: bool,
}
