use std::cell::RefCell;
use std::rc::Rc;

use slah_core::localization::Language;
use slah_core::welcome::{FirstRunPlan, validate_account};
use slah_windows::account;
use slint::{ComponentHandle, SharedString, Weak};

use super::execution;
use crate::context::AppContext;
use crate::{option_rows, AppTray, AppWindow, SetupOption, WelcomeText, WelcomeWindow, frame, refresh, tray};

const HELLO: i32 = 0;
const ACCOUNT: i32 = 1;
const SETUP: i32 = 2;

#[derive(Default)]
struct State {
    pages: Vec<i32>,
    index: usize,
    plan: FirstRunPlan,
    error: Option<&'static str>,
    busy: bool,
    account_saved: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn open(main: &AppWindow, tray_icon: &Rc<AppTray>, context: &Rc<AppContext>) -> Result<WelcomeWindow, slint::PlatformError> {
    let ui = WelcomeWindow::new()?;
    STATE.with_borrow_mut(|state| {
        state.pages = if account::can_personalize() || preview() { vec![HELLO, ACCOUNT, SETUP] } else { vec![HELLO, SETUP] };
    });
    render(&ui, context);

    let weak = ui.as_weak();
    let main_weak = main.as_weak();
    let language_tray = tray_icon.clone();
    let language_context = context.clone();
    ui.on_set_language(move |index| {
        let language = if index == 0 { Language::Russian } else { Language::English };
        language_context.set_language(language);
        if let (Some(ui), Some(main)) = (weak.upgrade(), main_weak.upgrade()) {
            refresh::all(&main, &language_tray, &language_context);
            render(&ui, &language_context);
        }
    });

    let weak = ui.as_weak();
    let toggle_context = context.clone();
    ui.on_toggle(move |index| {
        STATE.with_borrow_mut(|state| {
            let plan = &mut state.plan;
            let flag = match index {
                0 => &mut plan.apply_recommended,
                1 => &mut plan.enable_game_boost,
                2 => &mut plan.enable_startup,
                _ => &mut plan.install_drivers,
            };
            *flag = !*flag;
        });
        redraw(&weak, &toggle_context);
    });

    let weak = ui.as_weak();
    let edit_context = context.clone();
    ui.on_edited(move || {
        let had_error = STATE.with_borrow_mut(|state| state.error.take().is_some());
        if had_error {
            redraw(&weak, &edit_context);
        }
    });

    let weak = ui.as_weak();
    let back_context = context.clone();
    ui.on_back(move || {
        STATE.with_borrow_mut(|state| {
            state.index = state.index.saturating_sub(1);
            state.error = None;
        });
        redraw(&weak, &back_context);
    });

    let weak = ui.as_weak();
    let main_weak = main.as_weak();
    let next_context = context.clone();
    ui.on_next(move || next(&weak, &main_weak, &next_context));

    let weak = ui.as_weak();
    let saved_context = context.clone();
    ui.on_account_saved(move || redraw(&weak, &saved_context));

    let main_weak = main.as_weak();
    ui.window().on_close_requested(move || {
        tray::restore(&main_weak);
        slint::CloseRequestResponse::HideWindow
    });

    ui.show()?;
    frame::darken(ui.window());
    Ok(ui)
}

fn preview() -> bool {
    cfg!(debug_assertions) && std::env::var_os(slah_windows::installer::TEST_OVERRIDE).is_some()
}

fn redraw(ui: &Weak<WelcomeWindow>, context: &AppContext) {
    if let Some(ui) = ui.upgrade() {
        render(&ui, context);
    }
}

fn next(ui: &Weak<WelcomeWindow>, main: &Weak<AppWindow>, context: &Rc<AppContext>) {
    let Some(welcome) = ui.upgrade() else {
        return;
    };
    let (page, last, saved, busy) = STATE.with_borrow(|state| {
        (state.pages.get(state.index).copied(), state.index + 1 >= state.pages.len(), state.account_saved, state.busy)
    });
    if busy {
        return;
    }

    if page == Some(ACCOUNT) && !saved {
        save_account(&welcome, context);
        return;
    }

    if !last {
        STATE.with_borrow_mut(|state| state.index += 1);
        render(&welcome, context);
        return;
    }

    let plan = STATE.with_borrow(|state| state.plan);
    let _ = welcome.hide();
    tray::restore(main);
    if let Some(main) = main.upgrade() {
        execution::run(&main, context, plan);
    }
}

fn save_account(ui: &WelcomeWindow, context: &Rc<AppContext>) {
    let name = ui.get_account_name().to_string();
    let password = ui.get_password().to_string();
    if let Err(key) = validate_account(&name, &password, &ui.get_confirmation()) {
        STATE.with_borrow_mut(|state| state.error = Some(key));
        render(ui, context);
        return;
    }

    STATE.with_borrow_mut(|state| {
        state.busy = true;
        state.error = None;
    });
    render(ui, context);

    let fake = preview();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let saved = fake || account::personalize(&name, &password).is_ok();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            STATE.with_borrow_mut(|state| {
                state.busy = false;
                state.account_saved = saved;
                if saved {
                    state.index += 1;
                } else {
                    state.error = Some("welcome.account.error.failed");
                }
            });
            ui.invoke_account_saved();
        });
    });
}

fn render(ui: &WelcomeWindow, context: &AppContext) {
    let text = context.text();
    let get = |key: &str| SharedString::from(text.get(key));
    let language = if context.settings().language == Language::Russian { 0 } else { 1 };

    STATE.with_borrow(|state| {
        let last = state.index + 1 >= state.pages.len();
        ui.set_content(WelcomeText {
            step_label: format!("{:02} / {:02}", state.index + 1, state.pages.len()).into(),
            next: get(if last { "welcome.start" } else { "welcome.next" }),
            back: get("welcome.back"),
            hello_label: get("welcome.hello.label"),
            hello_title: get("welcome.hello.title"),
            hello_subtitle: get("welcome.hello.subtitle"),
            language_label: get("welcome.hello.language"),
            account_label: get("welcome.account.label"),
            account_title: get("welcome.account.title"),
            account_subtitle: get("welcome.account.subtitle"),
            name_label: get("welcome.account.name"),
            password_label: get("welcome.account.password"),
            confirm_label: get("welcome.account.confirm"),
            account_hint: get("welcome.account.hint"),
            setup_label: get("welcome.setup.label"),
            setup_title: get("welcome.setup.title"),
            setup_subtitle: get("welcome.setup.subtitle"),
        });
        ui.set_page(state.pages.get(state.index).copied().unwrap_or(HELLO));
        ui.set_step(state.index as i32);
        ui.set_step_count(state.pages.len() as i32);
        ui.set_language(language);
        ui.set_busy(state.busy);
        ui.set_error(state.error.map(get).unwrap_or_default());

        let plan = state.plan;
        let options: Vec<SetupOption> = [
            ("tweaks", plan.apply_recommended),
            ("boost", plan.enable_game_boost),
            ("startup", plan.enable_startup),
            ("drivers", plan.install_drivers),
        ]
        .into_iter()
        .map(|(key, checked)| SetupOption {
            title: get(&format!("welcome.setup.{key}.title")),
            description: get(&format!("welcome.setup.{key}.description")),
            checked,
        })
        .collect();
        if let Some(model) = option_rows::update(ui.get_options(), options) {
            ui.set_options(model);
        }
    });
}
