#![windows_subsystem = "windows"]

mod boost;
mod context;
mod drivers_page;
mod format;
mod frame;
mod network_page;
mod optimization;
mod overview;
mod presets;
mod refresh;
mod settings_page;
mod shared;
mod strings;
mod system;
mod telemetry;
mod thermal_page;
mod tray;
mod tweak_checks;
mod updates_page;

slint::include_modules!();

use std::rc::Rc;

use context::AppContext;
use slah_windows::instance::InstanceGuard;
use slah_windows::startup::TRAY_ARGUMENT;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let instance = InstanceGuard::acquire();
    if !instance.is_first() {
        instance.signal_existing();
        return Ok(());
    }

    slah_core::updates::cleanup_previous();
    let start_hidden = std::env::args().any(|argument| argument.eq_ignore_ascii_case(TRAY_ARGUMENT));
    let context = Rc::new(AppContext::create());
    let ui = AppWindow::new()?;
    let tray_icon = Rc::new(AppTray::new()?);

    ui.set_version(env!("CARGO_PKG_VERSION").into());
    strings::apply(&ui, &context.text());
    overview::bind(&ui, &context);
    optimization::bind(&ui, &context);
    presets::bind(&ui, &context);
    boost::bind(&ui, &context);
    system::render(&ui, &context);
    settings_page::bind(&ui, &tray_icon, &context);
    updates_page::bind(&ui, &context);
    drivers_page::bind(&ui, &context);
    thermal_page::bind(&ui, &context);
    network_page::bind(&ui, &context);
    telemetry::start(&ui, &context);
    tray::bind(&tray_icon, &ui, &context);
    tray::handle_close(&ui, &context);

    let weak = ui.as_weak();
    instance.listen(move || {
        let _ = weak.upgrade_in_event_loop(|ui| tray::restore(&ui.as_weak()));
    });

    tray_icon.show()?;
    if !start_hidden {
        ui.show()?;
        frame::darken(&ui);
    }

    let result = slint::run_event_loop_until_quit();
    context.stop_boost();
    if let Some(updated) = updates_page::take_restart() {
        drop(instance);
        if let Err(error) = std::process::Command::new(updated).spawn() {
            slah_core::log::error(&format!("Could not restart after the update: {error}"));
        }
    }
    result
}
