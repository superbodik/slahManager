use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "Win32_Processor", rename_all = "PascalCase")]
pub struct ProcessorRow {
    pub name: String,
    pub number_of_cores: u32,
    pub number_of_logical_processors: u32,
}
