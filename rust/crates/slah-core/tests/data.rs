use slah_core::presets;
use slah_core::tweaks::Catalog;

#[test]
fn every_tweak_file_parses() {
    let files = [
        include_str!("../../../../data/Tweaks/gaming.json"),
        include_str!("../../../../data/Tweaks/input.json"),
        include_str!("../../../../data/Tweaks/network.json"),
        include_str!("../../../../data/Tweaks/performance.json"),
        include_str!("../../../../data/Tweaks/privacy.json"),
        include_str!("../../../../data/Tweaks/debloat.json"),
    ];

    for text in files {
        let parsed: Result<Vec<slah_core::tweaks::TweakDefinition>, _> = serde_json::from_str(text);
        assert!(parsed.is_ok(), "{:?}", parsed.err());
    }

    assert_eq!(Catalog::load().all().len(), 46);
}

#[test]
fn presets_reference_existing_tweaks() {
    let catalog = Catalog::load();
    let presets = presets::load();
    assert_eq!(presets.len(), 6);

    for preset in presets {
        for id in &preset.tweaks {
            assert!(catalog.find(id).is_some(), "preset {} points to missing tweak {id}", preset.id);
        }
    }
}
