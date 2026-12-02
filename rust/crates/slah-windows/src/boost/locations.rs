const LIBRARY_MARKERS: [&str; 10] = [
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\gog galaxy\\games\\",
    "\\gog games\\",
    "\\riot games\\",
    "\\ubisoft game launcher\\games\\",
    "\\ea games\\",
    "\\origin games\\",
    "\\xboxgames\\",
    "\\rockstar games\\",
];

const EXCLUDED_NAME_PARTS: [&str; 18] = [
    "launcher", "client", "helper", "crash", "report", "unins", "setup", "redist", "install", "update",
    "easyanticheat", "battleye", "overlay", "service", "bootstrap", "prereq", "webview", "cef",
];

pub fn is_library_path(path: &str) -> bool {
    let normalized = path.replace('/', "\\").to_lowercase();
    LIBRARY_MARKERS.iter().any(|marker| normalized.contains(marker))
}

pub fn is_excluded_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    EXCLUDED_NAME_PARTS.iter().any(|part| lower.contains(part))
}

pub fn normalize_name(name: &str) -> String {
    let mut current = name.to_string();
    loop {
        let previous = current.clone();
        current = current.trim().trim_matches(|character| character == '"' || character == '\'').to_string();
        if current.to_lowercase().ends_with(".exe") {
            current.truncate(current.len() - 4);
        }
        if current == previous {
            break;
        }
    }
    match current.rfind(['\\', '/']) {
        Some(index) => current[index + 1..].trim().to_string(),
        None => current,
    }
}
