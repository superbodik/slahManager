mod detector;
mod locations;
mod memory;
mod nvapi;
mod power;
mod priority;
mod service;
mod timer;
mod traffic;
mod vibrance;
mod wifi;

pub use locations::normalize_name;
pub use service::BoostService;
pub use vibrance::VibranceBooster;

pub fn restore_leftovers() {
    power::PowerBooster::default().restore();
    wifi::WifiBooster::default().restore();
    traffic::TrafficBooster::default().restore();
    vibrance::VibranceBooster::default().restore();
}
