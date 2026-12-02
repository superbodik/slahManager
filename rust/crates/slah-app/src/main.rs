#![windows_subsystem = "windows"]

mod boost;
mod context;
mod format;
mod frame;
mod optimization;
mod overview;
mod presets;
mod shared;
mod strings;
mod system;
mod telemetry;
mod tweak_checks;

slint::include_modules!();

use std::rc::Rc;

use context::AppContext;

fn main() -> Result<(), slint::PlatformError> {
    let context = Rc::new(AppContext::create());
    let ui = AppWindow::new()?;

    ui.set_version(env!("CARGO_PKG_VERSION").into());
    strings::apply(&ui, &context.text());
    overview::bind(&ui, &context);
    optimization::bind(&ui, &context);
    presets::bind(&ui, &context);
    boost::bind(&ui, &context);
    system::bind(&ui, &context);
    telemetry::start(&ui, &context);

    ui.show()?;
    frame::darken(&ui);
    let result = slint::run_event_loop();
    context.stop_boost();
    result
}
