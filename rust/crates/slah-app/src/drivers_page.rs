use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use slah_core::hardware::{Gpu, GpuVendor};
use slah_core::localization::{Language, Localizer};
use slah_core::winupdate::{UpdateFailure, UpdateItem, UpdateKind};
use slah_windows::elevation;
use slah_windows::winupdate::WindowsUpdateWorker;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};

use crate::context::AppContext;
use crate::{AppWindow, DriverStrings, UpdateList, UpdateRow, format, system};

const NVIDIA_DRIVERS: &str = "https://www.nvidia.com/en-us/software/nvidia-app/";
const AMD_DRIVERS: &str = "https://www.amd.com/en/support/download/drivers.html";
const INTEL_DRIVERS: &str = "https://www.intel.com/content/www/us/en/support/detect.html";
const SYSTEM_PAGE: i32 = 3;
const DRIVERS_TAB: i32 = 1;
const KINDS: [UpdateKind; 2] = [UpdateKind::Drivers, UpdateKind::Software];

#[derive(Default)]
struct ListFlags {
    items: Vec<UpdateItem>,
    unselected: HashSet<String>,
    status: Option<Status>,
    busy: bool,
    searched: bool,
}

#[derive(Clone)]
enum Status {
    Searching,
    Downloading(usize),
    Installing(usize),
    Done { installed: usize, failed: usize, reboot: bool },
    Failure(UpdateFailure),
    GameRunning,
}

#[derive(Default)]
struct Flags {
    lists: [ListFlags; 2],
}

thread_local! {
    static FLAGS: RefCell<Flags> = RefCell::new(Flags::default());
    static WORKER: WindowsUpdateWorker = WindowsUpdateWorker::start();
    static AUTOMATIC: Cell<bool> = const { Cell::new(false) };
}

pub fn found_count() -> usize {
    FLAGS.with_borrow(|flags| flags.lists.iter().map(|list| list.items.len()).sum())
}

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    render(ui, context);

    let weak = ui.as_weak();
    let search_context = context.clone();
    ui.on_search_updates(move |list| search(&weak, &search_context, list as usize));

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_toggle_update(move |list, index| {
        FLAGS.with_borrow_mut(|flags| {
            if let Some(list) = flags.lists.get_mut(list as usize) {
                if let Some(id) = list.items.get(index as usize).map(|item| item.id.clone()) {
                    if !list.unselected.remove(&id) {
                        list.unselected.insert(id);
                    }
                }
            }
        });
        if let Some(ui) = weak.upgrade() {
            render(&ui, &toggle_context);
        }
    });

    let weak = ui.as_weak();
    let install_context = context.clone();
    ui.on_install_updates(move |list| install(&weak, &install_context, list as usize));

    let gpu_context = context.clone();
    ui.on_open_gpu_driver(move || {
        if let Some(url) = primary_gpu(&gpu_context).and_then(|gpu| driver_page(gpu.vendor)) {
            let _ = std::process::Command::new("explorer.exe").arg(url).spawn();
        }
    });

    let weak = ui.as_weak();
    let changed_context = context.clone();
    ui.on_drivers_changed(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &changed_context);
            system::render(&ui, &changed_context);
            continue_automatic(&ui, &changed_context);
        }
    });

    let weak = ui.as_weak();
    let automatic_context = context.clone();
    ui.on_install_drivers_now(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_current_page(SYSTEM_PAGE);
            ui.set_system_tab(DRIVERS_TAB);
            AUTOMATIC.set(true);
            search(&weak, &automatic_context, 0);
        }
    });
}

