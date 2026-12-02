use std::cell::RefCell;
use std::rc::Rc;

use slah_core::localization::Localizer;
use slah_core::thermal::ThermalProfile;
use slah_windows::acer::AcerGaming;
use slah_windows::elevation;
use slint::{ComponentHandle, ModelRc, VecModel, Weak};

use crate::context::AppContext;
use crate::{AppWindow, ProfileOption, ThermalState, ThermalStrings};

#[derive(Default)]
struct Flags {
    supported: Vec<ThermalProfile>,
    current: Option<ThermalProfile>,
    loaded: bool,
    busy: bool,
    outcome: Option<Result<ThermalProfile, ()>>,
}

thread_local! {
    static FLAGS: RefCell<Flags> = RefCell::new(Flags::default());
}

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    render(ui, context);

    let weak = ui.as_weak();
    let select_context = context.clone();
    ui.on_select_thermal(move |index| {
        let Some(profile) = FLAGS.with_borrow(|flags| flags.supported.get(index as usize).copied()) else {
            return;
        };
        apply(&weak, profile);
        if let Some(ui) = weak.upgrade() {
            render(&ui, &select_context);
        }
    });

    let weak = ui.as_weak();
    let changed_context = context.clone();
    ui.on_thermal_changed(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &changed_context);
        }
    });

    load(ui.as_weak());
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    apply_strings(ui, &text);

    FLAGS.with_borrow(|flags| {
        let profiles: Vec<ProfileOption> = flags
            .supported
            .iter()
            .enumerate()
            .map(|(index, profile)| ProfileOption {
                index: index as i32,
                label: text.get(&format!("hardware.profile.{}", profile.key())).into(),
                selected: flags.current == Some(*profile),
            })
            .collect();

        let (status, problem) = if !elevation::is_elevated() {
            (text.get("hardware.profile.admin"), true)
        } else if flags.loaded && flags.supported.is_empty() {
            (text.get("hardware.profile.none"), false)
        } else {
            match flags.outcome {
                Some(Ok(profile)) => {
                    let name = text.get(&format!("hardware.profile.{}", profile.key()));
                    (text.format("hardware.profile.applied", &[&name]), false)
                }
                Some(Err(())) => (text.get("hardware.profile.refused"), true),
                None => (String::new(), false),
            }
        };

        ui.set_thermal(ThermalState {
            profiles: ModelRc::new(VecModel::from(profiles)),
            status: status.into(),
            problem,
            busy: flags.busy,
        });
    });
}

pub fn apply(ui: &Weak<AppWindow>, profile: ThermalProfile) {
    let skip = FLAGS.with_borrow_mut(|flags| {
        if flags.busy || !flags.supported.contains(&profile) {
            return true;
        }
        flags.busy = true;
        false
    });
    if skip {
        return;
    }

    let weak = ui.clone();
    std::thread::spawn(move || {
        let accepted = AcerGaming::open().is_some_and(|acer| acer.set_profile(profile));
        let _ = weak.upgrade_in_event_loop(move |ui| {
            FLAGS.with_borrow_mut(|flags| {
                flags.busy = false;
                if accepted {
                    flags.current = Some(profile);
                    flags.outcome = Some(Ok(profile));
                } else {
                    flags.outcome = Some(Err(()));
                }
            });
            ui.invoke_thermal_changed();
        });
    });
}

fn load(ui: Weak<AppWindow>) {
    std::thread::spawn(move || {
        let (supported, current) = match AcerGaming::open() {
            Some(acer) => (acer.supported_profiles(), acer.current_profile()),
            None => (Vec::new(), None),
        };
        let _ = ui.upgrade_in_event_loop(move |ui| {
            FLAGS.with_borrow_mut(|flags| {
                flags.supported = supported;
                flags.current = current;
                flags.loaded = true;
            });
            ui.invoke_thermal_changed();
        });
    });
}

fn apply_strings(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<ThermalStrings>();
    strings.set_section(text.get("hardware.profile.section").into());
    strings.set_title(text.get("hardware.profile.title").into());
    strings.set_description(text.get("hardware.profile.description").into());
    strings.set_undervolt(text.get("hardware.undervolt").into());
}
