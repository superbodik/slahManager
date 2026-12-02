use std::collections::HashMap;

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppRelease {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    pub notes: HashMap<String, String>,
}
