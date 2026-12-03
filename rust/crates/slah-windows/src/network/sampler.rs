use std::net::Ipv4Addr;
use std::time::Duration;

use slah_core::network::PingStats;

use super::icmp::{Echo, Icmp};

const INTERVAL: Duration = Duration::from_millis(50);

pub fn measure(target: Ipv4Addr, samples: usize) -> PingStats {
    let times = collect(samples, |icmp| match icmp.send(target, None) {
        Echo::Reply(time) => Some(time),
        _ => None,
    });
    PingStats::summarize(target, &times, samples)
}

pub fn measure_hop(destination: Ipv4Addr, ttl: u8, hop: Ipv4Addr, samples: usize) -> PingStats {
    let times = collect(samples, |icmp| match icmp.send(destination, Some(ttl)) {
        Echo::Reply(time) | Echo::Expired(_, time) => Some(time),
        Echo::Lost => None,
    });
    PingStats::summarize(hop, &times, samples)
}

fn collect(samples: usize, send: impl Fn(&Icmp) -> Option<f64>) -> Vec<f64> {
    let Some(icmp) = Icmp::open() else {
        return Vec::new();
    };
    let mut times = Vec::with_capacity(samples);
    for _ in 0..samples {
        if let Some(time) = send(&icmp) {
            times.push(time);
        }
        std::thread::sleep(INTERVAL);
    }
    times
}
