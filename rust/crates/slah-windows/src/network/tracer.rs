use std::net::Ipv4Addr;

use slah_core::network::{HopZone, PingStats, RelayRegion, RouteHop, RouteReport, judge};

use super::icmp::{Echo, Icmp};
use super::sampler;

const MAX_HOPS: u8 = 30;
const ATTEMPTS: usize = 2;
const SAMPLES: usize = 20;
const PROVIDER_HOPS: usize = 2;

pub fn trace(target: RelayRegion) -> RouteReport {
    let path = discover(target.address);
    let stats = measure(target.address, &path);
    let hops = classify(&path, stats);
    let (verdict, problem_hop) = judge(&hops);
    RouteReport { target, hops, verdict, problem_hop }
}

fn discover(target: Ipv4Addr) -> Vec<Option<Ipv4Addr>> {
    let mut path = Vec::new();
    let Some(icmp) = Icmp::open() else {
        return path;
    };

    for ttl in 1..=MAX_HOPS {
        let mut hop = None;
        let mut reached = false;
        for _ in 0..ATTEMPTS {
            match icmp.send(target, Some(ttl)) {
                Echo::Reply(_) => {
                    hop = Some(target);
                    reached = true;
                }
                Echo::Expired(address, _) => hop = Some(address),
                Echo::Lost => continue,
            }
            break;
        }
        path.push(hop);
        if reached {
            break;
        }
    }

    while path.last().is_some_and(Option::is_none) {
        path.pop();
    }
    path
}

fn measure(target: Ipv4Addr, path: &[Option<Ipv4Addr>]) -> Vec<Option<PingStats>> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = path
            .iter()
            .enumerate()
            .map(|(index, address)| {
                address.map(|hop| {
                    let direct = index + 1 == path.len() || (index == 0 && hop.is_private());
                    scope.spawn(move || {
                        if direct {
                            sampler::measure(hop, SAMPLES)
                        } else {
                            sampler::measure_hop(target, index as u8 + 1, hop, SAMPLES)
                        }
                    })
                })
            })
            .collect();

        handles.into_iter().map(|handle| handle.and_then(|handle| handle.join().ok())).collect()
    })
}

fn classify(path: &[Option<Ipv4Addr>], stats: Vec<Option<PingStats>>) -> Vec<RouteHop> {
    let mut public_seen = 0;

    path.iter()
        .zip(stats)
        .enumerate()
        .map(|(index, (address, stats))| {
            let zone = match address {
                None => HopZone::Silent,
                Some(address) if index == 0 && address.is_private() => HopZone::Home,
                Some(address) => {
                    let inside = address.is_private() || is_carrier_grade(*address);
                    if !inside {
                        public_seen += 1;
                    }
                    if inside || public_seen <= PROVIDER_HOPS { HopZone::Provider } else { HopZone::Internet }
                }
            };
            RouteHop { number: index + 1, address: *address, zone, stats }
        })
        .collect()
}

fn is_carrier_grade(address: Ipv4Addr) -> bool {
    let [first, second, _, _] = address.octets();
    first == 100 && (64..=127).contains(&second)
}
