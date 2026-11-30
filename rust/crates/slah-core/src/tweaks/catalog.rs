use std::collections::HashSet;

use super::{Category, TweakDefinition};

const FILES: [&str; 6] = [
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/gaming.json")),
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/input.json")),
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/network.json")),
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/performance.json")),
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/privacy.json")),
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Tweaks/debloat.json")),
];

pub struct Catalog {
    tweaks: Vec<TweakDefinition>,
}

impl Catalog {
    pub fn load() -> Self {
        let mut seen = HashSet::new();
        let tweaks = FILES
            .iter()
            .filter_map(|text| serde_json::from_str::<Vec<TweakDefinition>>(text).ok())
            .flatten()
            .filter(|tweak| seen.insert(tweak.id.clone()))
            .collect();
        Self { tweaks }
    }

    pub fn all(&self) -> &[TweakDefinition] {
        &self.tweaks
    }

    pub fn in_category(&self, category: Category) -> impl Iterator<Item = &TweakDefinition> {
        self.tweaks.iter().filter(move |tweak| tweak.category == category)
    }

    pub fn find(&self, id: &str) -> Option<&TweakDefinition> {
        self.tweaks.iter().find(|tweak| tweak.id == id)
    }
}
