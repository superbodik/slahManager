use std::cell::RefCell;
use std::rc::Rc;

use slah_core::localization::{Language, Localizer};
use slah_core::network::{ConnectionKind, PingReport, PingStats, RegionPing, RouteReport, RouteVerdict};
use slah_windows::network;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};

use crate::context::AppContext;
use crate::{AppWindow, HopRow, NetworkStrings, PingState, RegionRow, RouteState, format};

const ROUTER_JITTER_LIMIT: f64 = 4.0;
const ROUTER_LATENCY_LIMIT: f64 = 8.0;

#[derive(Default)]
enum RouteStep {
    #[default]
    Idle,
    Ranking,
    Tracing(String),
    Failed,
}

#[derive(Default)]
struct Flags {
    pinging: bool,
    ping: Option<PingReport>,
    step: RouteStep,
    regions: Vec<RegionPing>,
    report: Option<RouteReport>,
}

thread_local! {
    static FLAGS: RefCell<Flags> = RefCell::new(Flags::default());
}

pub fn bind(ui: &AppWindow, context: &Rc<AppContext>) {
    render(ui, context);

    let weak = ui.as_weak();
    ui.on_check_ping(move || check_ping(&weak));

    let weak = ui.as_weak();
    ui.on_check_route(move || check_route(&weak));

    let weak = ui.as_weak();
    let changed_context = context.clone();
    ui.on_network_changed(move || {
        if let Some(ui) = weak.upgrade() {
            render(&ui, &changed_context);
        }
    });
}

pub fn render(ui: &AppWindow, context: &AppContext) {
    let text = context.text();
    apply_strings(ui, &text);
    FLAGS.with_borrow(|flags| {
        ui.set_ping(ping_state(flags, &text));
        ui.set_route(route_state(flags, &text));
    });
}

fn update(ui: &Weak<AppWindow>, change: impl FnOnce(&mut Flags) + Send + 'static) {
    let _ = ui.upgrade_in_event_loop(move |ui| {
        FLAGS.with_borrow_mut(change);
        ui.invoke_network_changed();
    });
}

fn check_ping(ui: &Weak<AppWindow>) {
    let busy = FLAGS.with_borrow_mut(|flags| std::mem::replace(&mut flags.pinging, true));
    if busy {
        return;
    }
    update(ui, |_| {});
    let weak = ui.clone();
    std::thread::spawn(move || {
        let report = network::run_ping_test();
        update(&weak, move |flags| {
            flags.pinging = false;
            flags.ping = Some(report);
        });
    });
}

fn check_route(ui: &Weak<AppWindow>) {
    let busy = FLAGS.with_borrow_mut(|flags| {
        if matches!(flags.step, RouteStep::Ranking | RouteStep::Tracing(_)) {
            return true;
        }
        flags.step = RouteStep::Ranking;
        flags.regions.clear();
        flags.report = None;
        false
    });
    if busy {
        return;
    }
    update(ui, |_| {});

    let weak = ui.clone();
    std::thread::spawn(move || {
        let regions = match network::rank_regions() {
            Ok(regions) => regions,
            Err(error) => {
                slah_core::log::error(&format!("Route check failed: {error}"));
                update(&weak, |flags| flags.step = RouteStep::Failed);
                return;
            }
        };
        let best = regions.iter().find(|result| result.stats.reachable()).map(|result| result.region.clone());
        let shown = regions.clone();
        let name = best.as_ref().map(|region| region.name.clone());
        update(&weak, move |flags| {
            flags.regions = shown;
            flags.step = match name {
                Some(name) => RouteStep::Tracing(name),
                None => RouteStep::Failed,
            };
        });

        let Some(best) = best else {
            return;
        };
        let report = network::trace(best);
        update(&weak, move |flags| {
            flags.report = Some(report);
            flags.step = RouteStep::Idle;
        });
    });
}

fn ping_state(flags: &Flags, text: &Localizer) -> PingState {
    let mut state = PingState {
        button: text.get(if flags.pinging { "ping.running" } else { "ping.button" }).into(),
        busy: flags.pinging,
        ..PingState::default()
    };
    let Some(report) = &flags.ping else {
        return state;
    };

    state.connection = text
        .get(match report.connection {
            ConnectionKind::WiFi => "ping.connection.wifi",
            ConnectionKind::Cable => "ping.connection.cable",
            ConnectionKind::Other => "ping.connection.other",
            ConnectionKind::None => "ping.connection.none",
        })
        .into();
    state.router = report.router.as_ref().map(|stats| describe("ping.router", stats, text)).unwrap_or_default().into();
    state.internet = describe("ping.internet", &report.internet, text).into();

    let unstable_router = report.router.as_ref().is_some_and(|router| {
        router.reachable()
            && (router.jitter.unwrap_or(0.0) > ROUTER_JITTER_LIMIT
                || router.average.unwrap_or(0.0) > ROUTER_LATENCY_LIMIT
                || router.loss_percent > 0.0)
    });
    let wifi = report.connection == ConnectionKind::WiFi;
    state.advice = text
        .get(match (unstable_router, wifi) {
            (true, true) => "ping.advice.wifiUnstable",
            (true, false) => "ping.advice.localUnstable",
            (false, true) => "ping.advice.wifi",
            (false, false) => "ping.advice.good",
        })
        .into();
    state
}

