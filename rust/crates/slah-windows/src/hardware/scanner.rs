use slah_core::hardware::{DeviceKind, Gpu, HardwareProfile, StorageKind};
use wmi::WMIConnection;

use super::classify;
use super::rows::{BatteryRow, DiskRow, OsRow, ProcessorRow, SystemRow, VideoRow};

const STORAGE_NAMESPACE: &str = "ROOT\\Microsoft\\Windows\\Storage";
const MOBILE_SYSTEM: u16 = 2;
const GIGABYTE: f64 = 1_073_741_824.0;

pub fn scan() -> HardwareProfile {
    let connection = WMIConnection::new().ok();

    let processor = connection
        .as_ref()
        .and_then(|wmi| wmi.query::<ProcessorRow>().ok())
        .and_then(|rows| rows.into_iter().next());

    let system = connection
        .as_ref()
        .and_then(|wmi| wmi.query::<SystemRow>().ok())
        .and_then(|rows| rows.into_iter().next());

    let os = connection
        .as_ref()
        .and_then(|wmi| wmi.query::<OsRow>().ok())
        .and_then(|rows| rows.into_iter().next());

    let has_battery = connection
        .as_ref()
        .and_then(|wmi| wmi.query::<BatteryRow>().ok())
        .map(|rows| !rows.is_empty())
        .unwrap_or(false);

    let gpus = connection
        .as_ref()
        .and_then(|wmi| wmi.query::<VideoRow>().ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let name = row.name?;
            let vendor = classify::vendor(&name, row.pnp_device_id.as_deref().unwrap_or_default());
            if name.to_ascii_lowercase().contains("basic display") || name.to_ascii_lowercase().contains("virtual") {
                return None;
            }
            Some(Gpu {
                discrete: classify::is_discrete(&name, vendor),
                name,
                vendor,
                driver_version: row.driver_version.unwrap_or_default(),
            })
        })
        .collect();

    let disk = WMIConnection::with_namespace_path(STORAGE_NAMESPACE)
        .ok()
        .and_then(|wmi| wmi.query::<DiskRow>().ok())
        .and_then(|rows| {
            rows.into_iter()
                .min_by_key(|row| row.device_id.as_deref().and_then(|id| id.parse::<u32>().ok()).unwrap_or(u32::MAX))
        });

    let laptop = has_battery || system.as_ref().and_then(|row| row.pc_system_type) == Some(MOBILE_SYSTEM);

    HardwareProfile {
        machine_name: system.as_ref().and_then(|row| row.name.clone()).unwrap_or_default(),
        device: if laptop { DeviceKind::Laptop } else { DeviceKind::Desktop },
        os_name: os.as_ref().and_then(|row| row.caption.clone()).unwrap_or_default().replace("Microsoft ", "").replace("Майкрософт ", ""),
        os_build: os.as_ref().and_then(|row| row.build_number.as_deref()).and_then(|text| text.parse().ok()).unwrap_or(0),
        cpu_name: processor.as_ref().map(|row| row.name.trim().to_string()).unwrap_or_default(),
        cores: processor.as_ref().map(|row| row.number_of_cores).unwrap_or(0),
        threads: processor.as_ref().map(|row| row.number_of_logical_processors).unwrap_or(0),
        memory_gigabytes: system.as_ref().and_then(|row| row.total_physical_memory).map(|bytes| bytes as f64 / GIGABYTE).unwrap_or(0.0),
        storage: disk.as_ref().map(|row| classify::storage(row.media_type, row.bus_type)).unwrap_or(StorageKind::Unknown),
        storage_model: disk.and_then(|row| row.friendly_name).unwrap_or_default(),
        gpus,
    }
}
