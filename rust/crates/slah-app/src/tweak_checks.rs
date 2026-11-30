use std::sync::{Arc, Mutex};

use slah_core::hardware::HardwareProfile;
use slint::Weak;

use crate::AppWindow;
use crate::shared::Shared;

const WORKERS: usize = 4;

pub fn start(shared: Arc<Shared>, hardware: &HardwareProfile, ui: Weak<AppWindow>) {
    for tweak in shared.catalog.all() {
        let availability = tweak.requirements.evaluate(hardware);
        shared.update(&tweak.id, |state| state.availability = Some(availability));
    }
    refresh(&ui);

    let queue: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(
        shared.catalog.all().iter().filter(|tweak| shared.is_available(&tweak.id)).map(|tweak| tweak.id.clone()).collect(),
    ));

    for tweak in shared.catalog.all().iter().filter(|tweak| !shared.is_available(&tweak.id)) {
        shared.update(&tweak.id, |state| state.checking = false);
    }

    for _ in 0..WORKERS {
        let queue = queue.clone();
        let shared = shared.clone();
        let ui = ui.clone();
        std::thread::spawn(move || {
            loop {
                let next = queue.lock().ok().and_then(|mut items| items.pop());
                let Some(id) = next else {
                    break;
                };
                check(&shared, &id);
                refresh(&ui);
            }
        });
    }
}

pub fn check(shared: &Shared, id: &str) {
    let Some(tweak) = shared.catalog.find(id) else {
        return;
    };
    let applied = shared.engine.is_applied(tweak);
    shared.update(id, |state| {
        state.applied = applied;
        state.checking = false;
    });
}

pub fn refresh(ui: &Weak<AppWindow>) {
    let _ = ui.upgrade_in_event_loop(|ui| ui.invoke_refresh_tweaks());
}
