use std::collections::HashMap;

use serde::Deserialize;

use super::BoostPreset;
use crate::localization::Localizer;
use crate::tweaks::LocalizedText;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub tweaks: Vec<String>,
    #[serde(default)]
    pub boost: Option<BoostPreset>,
    #[serde(default)]
    pub thermal_profile: Option<String>,
    #[serde(default)]
    pub translations: HashMap<String, LocalizedText>,
}

impl Preset {
    pub fn text<'a>(&'a self, localizer: &Localizer) -> Option<&'a LocalizedText> {
        self.translations.get(localizer.language().code()).or_else(|| self.translations.get("en"))
    }
}
