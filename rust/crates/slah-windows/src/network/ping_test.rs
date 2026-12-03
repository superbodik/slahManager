use std::net::Ipv4Addr;

use slah_core::network::PingReport;

use super::adapters;
use super::sampler;

const SAMPLES: usize = 20;
const INTERNET: Ipv4Addr = Ipv4Addr::new(1, 1, 1, 1);

pub fn run_ping_test() -> PingReport {
    let (connection, gateway) = adapters::detect(INTERNET);
    let router = gateway.map(|address| sampler::measure(address, SAMPLES));
    let internet = sampler::measure(INTERNET, SAMPLES);
    PingReport { connection, router, internet }
}
