use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use slah_core::boost::{BoostOptions, BoostState, GameProcess};
use slah_core::log;

use super::detector;
use super::memory::MemoryBooster;
use super::power::PowerBooster;
use super::priority::PriorityBooster;
use super::timer::TimerBooster;
use super::traffic::TrafficBooster;
use super::vibrance::VibranceBooster;
use super::wifi::WifiBooster;

const TICK: Duration = Duration::from_secs(2);
const RELEASE_DELAY: Duration = Duration::from_secs(5);
const CS2: &str = "cs2.exe";

pub struct BoostService {
    state: Arc<Mutex<BoostState>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Boosters {
    timer: TimerBooster,
    priority: PriorityBooster,
    power: PowerBooster,
    wifi: WifiBooster,
    traffic: TrafficBooster,
    memory: MemoryBooster,
    vibrance: VibranceBooster,
    active: bool,
    power_blocked: bool,
    wifi_blocked: bool,
    traffic_blocked: bool,
    vibrance_blocked: bool,
    last_seen: Option<Instant>,
    last_options: Option<BoostOptions>,
}

impl BoostService {
    pub fn start(options: Arc<Mutex<BoostOptions>>) -> Self {
        let state = Arc::new(Mutex::new(BoostState::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let worker_state = state.clone();
        let worker_stop = stop.clone();

        let worker = std::thread::spawn(move || {
            let mut boosters = Boosters::default();
            boosters.power.restore();
            boosters.wifi.restore();
            boosters.traffic.restore();
            boosters.vibrance.restore();

            while !worker_stop.load(Ordering::SeqCst) {
                let current = options.lock().map(|options| options.clone()).unwrap_or_default();
                let next = boosters.tick(&current);
                if let Ok(mut shared) = worker_state.lock() {
                    *shared = next;
                }
                let started = Instant::now();
                while started.elapsed() < TICK && !worker_stop.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }

            boosters.deactivate();
        });

        Self { state, stop, worker: Some(worker) }
    }

    pub fn state_handle(&self) -> Arc<Mutex<BoostState>> {
        self.state.clone()
    }

    pub fn state(&self) -> BoostState {
        self.state.lock().map(|state| state.clone()).unwrap_or_default()
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for BoostService {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Boosters {
    fn tick(&mut self, options: &BoostOptions) -> BoostState {
        if self.last_options.as_ref() != Some(options) {
            self.last_options = Some(options.clone());
            if self.active {
                self.deactivate();
            }
        }

        if !options.enabled {
            self.deactivate();
            return BoostState::default();
        }

        let games = detector::scan(&options.custom_games);
        if !games.is_empty() {
            self.last_seen = Some(Instant::now());
            if !self.active {
                self.activate(options);
            }
            if options.process_priority {
                self.priority.apply(&games);
            }
            self.update_vibrance(options, &games);
            if options.clean_memory {
                self.memory.purge_if_low();
            }
        } else if self.active && self.last_seen.is_none_or(|seen| seen.elapsed() > RELEASE_DELAY) {
            self.deactivate();
        }

        self.describe(games)
    }

    fn activate(&mut self, options: &BoostOptions) {
        if options.timer_resolution {
            self.timer.acquire();
        }
        if options.cpu_power {
            self.power_blocked = match self.power.apply() {
                Ok(()) => false,
                Err(error) => {
                    log::error(&format!("CPU power profile failed: {error}"));
                    true
                }
            };
        }
        if options.pause_wifi_scan {
            self.wifi_blocked = !self.wifi.apply();
        }
        if options.limit_traffic {
            self.traffic_blocked = match self.traffic.apply() {
                Ok(()) => false,
                Err(error) => {
                    log::error(&format!("Background traffic limit failed: {error}"));
                    true
                }
            };
        }
        if options.clean_memory {
            self.memory.reset();
            self.memory.purge();
        }
        self.active = true;
        log::info("Game boost activated");
    }

    fn deactivate(&mut self) {
        if !self.active && !self.timer.is_held() && !self.power.is_applied() && !self.wifi.is_applied() && !self.traffic.is_applied() && !self.vibrance.is_applied() {
            return;
        }
        self.timer.release();
        self.priority.restore_all();
        self.power.restore();
        self.wifi.restore();
        self.traffic.restore();
        self.vibrance.restore();
        self.memory.reset();
        self.power_blocked = false;
        self.wifi_blocked = false;
        self.traffic_blocked = false;
        self.vibrance_blocked = false;
        self.active = false;
        log::info("Game boost deactivated");
    }

    fn update_vibrance(&mut self, options: &BoostOptions, games: &[GameProcess]) {
        let wanted = options.cs2_vibrance && games.iter().any(|game| game.name.eq_ignore_ascii_case(CS2));
        if !wanted {
            self.vibrance_blocked = false;
            if self.vibrance.is_applied() {
                self.vibrance.restore();
            }
            return;
        }
        if !self.vibrance_blocked {
            self.vibrance_blocked = !self.vibrance.apply(options.vibrance_level);
        }
    }

    fn describe(&self, games: Vec<GameProcess>) -> BoostState {
        BoostState {
            active: self.active,
            games,
            timer_milliseconds: if self.active && self.timer.is_held() { self.timer.current_milliseconds() } else { None },
            priority_applied: self.priority.any_applied(),
            power_applied: self.power.is_applied(),
            power_blocked: self.power_blocked,
            wifi_paused: self.wifi.is_applied(),
            wifi_blocked: self.wifi_blocked,
            traffic_limited: self.traffic.is_applied(),
            traffic_blocked: self.traffic_blocked,
            memory_freed_megabytes: if self.active { self.memory.freed_megabytes() } else { None },
            vibrance_percent: self.vibrance.applied_percent(),
            vibrance_blocked: self.vibrance_blocked,
        }
    }
}
