use std::rc::Rc;

use slah_core::localization::Localizer;
use slah_core::tweaks::{Category, Risk, TweakDefinition};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::context::AppContext;
use crate::shared::{Shared, TweakState};
use crate::{tweak_checks, updates_page};
use crate::{AppWindow, TabItem, TweakRow};

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    render(ui, context);

    let weak = ui.as_weak();
    let tab_context = context.clone();
    ui.on_optimization_tab_changed(move |index| {
        tab_context.set_optimization_tab(index as usize);
        if let Some(ui) = weak.upgrade() {
            render(&ui, &tab_context);
        }
    });

    let weak = ui.as_weak();
    let refresh_context = context.clone();
    ui.on_refresh_tweaks(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &refresh_context);
            updates_page::render(&ui, &refresh_context);
        }
    });

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_toggle_tweak(move |id| toggle(&toggle_context, weak.clone(), id.as_str()));
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    let shared = context.shared();

    let tabs: Vec<TabItem> = Category::OPTIMIZATION
        .iter()
        .map(|category| {
            let ids: Vec<&str> = context.catalog().in_category(*category).map(|tweak| tweak.id.as_str()).collect();
            let available = ids.iter().filter(|id| shared.is_available(id)).count();
            let applied = ids.iter().filter(|id| shared.is_available(id) && shared.state(id).applied).count();
            TabItem {
                title: text.get(&format!("category.{}.title", category.key())).into(),
                badge: format!("{applied}/{available}").into(),
            }
        })
        .collect();
    ui.set_optimization_tabs(ModelRc::new(VecModel::from(tabs)));

    let index = context.optimization_tab().min(Category::OPTIMIZATION.len() - 1);
    let category = Category::OPTIMIZATION[index];
    ui.set_optimization_description(text.get(&format!("category.{}.subtitle", category.key())).into());

    let rows: Vec<TweakRow> = context
        .catalog()
        .in_category(category)
        .map(|tweak| row(tweak, &shared, &text))
        .collect();
    ui.set_tweaks(ModelRc::new(VecModel::from(rows)));
}

pub fn row(tweak: &TweakDefinition, shared: &Shared, text: &Localizer) -> TweakRow {
    let state = shared.state(&tweak.id);
    TweakRow {
        id: SharedString::from(tweak.id.as_str()),
        name: tweak.display_name(text).into(),
        description: tweak.display_description(text).into(),
        risk: text.get(&format!("risk.{}", tweak.risk.key())).into(),
        risk_level: match tweak.risk {
            Risk::Low => 0,
            Risk::Medium => 1,
            Risk::High => 2,
        },
        applied: state.applied,
        available: state.availability.as_ref().is_none_or(|availability| availability.available),
        busy: state.busy || state.checking || (state.applied && !tweak.reversible),
        restart: tweak.reboot_required,
        permanent: !tweak.reversible,
        status: status(&state, text).into(),
        note: note(&state, text).into(),
        note_is_error: !state.error.is_empty(),
    }
}

fn toggle(context: &AppContext, ui: slint::Weak<AppWindow>, id: &str) {
    let shared = context.shared();
    let Some(tweak) = shared.find(id) else {
        return;
    };
    let state = shared.state(id);
    if state.busy || state.checking || !shared.is_available(id) {
        return;
    }

    let desired = !state.applied;
    let restore_point = context.settings().create_restore_point;
    shared.update(id, |state| {
        state.busy = true;
        state.error.clear();
    });
    tweak_checks::refresh(&ui);

    std::thread::spawn(move || {
        if desired {
            shared.restore_point.ensure(restore_point);
        }
        let result = if desired { shared.engine.apply(&tweak) } else { shared.engine.revert(&tweak) };
        let applied = shared.engine.is_applied(&tweak);
        shared.update(&tweak.id, |state| {
            state.busy = false;
            state.applied = applied;
            state.error = match result {
                Err(error) => error,
                Ok(()) if applied != desired => "error.notAccepted".to_string(),
                Ok(()) => String::new(),
            };
        });
        tweak_checks::refresh(&ui);
    });
}

fn status(state: &TweakState, text: &Localizer) -> String {
    if state.checking {
        text.get("tweak.status.checking")
    } else if state.busy {
        text.get("tweak.status.working")
    } else {
        String::new()
    }
}

fn note(state: &TweakState, text: &Localizer) -> String {
    if !state.error.is_empty() {
        return if state.error.starts_with("error.") { text.get(&state.error) } else { state.error.clone() };
    }
    match &state.availability {
        Some(availability) if !availability.available => availability
            .reason_key
            .as_deref()
            .map(|key| text.format(key, &[&availability.argument]))
            .unwrap_or_default(),
        _ => String::new(),
    }
}
