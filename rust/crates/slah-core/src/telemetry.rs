#[derive(Clone, Debug, Default)]
pub struct Telemetry {
    pub cpu_load: Option<f64>,
    pub cpu_temperature: Option<i32>,
    pub cpu_fan_rpm: Option<i32>,
    pub gpu_temperature: Option<i32>,
    pub gpu_load: Option<i32>,
    pub gpu_power_watts: Option<f64>,
    pub gpu_fan_rpm: Option<i32>,
    pub ram_used_gigabytes: f64,
    pub ram_total_gigabytes: f64,
    pub on_battery: bool,
    pub battery_percent: Option<i32>,
}
