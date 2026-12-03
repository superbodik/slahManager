use slah_windows::network::{rank_regions, run_ping_test, trace};

fn main() {
    let ping = run_ping_test();
    println!("{:?}", ping.connection);
    if let Some(router) = ping.router {
        println!("router {} avg {:?} jitter {:?} loss {}", router.target, router.average, router.jitter, router.loss_percent);
    }
    println!("internet avg {:?} jitter {:?} loss {}", ping.internet.average, ping.internet.jitter, ping.internet.loss_percent);

    match rank_regions() {
        Ok(regions) => {
            for result in &regions {
                println!("{} {:?} ms loss {}", result.region.name, result.stats.average, result.stats.loss_percent);
            }
            if let Some(best) = regions.into_iter().next() {
                let report = trace(best.region);
                println!("verdict {:?} at {:?}", report.verdict, report.problem_hop);
                for hop in report.hops {
                    let stats = hop.stats.map(|stats| format!("{:?} ms loss {}", stats.average.map(|value| value.round()), stats.loss_percent));
                    println!("  {} {:?} {:?} {}", hop.number, hop.address, hop.zone, stats.unwrap_or_default());
                }
            }
        }
        Err(error) => println!("ranking failed: {error}"),
    }
}
