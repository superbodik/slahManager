use crate::context::AppContext;
use crate::{AppTray, AppWindow, boost, drivers_page, network_page, optimization, overview, presets, settings_page, strings, system, thermal_page, tray, updates_page};

pub fn all(ui: &AppWindow, tray_icon: &AppTray, context: &AppContext) {
    strings::apply(ui, &context.text());
    overview::render(ui, context);
    presets::show(ui, context);
    optimization::render(ui, context);
    boost::render_options(ui, context);
    system::render(ui, context);
    updates_page::render(ui, context);
    drivers_page::render(ui, context);
    thermal_page::render(ui, context);
    network_page::render(ui, context);
    settings_page::render(ui, context);
    tray::render(tray_icon, context);
    ui.set_preset_status(Default::default());
    ui.set_boost_fix_status(Default::default());
}
