use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use slah_core::boost::{BoostOptions, BoostState};
use slah_core::localization::{Language, Localizer};
use slah_core::telemetry::Telemetry;
use slah_windows::elevation;
use slah_windows::telemetry::TelemetryReader;
use slint::{ComponentHandle, Timer, TimerMode};

use crate::context::AppContext;
use crate::format::{self, or_dash};
use crate::{AppWindow, MetricSet, StatusInfo};

const INTERVAL: Duration = Duration::from_secs(2);

pub fn start(ui: &AppWindow, context: &Rc<AppContext>) {
    let reader = Arc::new(Mutex::new(TelemetryReader::default()));
    let language = context.language_handle();
    let boost = context.boost_state_handle();
    let options = context.boost_options_handle();

    tick(ui, reader.clone(), language.clone(), boost.clone(), options.clone());

    let timer = Timer::default();
    let weak = ui.as_weak();
    timer.start(TimerMode::Repeated, INTERVAL, move || {
        if let Some(ui) = weak.upgrade() {
            tick(&ui, reader.clone(), language.clone(), boost.clone(), options.clone());
        }
    });
    std::mem::forget(timer);
}

fn tick(ui: &AppWindow, reader: Arc<Mutex<TelemetryReader>>, language: Arc<Mutex<Language>>, boost: Arc<Mutex<BoostState>>, options: Arc<Mutex<BoostOptions>>) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(mut reader) = reader.lock() else {
            return;
        };
        let reading = reader.read();
        drop(reader);
        let state = boost.lock().map(|state| state.clone()).unwrap_or_default();
        let enabled = options.lock().map(|options| options.enabled).unwrap_or(false);

        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                let current = language.lock().map(|value| *value).unwrap_or_default();
                let text = Localizer::new(current);
                ui.set_status(status(&reading, &text, &state, enabled));
                ui.set_metrics(metrics(&reading, &text));
            }
        });
    });
}

fn status(reading: &Telemetry, text: &Localizer, state: &BoostState, enabled: bool) -> StatusInfo {
    let playing = enabled && state.active && !state.games.is_empty();
    let russian = text.language() == Language::Russian;
    StatusInfo {
        cpu: join(&[
            or_dash(reading.cpu_load, |load| format!("{load:.0}%")),
            or_dash(reading.cpu_temperature, |degrees| format!("{degrees}°C")),
        ])
        .into(),
        gpu: join(&[
            or_dash(reading.gpu_load, |load| format!("{load}%")),
            or_dash(reading.gpu_temperature, |degrees| format!("{degrees}°C")),
        ])
        .into(),
        ram: format!(
            "{} / {}",
            format::number(reading.ram_used_gigabytes, 1, russian),
            format::number(reading.ram_total_gigabytes, 1, russian)
        )
        .into(),
        boost: if playing {
            text.format("status.boost.active", &[&state.games.iter().map(|game| game.name.as_str()).collect::<Vec<_>>().join(", ")])
        } else {
            text.get(if enabled { "status.boost.waiting" } else { "status.boost.off" })
        }
        .into(),
        boost_active: playing,
        privilege: text.get(if elevation::is_elevated() { "status.admin" } else { "status.user" }).into(),
    }
}

fn metrics(reading: &Telemetry, text: &Localizer) -> MetricSet {
    let russian = text.language() == Language::Russian;
    MetricSet {
        cpu_load: or_dash(reading.cpu_load, |load| format!("{load:.0}%")).into(),
        cpu_temperature: or_dash(reading.cpu_temperature, |degrees| format!("{degrees}°C")).into(),
        cpu_fan: or_dash(reading.cpu_fan_rpm, |rpm| text.format("hardware.rpm", &[&rpm.to_string()])).into(),
        memory: text
            .format(
                "hardware.memory.value",
                &[
                    &format::number(reading.ram_used_gigabytes, 1, russian),
                    &format::number(reading.ram_total_gigabytes, 1, russian),
                ],
            )
            .into(),
        gpu_load: or_dash(reading.gpu_load, |load| format!("{load}%")).into(),
        gpu_temperature: or_dash(reading.gpu_temperature, |degrees| format!("{degrees}°C")).into(),
        gpu_fan: or_dash(reading.gpu_fan_rpm, |rpm| text.format("hardware.rpm", &[&rpm.to_string()])).into(),
        gpu_power: or_dash(reading.gpu_power_watts, |watts| text.format("hardware.watts", &[&format::number(watts, 1, russian)])).into(),
        power: if reading.on_battery {
            text.format("hardware.power.battery", &[&reading.battery_percent.map(|value| value.to_string()).unwrap_or_default()])
        } else {
            text.get("hardware.power.ac")
        }
        .into(),
    }
}

fn join(parts: &[String]) -> String {
    parts.join("  ")
}