fn continue_automatic(ui: &AppWindow, context: &AppContext) {
    if !AUTOMATIC.get() {
        return;
    }
    let (busy, found) = FLAGS.with_borrow(|flags| (flags.lists[0].busy, !flags.lists[0].items.is_empty()));
    if busy {
        return;
    }
    AUTOMATIC.set(false);
    if found {
        install(&ui.as_weak(), context, 0);
    }
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    apply_strings(ui, &text);

    FLAGS.with_borrow(|flags| {
        ui.set_driver_list(model(&flags.lists[0], UpdateKind::Drivers, &text));
        ui.set_software_list(model(&flags.lists[1], UpdateKind::Software, &text));
    });

    match primary_gpu(context) {
        Some(gpu) => {
            ui.set_gpu_driver_name(gpu.name.clone().into());
            ui.set_gpu_driver_version(text.format("drivers.gpu.version", &[&gpu.driver_version]).into());
            ui.set_gpu_driver_button(match driver_page(gpu.vendor) {
                Some(_) => text.format("drivers.gpu.open", &[vendor_name(gpu.vendor)]).into(),
                None => SharedString::new(),
            });
        }
        None => ui.set_gpu_driver_name(SharedString::new()),
    }
}

fn primary_gpu(context: &AppContext) -> Option<Gpu> {
    let slot = context.hardware_slot();
    let stored = slot.lock().ok()?;
    stored.as_ref().and_then(|profile| profile.primary_gpu().cloned())
}

fn driver_page(vendor: GpuVendor) -> Option<&'static str> {
    match vendor {
        GpuVendor::Nvidia => Some(NVIDIA_DRIVERS),
        GpuVendor::Amd => Some(AMD_DRIVERS),
        GpuVendor::Intel => Some(INTEL_DRIVERS),
        GpuVendor::Unknown => None,
    }
}

fn vendor_name(vendor: GpuVendor) -> &'static str {
    match vendor {
        GpuVendor::Nvidia => "NVIDIA",
        GpuVendor::Amd => "AMD",
        GpuVendor::Intel => "Intel",
        GpuVendor::Unknown => "",
    }
}

fn model(list: &ListFlags, kind: UpdateKind, text: &Localizer) -> UpdateList {
    let prefix = if kind == UpdateKind::Drivers { "drivers" } else { "winupdate" };
    let selected = list.items.iter().filter(|item| !list.unselected.contains(&item.id)).count();
    let rows: Vec<UpdateRow> = list
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| UpdateRow {
            index: index as i32,
            title: item.title.clone().into(),
            details: details(item, kind, text).into(),
            selected: !list.unselected.contains(&item.id),
            security: item.security,
        })
        .collect();

    let problem = matches!(list.status, Some(Status::Failure(_)) | Some(Status::GameRunning))
        || matches!(list.status, Some(Status::Done { failed, .. }) if failed > 0);

    UpdateList {
        title: text.get(&format!("{prefix}.title")).into(),
        description: text.get(&format!("{prefix}.description")).into(),
        search_label: text.get(if list.busy { "updates.working" } else { "updates.search" }).into(),
        install_label: text.format("updates.installSelected", &[&selected.to_string()]).into(),
        status: list.status.as_ref().map(|status| status_text(status, text)).unwrap_or_default().into(),
        empty_text: if list.searched && !list.busy && list.items.is_empty() && !problem {
            text.get(&format!("{prefix}.empty")).into()
        } else {
            SharedString::new()
        },
        problem,
        busy: list.busy,
        selected_count: selected as i32,
        items: ModelRc::new(VecModel::from(rows)),
    }
}

fn status_text(status: &Status, text: &Localizer) -> String {
    match status {
        Status::Searching => text.get("updates.searching"),
        Status::Downloading(count) => text.format("updates.downloading", &[&count.to_string()]),
        Status::Installing(count) => text.format("updates.installing", &[&count.to_string()]),
        Status::Done { installed, failed, reboot } => text.format(
            if *reboot { "updates.done.reboot" } else { "updates.done" },
            &[&installed.to_string(), &failed.to_string()],
        ),
        Status::Failure(failure) => text.get(&format!("updates.failure.{}", failure.key())),
        Status::GameRunning => text.get("updates.state.gamerunning"),
    }
}

