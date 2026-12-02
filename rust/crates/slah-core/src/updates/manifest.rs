use serde::Deserialize;

use super::AppRelease;
use crate::tweaks::TweakDefinition;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateManifest {
    pub schema: u32,
    pub issued: String,
    pub app: Option<AppRelease>,
    pub patches: Vec<TweakDefinition>,
}
