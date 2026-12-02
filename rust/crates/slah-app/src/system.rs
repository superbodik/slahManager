use slint::{ModelRc, VecModel};

use crate::context::AppContext;
use crate::{AppWindow, TabItem, drivers_page, updates_page};

const TABS: [&str; 5] = ["nav.hardware", "nav.drivers", "nav.updates", "system.tab.slahos", "nav.settings"];

pub fn render(ui: &AppWindow, context: &AppContext) {
    let tabs: Vec<TabItem> = TABS
        .iter()
        .map(|key| TabItem {
            title: context.text().get(key).into(),
            badge: badge(key),
        })
        .collect();
    ui.set_system_tabs(ModelRc::new(VecModel::from(tabs)));
}

fn badge(key: &str) -> slint::SharedString {
    match key {
        "nav.updates" if updates_page::has_update() => "1".into(),
        "nav.drivers" if drivers_page::found_count() > 0 => drivers_page::found_count().to_string().into(),
        _ => Default::default(),
    }
}
