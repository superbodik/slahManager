use super::{ConnectionKind, PingStats};

#[derive(Clone, Debug)]
pub struct PingReport {
    pub connection: ConnectionKind,
    pub router: Option<PingStats>,
    pub internet: PingStats,
}