fn details(item: &UpdateItem, kind: UpdateKind, text: &Localizer) -> String {
    let mut parts = Vec::new();
    if !item.category.is_empty() {
        let key = format!("drivers.class.{}", item.category.to_lowercase());
        parts.push(match kind {
            UpdateKind::Drivers => text.try_get(&key).unwrap_or_else(|| item.category.clone()),
            UpdateKind::Software => item.category.clone(),
        });
    }
    if !item.version.is_empty() {
        parts.push(item.version.clone());
    }
    if item.size_bytes > 0 {
        let megabytes = item.size_bytes as f64 / 1_048_576.0;
        parts.push(text.format("updates.sizeMax", &[&format::number(megabytes, 0, text.language() == Language::Russian)]));
    }
    if item.security {
        parts.push(text.get("updates.security"));
    }
    parts.join("  ·  ").to_uppercase()
}

fn change(ui: &Weak<AppWindow>, index: usize, update: impl FnOnce(&mut ListFlags) + Send + 'static) {
    let _ = ui.upgrade_in_event_loop(move |ui| {
        FLAGS.with_borrow_mut(|flags| {
            if let Some(list) = flags.lists.get_mut(index) {
                update(list);
            }
        });
        ui.invoke_drivers_changed();
    });
}

fn search(ui: &Weak<AppWindow>, context: &AppContext, index: usize) {
    let Some(kind) = KINDS.get(index).copied() else {
        return;
    };
    let busy = FLAGS.with_borrow_mut(|flags| {
        let list = &mut flags.lists[index];
        if list.busy {
            return true;
        }
        list.busy = true;
        list.items.clear();
        list.unselected.clear();
        list.status = Some(Status::Searching);
        false
    });
    if busy {
        return;
    }
    if let Some(ui) = ui.upgrade() {
        render(&ui, context);
    }

    let worker = WORKER.with(Clone::clone);
    let weak = ui.clone();
    std::thread::spawn(move || {
        let result = worker.search(kind);
        change(&weak, index, move |list| {
            list.busy = false;
            match result {
                Ok(items) => {
                    list.items = items;
                    list.searched = true;
                    list.status = None;
                }
                Err(failure) => list.status = Some(Status::Failure(failure)),
            }
        });
    });
}

fn install(ui: &Weak<AppWindow>, context: &AppContext, index: usize) {
    let selected: Vec<String> = FLAGS.with_borrow(|flags| {
        flags
            .lists
            .get(index)
            .map(|list| list.items.iter().filter(|item| !list.unselected.contains(&item.id)).map(|item| item.id.clone()).collect())
            .unwrap_or_default()
    });
    if selected.is_empty() {
        return;
    }

    let blocked = if !context.boost_state().games.is_empty() {
        Some(Status::GameRunning)
    } else if !elevation::is_elevated() {
        Some(Status::Failure(UpdateFailure::NotElevated))
    } else {
        None
    };

    let count = selected.len();
    FLAGS.with_borrow_mut(|flags| {
        let list = &mut flags.lists[index];
        match &blocked {
            Some(status) => list.status = Some(status.clone()),
            None => {
                list.busy = true;
                list.status = Some(Status::Downloading(count));
            }
        }
    });
    if let Some(ui) = ui.upgrade() {
        render(&ui, context);
    }
    if blocked.is_some() {
        return;
    }

    let worker = WORKER.with(Clone::clone);
    let weak = ui.clone();
    std::thread::spawn(move || {
        let stage_ui = weak.clone();
        let result = worker.install(selected, move |installing| {
            change(&stage_ui, index, move |list| {
                list.status = Some(if installing { Status::Installing(count) } else { Status::Downloading(count) });
            });
        });
        change(&weak, index, move |list| {
            list.busy = false;
            match result {
                Ok(outcome) => {
                    list.items.retain(|item| !outcome.installed.contains(&item.id));
                    list.status = Some(Status::Done {
                        installed: outcome.installed.len(),
                        failed: outcome.failed,
                        reboot: outcome.reboot_required,
                    });
                }
                Err(failure) => list.status = Some(Status::Failure(failure)),
            }
        });
    });
}

fn apply_strings(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<DriverStrings>();
    strings.set_subtitle(text.get("drivers.subtitle").into());
    strings.set_drivers_label(text.get("drivers.section").into());
    strings.set_software_label(text.get("winupdate.section").into());
    strings.set_gpu_title(text.get("drivers.gpu.title").into());
    strings.set_gpu_description(text.get("drivers.gpu.description").into());
}
