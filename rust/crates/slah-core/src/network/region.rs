use std::net::Ipv4Addr;

#[derive(Clone, Debug)]
pub struct RelayRegion {
    pub code: String,
    pub name: String,
    pub address: Ipv4Addr,
}