fn describe(key: &str, stats: &PingStats, text: &Localizer) -> String {
    let russian = text.language() == Language::Russian;
    match (stats.average, stats.jitter) {
        (Some(average), Some(jitter)) => text.format(
            key,
            &[
                &format::number(average, 0, russian),
                &format::number(jitter, 0, russian),
                &format::number(stats.loss_percent, 0, russian),
            ],
        ),
        _ => text.format(&format!("{key}.noReply"), &[&stats.target.to_string()]),
    }
}

fn route_state(flags: &Flags, text: &Localizer) -> RouteState {
    let running = matches!(flags.step, RouteStep::Ranking | RouteStep::Tracing(_));
    let status = match &flags.step {
        RouteStep::Idle => String::new(),
        RouteStep::Ranking => text.get("route.step.regions"),
        RouteStep::Tracing(name) => text.format("route.step.trace", &[name]),
        RouteStep::Failed => text.get("route.failed"),
    };

    let best = flags.regions.iter().position(|result| result.stats.reachable());
    let regions: Vec<RegionRow> = flags
        .regions
        .iter()
        .enumerate()
        .map(|(index, result)| RegionRow {
            name: result.region.name.clone().into(),
            ping: ping_text(&result.stats, text).into(),
            loss: loss_text(&result.stats, text).into(),
            best: best == Some(index),
        })
        .collect();

    let mut state = RouteState {
        button: text.get(if running { "ping.running" } else { "route.run" }).into(),
        busy: running,
        status: status.into(),
        regions: ModelRc::new(VecModel::from(regions)),
        ..RouteState::default()
    };

    let Some(report) = &flags.report else {
        return state;
    };

    let key = report.verdict.key();
    state.verdict_title = text.get(&format!("route.verdict.{key}.title")).into();
    state.verdict_text = text
        .format(&format!("route.verdict.{key}.text"), &[&report.problem_hop.unwrap_or(0).to_string()])
        .into();
    state.problem = report.verdict != RouteVerdict::Clean;
    state.hops_label = text.format("route.hops.label", &[&report.target.name.to_uppercase()]).into();

    let hops: Vec<HopRow> = report
        .hops
        .iter()
        .map(|hop| HopRow {
            number: SharedString::from(format!("{:02}", hop.number)),
            address: hop.address.map(|address| address.to_string()).unwrap_or_else(|| "*".to_string()).into(),
            zone: text.get(&format!("route.zone.{}", hop.zone.key())).into(),
            ping: hop.stats.as_ref().map(|stats| ping_text(stats, text)).unwrap_or_else(|| "-".to_string()).into(),
            loss: hop.stats.as_ref().map(|stats| loss_text(stats, text)).unwrap_or_else(|| "-".to_string()).into(),
            problem: report.problem_hop == Some(hop.number),
        })
        .collect();
    state.hops = ModelRc::new(VecModel::from(hops));
    state
}

fn ping_text(stats: &PingStats, text: &Localizer) -> String {
    let russian = text.language() == Language::Russian;
    match stats.average {
        Some(average) => text.format("route.ms", &[&format::number(average, 0, russian)]),
        None => text.get("route.noReply"),
    }
}

fn loss_text(stats: &PingStats, text: &Localizer) -> String {
    text.format("route.loss", &[&format!("{:.0}", stats.loss_percent)])
}

fn apply_strings(ui: &AppWindow, text: &Localizer) {
    let strings = ui.global::<NetworkStrings>();
    strings.set_ping_label(text.get("ping.section").into());
    strings.set_ping_title(text.get("ping.title").into());
    strings.set_ping_description(text.get("ping.description").into());
    strings.set_route_label(text.get("route.section").into());
    strings.set_route_title(text.get("route.title").into());
    strings.set_route_description(text.get("route.description").into());
    strings.set_regions_label(text.get("route.regions.label").into());
    strings.set_hint(text.get("route.hint").into());
}
