use std::collections::HashMap;

use serde::Deserialize;

use super::operations::Operation;
use super::{Category, LocalizedText, Requirements, Risk};
use crate::localization::Localizer;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub category: Category,
    #[serde(default)]
    pub risk: Risk,
    #[serde(default)]
    pub reboot_required: bool,
    #[serde(default = "reversible_default")]
    pub reversible: bool,
    #[serde(default)]
    pub recommended: bool,
    #[serde(default)]
    pub profiles: Vec<String>,
    #[serde(default)]
    pub requirements: Requirements,
    #[serde(default)]
    pub operations: Vec<Operation>,
    #[serde(default)]
    pub translations: HashMap<String, LocalizedText>,
}

fn reversible_default() -> bool {
    true
}

impl TweakDefinition {
    pub fn display_name(&self, text: &Localizer) -> String {
        text.try_get(&format!("tweak.{}.name", self.id))
            .or_else(|| self.translations.get(text.language().code()).map(|entry| entry.name.clone()))
            .unwrap_or_else(|| self.name.clone())
    }

    pub fn display_description(&self, text: &Localizer) -> String {
        text.try_get(&format!("tweak.{}.description", self.id))
            .or_else(|| self.translations.get(text.language().code()).map(|entry| entry.description.clone()))
            .unwrap_or_else(|| self.description.clone())
    }
}
