use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "Win32_OperatingSystem", rename_all = "PascalCase")]
pub struct OsRow {
    pub caption: Option<String>,
    pub build_number: Option<String>,
}
