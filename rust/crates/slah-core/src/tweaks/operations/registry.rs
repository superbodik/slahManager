use serde::Deserialize;

use super::{Hive, RegistryKind};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryOperation {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub kind: RegistryKind,
    pub value: serde_json::Value,
    #[serde(default)]
    pub default_value: Option<serde_json::Value>,
}
