pub const SCHEMA: u32 = 1;
pub const MANIFEST_URL: &str = "https://slahmanager.pp.ua/updates/manifest.json";
pub const SIGNATURE_URL: &str = "https://slahmanager.pp.ua/updates/manifest.json.sig";
pub const ALLOWED_PREFIX: &str = "https://slahmanager.pp.ua/";
pub const PUBLIC_KEY: &str = "D2NexhPFpM4dcF/7fVGsv6AL1tHlTmci5KnT+HxJ5QUKNoWy4Wj6BCilR8x3vegLeQ+jHdfZD9n+0vgniW57gw==";

pub fn is_newer(candidate: &str, current: &str) -> bool {
    parse(candidate).zip(parse(current)).is_some_and(|(candidate, current)| candidate > current)
}

fn parse(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.');
    let mut result = [0u32; 3];
    for slot in result.iter_mut() {
        *slot = match parts.next() {
            Some(part) => part.parse().ok()?,
            None => 0,
        };
    }
    Some(result)
}
