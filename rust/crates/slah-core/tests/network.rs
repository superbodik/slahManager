use std::net::Ipv4Addr;

use slah_core::network::{HopZone, PingStats, RouteHop, RouteVerdict, judge};

fn hop(number: usize, zone: HopZone, times: &[f64], samples: usize) -> RouteHop {
    let address = Ipv4Addr::new(10, 0, 0, number as u8);
    RouteHop { number, address: Some(address), zone, stats: Some(PingStats::summarize(address, times, samples)) }
}

#[test]
fn rate_limited_router_does_not_blame_home_when_the_end_is_clean() {
    let hops = vec![
        hop(1, HopZone::Home, &[3.0; 12], 20),
        hop(2, HopZone::Provider, &[9.0; 20], 20),
        hop(3, HopZone::Internet, &[13.0; 20], 20),
    ];
    assert_eq!(judge(&hops), (RouteVerdict::Clean, None));
}

#[test]
fn loss_that_continues_from_the_provider_is_the_provider() {
    let hops = vec![
        hop(1, HopZone::Home, &[3.0; 20], 20),
        hop(2, HopZone::Provider, &[9.0; 15], 20),
        hop(3, HopZone::Internet, &[13.0; 16], 20),
    ];
    assert_eq!(judge(&hops), (RouteVerdict::Provider, Some(2)));
}

#[test]
fn slow_router_is_a_home_problem() {
    let hops = vec![hop(1, HopZone::Home, &[40.0; 20], 20), hop(2, HopZone::Internet, &[60.0; 20], 20)];
    assert_eq!(judge(&hops), (RouteVerdict::Home, Some(1)));
}

#[test]
fn no_answer_from_the_destination_is_unreachable() {
    let hops = vec![hop(1, HopZone::Home, &[3.0; 20], 20), hop(2, HopZone::Internet, &[], 20)];
    assert_eq!(judge(&hops), (RouteVerdict::Unreachable, None));
}

#[test]
fn loss_is_counted_from_missing_samples() {
    let stats = PingStats::summarize(Ipv4Addr::LOCALHOST, &[10.0, 14.0, 12.0], 4);
    assert_eq!(stats.loss_percent, 25.0);
    assert_eq!(stats.average, Some(12.0));
    assert_eq!(stats.jitter, Some(3.0));
}
