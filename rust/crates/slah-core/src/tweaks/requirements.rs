use serde::Deserialize;

use super::Availability;
use crate::hardware::{DeviceKind, GpuVendor, HardwareProfile, StorageKind};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Requirements {
    pub min_build: Option<u32>,
    pub discrete_gpu: Option<bool>,
    pub gpu_vendors: Vec<String>,
    pub device_kinds: Vec<String>,
    pub storage_kinds: Vec<String>,
}

impl Requirements {
    pub fn evaluate(&self, hardware: &HardwareProfile) -> Availability {
        if let Some(build) = self.min_build {
            if hardware.os_build < build {
                return Availability::blocked("requirement.build", build.to_string());
            }
        }

        if self.discrete_gpu == Some(true) && !hardware.has_discrete_gpu() {
            return Availability::blocked("requirement.discreteGpu", String::new());
        }

        if !self.gpu_vendors.is_empty() {
            let wanted: Vec<GpuVendor> = self.gpu_vendors.iter().filter_map(|name| vendor(name)).collect();
            if !hardware.gpus.iter().any(|gpu| wanted.contains(&gpu.vendor)) {
                let names = self.gpu_vendors.iter().map(|name| name.to_uppercase()).collect::<Vec<_>>().join(" / ");
                return Availability::blocked("requirement.gpuVendor", names);
            }
        }

        if self.device_kinds.len() == 1 {
            let wanted = self.device_kinds[0].to_ascii_lowercase();
            let actual = match hardware.device {
                DeviceKind::Laptop => "laptop",
                DeviceKind::Desktop => "desktop",
            };
            if wanted != actual {
                return Availability::blocked(&format!("requirement.device.{wanted}"), String::new());
            }
        }

        if !self.storage_kinds.is_empty() {
            let actual = match hardware.storage {
                StorageKind::Nvme => "nvme",
                StorageKind::Ssd => "ssd",
                StorageKind::Hdd => "hdd",
                StorageKind::Unknown => "unknown",
            };
            if !self.storage_kinds.iter().any(|kind| kind.eq_ignore_ascii_case(actual)) {
                return Availability::blocked("requirement.storage", String::new());
            }
        }

        Availability::open()
    }
}

fn vendor(name: &str) -> Option<GpuVendor> {
    match name.to_ascii_lowercase().as_str() {
        "nvidia" => Some(GpuVendor::Nvidia),
        "amd" => Some(GpuVendor::Amd),
        "intel" => Some(GpuVendor::Intel),
        _ => None,
    }
}
