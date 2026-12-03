use super::{RelayRegion, RouteHop, RouteVerdict};

#[derive(Clone, Debug)]
pub struct RouteReport {
    pub target: RelayRegion,
    pub hops: Vec<RouteHop>,
    pub verdict: RouteVerdict,
    pub problem_hop: Option<usize>,
}
