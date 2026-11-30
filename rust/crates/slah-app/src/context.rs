use std::cell::{Ref, RefCell};
use std::sync::{Arc, Mutex};

use slah_core::hardware::HardwareProfile;
use slah_core::localization::Localizer;
use slah_core::presets::{self, Preset};
use slah_core::settings::Settings;
use slah_core::tweaks::Catalog;
use slah_windows::system_language;

pub struct AppContext {
    settings: RefCell<Settings>,
    text: RefCell<Localizer>,
    catalog: Catalog,
    presets: Vec<Preset>,
    hardware: Arc<Mutex<Option<HardwareProfile>>>,
}

impl AppContext {
    pub fn create() -> Self {
        let settings = Settings::load().unwrap_or_else(|| Settings { language: system_language::preferred(), ..Settings::default() });
        let text = Localizer::new(settings.language);

        Self {
            settings: RefCell::new(settings),
            text: RefCell::new(text),
            catalog: Catalog::load(),
            presets: presets::load(),
            hardware: Arc::new(Mutex::new(None)),
        }
    }

    pub fn text(&self) -> Ref<'_, Localizer> {
        self.text.borrow()
    }

    pub fn settings(&self) -> Ref<'_, Settings> {
        self.settings.borrow()
    }

    pub fn update_settings(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings.borrow_mut();
        change(&mut settings);
        let _ = settings.save();
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn presets(&self) -> &[Preset] {
        &self.presets
    }

    pub fn hardware_slot(&self) -> Arc<Mutex<Option<HardwareProfile>>> {
        self.hardware.clone()
    }
}
