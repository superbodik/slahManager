use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "Win32_ComputerSystem", rename_all = "PascalCase")]
pub struct SystemRow {
    pub name: Option<String>,
    pub total_physical_memory: Option<u64>,
    #[serde(rename = "PCSystemType")]
    pub pc_system_type: Option<u16>,
}
