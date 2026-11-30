use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename = "Win32_Battery", rename_all = "PascalCase")]
pub struct BatteryRow {
    pub name: Option<String>,
}
