use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "Win32_VideoController", rename_all = "PascalCase")]
pub struct VideoRow {
    pub name: Option<String>,
    pub driver_version: Option<String>,
    #[serde(rename = "PNPDeviceID")]
    pub pnp_device_id: Option<String>,
}
