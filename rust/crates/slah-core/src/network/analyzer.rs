use super::{HopZone, RouteHop, RouteVerdict};

const LOSS_THRESHOLD: f64 = 3.0;
const HOME_JITTER_LIMIT: f64 = 8.0;
const HOME_LATENCY_LIMIT: f64 = 15.0;

pub fn judge(hops: &[RouteHop]) -> (RouteVerdict, Option<usize>) {
    let destination = hops.iter().rev().find(|hop| hop.stats.is_some());
    let Some(destination) = destination else {
        return (RouteVerdict::Unreachable, None);
    };
    let Some(end) = destination.stats.as_ref().filter(|stats| stats.reachable()) else {
        return (RouteVerdict::Unreachable, None);
    };

    let home = hops.iter().find(|hop| hop.zone == HopZone::Home);
    if let Some((hop, local)) = home.and_then(|hop| hop.stats.as_ref().filter(|stats| stats.reachable()).map(|stats| (hop, stats))) {
        let lossy = local.loss_percent >= LOSS_THRESHOLD && end.loss_percent >= LOSS_THRESHOLD;
        let shaky = local.jitter.is_some_and(|jitter| jitter > HOME_JITTER_LIMIT);
        let slow = local.average.is_some_and(|average| average > HOME_LATENCY_LIMIT);
        if lossy || shaky || slow {
            return (RouteVerdict::Home, Some(hop.number));
        }
    }

    if end.loss_percent < LOSS_THRESHOLD {
        return (RouteVerdict::Clean, None);
    }

    let measured: Vec<&RouteHop> = hops.iter().filter(|hop| hop.stats.is_some()).collect();
    for (index, origin) in measured.iter().enumerate() {
        let persistent = measured[index..]
            .iter()
            .all(|hop| hop.stats.as_ref().is_some_and(|stats| stats.loss_percent >= LOSS_THRESHOLD));
        if persistent {
            let verdict = match origin.zone {
                HopZone::Home => RouteVerdict::Home,
                HopZone::Provider => RouteVerdict::Provider,
                _ => RouteVerdict::Internet,
            };
            return (verdict, Some(origin.number));
        }
    }

    (RouteVerdict::Internet, Some(destination.number))
}
