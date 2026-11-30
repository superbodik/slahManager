use std::rc::Rc;

use slah_core::tweaks::{Category, Risk};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::context::AppContext;
use crate::{AppWindow, TabItem, TweakRow};

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    let tabs: Vec<TabItem> = Category::OPTIMIZATION
        .iter()
        .map(|category| TabItem {
            title: context.text().get(&format!("category.{}.title", category.key())).into(),
            badge: context.catalog().in_category(*category).count().to_string().into(),
        })
        .collect();
    ui.set_optimization_tabs(ModelRc::new(VecModel::from(tabs)));

    show(ui, context, 0);

    let weak = ui.as_weak();
    let context = context.clone();
    ui.on_optimization_tab_changed(move |index| {
        if let Some(ui) = weak.upgrade() {
            show(&ui, &context, index as usize);
        }
    });
}

fn show(ui: &AppWindow, context: &AppContext, index: usize) {
    let category = Category::OPTIMIZATION[index.min(Category::OPTIMIZATION.len() - 1)];
    let text = context.text();
    ui.set_optimization_description(text.get(&format!("category.{}.subtitle", category.key())).into());

    let rows: Vec<TweakRow> = context
        .catalog()
        .in_category(category)
        .map(|tweak| TweakRow {
            id: SharedString::from(tweak.id.as_str()),
            name: tweak.display_name(&text).into(),
            description: tweak.display_description(&text).into(),
            risk: text.get(&format!("risk.{}", tweak.risk.key())).into(),
            risk_level: match tweak.risk {
                Risk::Low => 0,
                Risk::Medium => 1,
                Risk::High => 2,
            },
            applied: false,
            available: true,
            busy: true,
            restart: tweak.reboot_required,
            permanent: !tweak.reversible,
        })
        .collect();

    ui.set_tweaks(ModelRc::new(VecModel::from(rows)));
}
