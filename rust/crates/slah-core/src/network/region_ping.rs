use super::{PingStats, RelayRegion};

#[derive(Clone, Debug)]
pub struct RegionPing {
    pub region: RelayRegion,
    pub stats: PingStats,
}
