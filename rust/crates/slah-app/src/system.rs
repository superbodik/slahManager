use slint::{ModelRc, VecModel};

use crate::context::AppContext;
use crate::{AppWindow, TabItem, updates_page};

const TABS: [&str; 5] = ["nav.hardware", "nav.drivers", "nav.updates", "system.tab.slahos", "nav.settings"];

pub fn render(ui: &AppWindow, context: &AppContext) {
    let tabs: Vec<TabItem> = TABS
        .iter()
        .map(|key| TabItem {
            title: context.text().get(key).into(),
            badge: if *key == "nav.updates" && updates_page::has_update() { "1".into() } else { Default::default() },
        })
        .collect();
    ui.set_system_tabs(ModelRc::new(VecModel::from(tabs)));
}
