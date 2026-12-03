use std::net::Ipv4Addr;

use super::{HopZone, PingStats};

#[derive(Clone, Debug)]
pub struct RouteHop {
    pub number: usize,
    pub address: Option<Ipv4Addr>,
    pub zone: HopZone,
    pub stats: Option<PingStats>,
}
