use std::net::Ipv4Addr;
use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use super::RelayRegion;

const CONFIG_URL: &str = "https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid=730";
const TIMEOUT: Duration = Duration::from_secs(20);

pub fn fetch_relays() -> Result<Vec<RelayRegion>, String> {
    let agent: Agent = Agent::config_builder().timeout_global(Some(TIMEOUT)).build().new_agent();
    let mut response = agent.get(CONFIG_URL).call().map_err(|error| error.to_string())?;
    let bytes = response.body_mut().read_to_vec().map_err(|error| error.to_string())?;
    parse(&bytes)
}

fn parse(bytes: &[u8]) -> Result<Vec<RelayRegion>, String> {
    let config: Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let pops = config.get("pops").and_then(Value::as_object).ok_or("The relay list has no regions")?;

    let regions = pops
        .iter()
        .filter_map(|(code, pop)| {
            let address = pop
                .get("relays")?
                .as_array()?
                .iter()
                .find_map(|relay| relay.get("ipv4")?.as_str()?.parse::<Ipv4Addr>().ok())?;
            let name = pop.get("desc").and_then(Value::as_str).unwrap_or(code).to_string();
            Some(RelayRegion { code: code.clone(), name, address })
        })
        .collect();

    Ok(regions)
}
