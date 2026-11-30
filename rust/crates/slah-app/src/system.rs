use std::rc::Rc;

use slint::{ModelRc, VecModel};

use crate::context::AppContext;
use crate::{AppWindow, TabItem};

const TABS: [&str; 5] = ["nav.hardware", "nav.drivers", "nav.updates", "system.tab.slahos", "nav.settings"];

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    let tabs: Vec<TabItem> = TABS
        .iter()
        .map(|key| TabItem { title: context.text().get(key).into(), badge: Default::default() })
        .collect();
    ui.set_system_tabs(ModelRc::new(VecModel::from(tabs)));
}
