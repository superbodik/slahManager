use slah_core::log;
use slah_core::thermal::ThermalProfile;
use wmi::WMIConnection;

use super::rows::{AcerGamingFunction, ReadInput, ReadOutput, WriteInput, WriteOutput};
use crate::elevation;

const NAMESPACE: &str = "ROOT\\WMI";
const READ_SENSOR: u32 = 0x0001;
const SUPPORTED_PROFILES: u32 = 0x000A;
const CURRENT_PROFILE: u32 = 0x000B;

#[derive(Clone, Copy)]
pub enum Sensor {
    CpuTemperature = 0x01,
    CpuFan = 0x02,
    GpuFan = 0x06,
    GpuTemperature = 0x0A,
}

pub struct AcerGaming {
    connection: WMIConnection,
    path: String,
}

impl AcerGaming {
    pub fn open() -> Option<Self> {
        if !elevation::is_elevated() {
            return None;
        }
        let connection = WMIConnection::with_namespace_path(NAMESPACE).ok()?;
        let instance = connection.query::<AcerGamingFunction>().ok()?.into_iter().next()?;
        Some(Self { connection, path: instance.path })
    }

    pub fn read_sensor(&self, sensor: Sensor) -> Option<i32> {
        let value = self.read("GetGamingSysInfo", READ_SENSOR | ((sensor as u32) << 8))?;
        let reading = ((value >> 8) & 0xFFFF) as i32;
        let limit = match sensor {
            Sensor::CpuTemperature | Sensor::GpuTemperature => 125,
            Sensor::CpuFan | Sensor::GpuFan => 12_000,
        };
        (value & 0xFF == 0 && reading > 0 && reading <= limit).then_some(reading)
    }

    pub fn supported_profiles(&self) -> Vec<ThermalProfile> {
        let Some(value) = self.read("GetGamingMiscSetting", SUPPORTED_PROFILES).filter(|value| value & 0xFF == 0) else {
            return Vec::new();
        };
        let mask = (value >> 8) & 0xFF;
        ThermalProfile::ALL.into_iter().filter(|profile| mask & (1 << profile.code()) != 0).collect()
    }

    pub fn current_profile(&self) -> Option<ThermalProfile> {
        let value = self.read("GetGamingMiscSetting", CURRENT_PROFILE).filter(|value| value & 0xFF == 0)?;
        ThermalProfile::from_code(((value >> 8) & 0xFF) as u8)
    }

    pub fn set_profile(&self, profile: ThermalProfile) -> bool {
        let input = WriteInput { gm_input: (u64::from(profile.code()) << 8) | u64::from(CURRENT_PROFILE) };
        let accepted = match self.connection.exec_instance_method::<AcerGamingFunction, WriteOutput>(&self.path, "SetGamingMiscSetting", input) {
            Ok(output) => output.gm_output & 0xFF == 0,
            Err(error) => {
                log::error(&format!("Acer mode switch failed: {error}"));
                false
            }
        };
        log::info(&format!("Acer thermal profile {}: {}", profile.key(), if accepted { "accepted" } else { "refused" }));
        accepted
    }

    fn read(&self, method: &str, input: u32) -> Option<u64> {
        self.connection
            .exec_instance_method::<AcerGamingFunction, ReadOutput>(&self.path, method, ReadInput { gm_input: input })
            .ok()
            .map(|output| output.gm_output)
    }
}
