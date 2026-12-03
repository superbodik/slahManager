#![windows_subsystem = "windows"]

mod boost;
mod context;
mod drivers_page;
mod format;
mod frame;
mod launch;
mod network_page;
mod option_rows;
mod optimization;
mod overview;
mod presets;
mod refresh;
mod settings_page;
mod setup;
mod shared;
mod strings;
mod system;
mod telemetry;
mod thermal_page;
mod tray;
mod tweak_batch;
mod tweak_checks;
mod updates_page;
mod welcome;

slint::include_modules!();

use std::rc::Rc;

use context::AppContext;
use launch::Launch;
use slah_windows::installer;
use slah_windows::instance::InstanceGuard;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let (hidden, first_run) = match Launch::detect() {
        Launch::Install => return setup::run_install(),
        Launch::Uninstall => return setup::run_uninstall(),
        Launch::App { hidden, first_run } => (hidden, first_run),
    };

    let instance = InstanceGuard::acquire();
    if !instance.is_first() {
        instance.signal_existing();
        return Ok(());
    }

    slah_core::updates::cleanup_previous();
    installer::refresh_version(env!("CARGO_PKG_VERSION"));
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

    instance.listen_quit(|| {
        let _ = slint::invoke_from_event_loop(|| {
            let _ = slint::quit_event_loop();
        });
    });

    tray_icon.show()?;
    let welcome_window = if first_run { Some(welcome::open(&ui, &tray_icon, &context)?) } else { None };
    if welcome_window.is_none() && !hidden {
        ui.show()?;
        frame::darken(ui.window());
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
