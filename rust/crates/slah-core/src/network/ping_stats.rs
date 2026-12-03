use std::net::Ipv4Addr;

#[derive(Clone, Debug)]
pub struct PingStats {
    pub target: Ipv4Addr,
    pub average: Option<f64>,
    pub jitter: Option<f64>,
    pub loss_percent: f64,
}

impl PingStats {
    pub fn summarize(target: Ipv4Addr, times: &[f64], samples: usize) -> Self {
        let loss_percent = (samples.saturating_sub(times.len())) as f64 * 100.0 / samples.max(1) as f64;
        if times.is_empty() {
            return Self { target, average: None, jitter: None, loss_percent };
        }
        let average = times.iter().sum::<f64>() / times.len() as f64;
        let steps: Vec<f64> = times.windows(2).map(|pair| (pair[1] - pair[0]).abs()).collect();
        let jitter = if steps.is_empty() { 0.0 } else { steps.iter().sum::<f64>() / steps.len() as f64 };
        Self { target, average: Some(average), jitter: Some(jitter), loss_percent }
    }

    pub fn reachable(&self) -> bool {
        self.average.is_some()
    }
}
