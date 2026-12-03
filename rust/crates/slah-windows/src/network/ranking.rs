use std::collections::VecDeque;
use std::sync::Mutex;

use slah_core::network::{RegionPing, RelayRegion, fetch_relays};

use super::sampler;

const QUICK_SAMPLES: usize = 2;
const FULL_SAMPLES: usize = 15;
const SHORTLIST: usize = 5;
const PARALLEL: usize = 8;

pub fn rank_regions() -> Result<Vec<RegionPing>, String> {
    let mut quick = measure_all(fetch_relays()?, QUICK_SAMPLES);
    quick.retain(|result| result.stats.reachable());
    sort(&mut quick);
    let shortlist = quick.into_iter().take(SHORTLIST).map(|result| result.region).collect();
    let mut full = measure_all(shortlist, FULL_SAMPLES);
    sort(&mut full);
    Ok(full)
}

fn sort(results: &mut [RegionPing]) {
    results.sort_by(|left, right| {
        let key = |result: &RegionPing| result.stats.average.unwrap_or(f64::MAX);
        key(left).total_cmp(&key(right))
    });
}

fn measure_all(regions: Vec<RelayRegion>, samples: usize) -> Vec<RegionPing> {
    let queue = Mutex::new(VecDeque::from(regions));
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL {
            scope.spawn(|| {
                loop {
                    let next = queue.lock().ok().and_then(|mut queue| queue.pop_front());
                    let Some(region) = next else {
                        break;
                    };
                    let stats = sampler::measure(region.address, samples);
                    if let Ok(mut results) = results.lock() {
                        results.push(RegionPing { region, stats });
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}
