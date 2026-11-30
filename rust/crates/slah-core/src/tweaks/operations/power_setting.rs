use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerSettingOperation {
    pub subgroup_guid: String,
    pub setting_guid: String,
    #[serde(default)]
    pub ac_value: Option<u32>,
    #[serde(default)]
    pub dc_value: Option<u32>,
    #[serde(default)]
    pub default_ac_value: Option<u32>,
    #[serde(default)]
    pub default_dc_value: Option<u32>,
}
