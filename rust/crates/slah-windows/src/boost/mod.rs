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
