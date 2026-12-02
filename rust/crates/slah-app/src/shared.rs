use std::collections::HashMap;
use std::sync::Mutex;

use slah_core::tweaks::{Availability, Catalog, TweakDefinition};
use slah_windows::tweaks::{RestorePoint, TweakEngine};

#[derive(Clone, Debug, Default)]
pub struct TweakState {
    pub applied: bool,
    pub checking: bool,
    pub busy: bool,
    pub error: String,
    pub availability: Option<Availability>,
}

pub struct Shared {
    pub catalog: Catalog,
    pub engine: TweakEngine,
    pub restore_point: RestorePoint,
    states: Mutex<HashMap<String, TweakState>>,
    patches: Mutex<Vec<TweakDefinition>>,
}

impl Shared {
    pub fn new() -> Self {
        let catalog = Catalog::load();
        let states = catalog
            .all()
            .iter()
            .map(|tweak| (tweak.id.clone(), TweakState { checking: true, ..TweakState::default() }))
            .collect();

        Self { catalog, engine: TweakEngine::default(), restore_point: RestorePoint::default(), states: Mutex::new(states), patches: Mutex::new(Vec::new()) }
    }

    pub fn find(&self, id: &str) -> Option<TweakDefinition> {
        self.catalog
            .find(id)
            .cloned()
            .or_else(|| self.patches.lock().ok().and_then(|patches| patches.iter().find(|patch| patch.id == id).cloned()))
    }

    pub fn patches(&self) -> Vec<TweakDefinition> {
        self.patches.lock().map(|patches| patches.clone()).unwrap_or_default()
    }

    pub fn set_patches(&self, patches: Vec<TweakDefinition>) -> Vec<String> {
        let ids: Vec<String> = patches.iter().map(|patch| patch.id.clone()).collect();
        for id in &ids {
            self.update(id, |state| state.checking = true);
        }
        if let Ok(mut current) = self.patches.lock() {
            *current = patches;
        }
        ids
    }

    pub fn state(&self, id: &str) -> TweakState {
        self.states.lock().ok().and_then(|states| states.get(id).cloned()).unwrap_or_default()
    }

    pub fn update(&self, id: &str, change: impl FnOnce(&mut TweakState)) {
        if let Ok(mut states) = self.states.lock() {
            change(states.entry(id.to_string()).or_default());
        }
    }

    pub fn is_available(&self, id: &str) -> bool {
        self.state(id).availability.is_none_or(|availability| availability.available)
    }
}
