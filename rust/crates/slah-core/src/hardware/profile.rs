use super::{DeviceKind, Gpu, StorageKind};

#[derive(Clone, Debug)]
pub struct HardwareProfile {
    pub machine_name: String,
    pub device: DeviceKind,
    pub os_name: String,
    pub os_build: u32,
    pub cpu_name: String,
    pub cores: u32,
    pub threads: u32,
    pub memory_gigabytes: f64,
    pub storage: StorageKind,
    pub storage_model: String,
    pub gpus: Vec<Gpu>,
}

impl HardwareProfile {
    pub fn primary_gpu(&self) -> Option<&Gpu> {
        self.gpus.iter().find(|gpu| gpu.discrete).or_else(|| self.gpus.first())
    }

    pub fn has_discrete_gpu(&self) -> bool {
        self.gpus.iter().any(|gpu| gpu.discrete)
    }
}
