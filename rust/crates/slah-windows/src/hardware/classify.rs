use slah_core::hardware::{GpuVendor, StorageKind};

const BUS_NVME: u16 = 17;
const MEDIA_HDD: u16 = 3;
const MEDIA_SSD: u16 = 4;

pub fn vendor(name: &str, pnp: &str) -> GpuVendor {
    let pnp = pnp.to_ascii_uppercase();
    let name = name.to_ascii_lowercase();

    if pnp.contains("VEN_10DE") || name.contains("nvidia") {
        GpuVendor::Nvidia
    } else if pnp.contains("VEN_1002") || name.contains("amd") || name.contains("radeon") {
        GpuVendor::Amd
    } else if pnp.contains("VEN_8086") || name.contains("intel") {
        GpuVendor::Intel
    } else {
        GpuVendor::Unknown
    }
}

pub fn is_discrete(name: &str, vendor: GpuVendor) -> bool {
    let name = name.to_ascii_lowercase();
    match vendor {
        GpuVendor::Nvidia => true,
        GpuVendor::Amd => name.contains(" rx ") || name.contains("rx ") || name.contains("pro w") || name.contains("vega 56") || name.contains("vega 64"),
        GpuVendor::Intel => name.contains("arc") && !name.contains("graphics"),
        GpuVendor::Unknown => false,
    }
}

pub fn storage(media_type: Option<u16>, bus_type: Option<u16>) -> StorageKind {
    match (bus_type, media_type) {
        (Some(BUS_NVME), _) => StorageKind::Nvme,
        (_, Some(MEDIA_SSD)) => StorageKind::Ssd,
        (_, Some(MEDIA_HDD)) => StorageKind::Hdd,
        _ => StorageKind::Unknown,
    }
}
