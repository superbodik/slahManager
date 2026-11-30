use slah_core::tweaks::{Catalog, Category};
use slah_windows::tweaks::TweakEngine;

fn main() {
    let catalog = Catalog::load();
    let engine = TweakEngine::default();

    for category in Category::OPTIMIZATION {
        let tweaks: Vec<_> = catalog.in_category(category).collect();
        let applied: Vec<&str> = tweaks.iter().filter(|tweak| engine.is_applied(tweak)).map(|tweak| tweak.id.as_str()).collect();
        println!("{}: {}/{}", category.key(), applied.len(), tweaks.len());
        for tweak in &tweaks {
            if !applied.contains(&tweak.id.as_str()) {
                println!("    off: {}", tweak.id);
            }
        }
    }
}
