use std::rc::Rc;

use slah_core::hardware::{DeviceKind, HardwareProfile, StorageKind};
use slah_core::localization::{Language, Localizer};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::context::AppContext;
use crate::format;
use crate::{AppWindow, SpecRow};

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    let weak = ui.as_weak();
    let render_context = context.clone();
    ui.on_hardware_ready(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &render_context);
            crate::drivers_page::render(&ui, &render_context);
        }
    });

    let slot = context.hardware_slot();
    let shared = context.shared();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let profile = slah_windows::hardware::scan();
        if let Ok(mut stored) = slot.lock() {
            *stored = Some(profile.clone());
        }
        crate::tweak_checks::start(shared, &profile, weak.clone());
        let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_hardware_ready());
    });
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let slot = context.hardware_slot();
    let Ok(stored) = slot.lock() else {
        return;
    };
    if let Some(profile) = stored.as_ref() {
        show(ui, profile, &context.text());
    }
}

fn show(ui: &AppWindow, profile: &HardwareProfile, text: &Localizer) {
    let russian = text.language() == Language::Russian;
    ui.set_overview_subtitle(format!("{} · {}", profile.machine_name, profile.os_name).into());
    ui.set_cpu_name(profile.cpu_name.clone().into());
    ui.set_gpu_name(profile.primary_gpu().map(|gpu| gpu.name.clone()).unwrap_or_default().into());

    let device = text.get(match profile.device {
        DeviceKind::Laptop => "device.laptop",
        DeviceKind::Desktop => "device.desktop",
    });

    let storage = text.get(match profile.storage {
        StorageKind::Nvme => "storage.nvme",
        StorageKind::Ssd => "storage.ssd",
        StorageKind::Hdd => "storage.hdd",
        StorageKind::Unknown => "storage.unknown",
    });

    let gpus = profile
        .gpus
        .iter()
        .map(|gpu| gpu.name.clone())
        .collect::<Vec<_>>()
        .join("  ·  ");

    let rows = vec![
        spec(text.get("overview.device"), device),
        spec(text.get("overview.cpu"), format!("{}  ·  {}/{}", profile.cpu_name, profile.cores, profile.threads)),
        spec(text.get("overview.gpu"), if gpus.is_empty() { format::DASH.to_string() } else { gpus }),
        spec(text.get("overview.memory"), format!("{} {}", format::number(profile.memory_gigabytes, 0, russian), text.get("unit.gb"))),
        spec(text.get("overview.storage"), format!("{storage}  ·  {}", profile.storage_model)),
        spec(text.get("overview.windows"), format!("{}  ·  {}", profile.os_name, profile.os_build)),
    ];

    ui.set_specs(ModelRc::new(VecModel::from(rows)));
}

fn spec(name: String, value: String) -> SpecRow {
    SpecRow { name: SharedString::from(name), value: SharedString::from(value) }
}
