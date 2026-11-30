mod boost;
mod preset;

pub use boost::BoostPreset;
pub use preset::Preset;

const PRESETS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Presets/presets.json"));

pub fn load() -> Vec<Preset> {
    serde_json::from_str(PRESETS).unwrap_or_default()
}
