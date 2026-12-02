use slah_core::telemetry::Telemetry;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

use super::nvidia_smi;
use crate::acer::{AcerGaming, Sensor};

const GIGABYTE: f64 = 1_073_741_824.0;

#[derive(Default)]
pub struct TelemetryReader {
    last_idle: u64,
    last_total: u64,
}

impl TelemetryReader {
    pub fn read(&mut self) -> Telemetry {
        let mut memory = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        let mut power = SYSTEM_POWER_STATUS::default();

        unsafe {
            let _ = GlobalMemoryStatusEx(&mut memory);
            let _ = GetSystemPowerStatus(&mut power);
        }

        let gpu = nvidia_smi::read();
        let acer = AcerGaming::open();
        let sensor = |sensor: Sensor| acer.as_ref().and_then(|acer| acer.read_sensor(sensor));

        Telemetry {
            cpu_load: self.cpu_load(),
            cpu_temperature: sensor(Sensor::CpuTemperature),
            cpu_fan_rpm: sensor(Sensor::CpuFan),
            gpu_temperature: gpu.as_ref().and_then(|reading| reading.temperature).or_else(|| sensor(Sensor::GpuTemperature)),
            gpu_load: gpu.as_ref().and_then(|reading| reading.load),
            gpu_power_watts: gpu.as_ref().and_then(|reading| reading.power_watts),
            gpu_fan_rpm: sensor(Sensor::GpuFan),
            ram_used_gigabytes: (memory.ullTotalPhys - memory.ullAvailPhys) as f64 / GIGABYTE,
            ram_total_gigabytes: memory.ullTotalPhys as f64 / GIGABYTE,
            on_battery: power.ACLineStatus == 0,
            battery_percent: (power.BatteryLifePercent <= 100).then_some(power.BatteryLifePercent as i32),
        }
    }

    fn cpu_load(&mut self) -> Option<f64> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();

        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };

        let idle = merge(idle);
        let total = merge(kernel) + merge(user);
        let first = self.last_total == 0;
        let delta_total = total.saturating_sub(self.last_total);
        let delta_idle = idle.saturating_sub(self.last_idle);
        self.last_idle = idle;
        self.last_total = total;

        if first || delta_total == 0 {
            return None;
        }

        Some((100.0 * (delta_total - delta_idle.min(delta_total)) as f64 / delta_total as f64).clamp(0.0, 100.0))
    }
}

fn merge(time: FILETIME) -> u64 {
    ((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64
}
