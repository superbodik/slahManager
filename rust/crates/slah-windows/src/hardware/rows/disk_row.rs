use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "MSFT_PhysicalDisk", rename_all = "PascalCase")]
pub struct DiskRow {
    pub friendly_name: Option<String>,
    pub media_type: Option<u16>,
    pub bus_type: Option<u16>,
    pub device_id: Option<String>,
}
