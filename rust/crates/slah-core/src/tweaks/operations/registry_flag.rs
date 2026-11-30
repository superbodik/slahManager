use serde::Deserialize;

use super::Hive;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryFlagOperation {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub flag: String,
    pub flag_value: String,
}
