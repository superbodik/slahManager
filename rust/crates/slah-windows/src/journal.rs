use std::fs;

use serde::Serialize;
use serde::de::DeserializeOwned;
use slah_core::{log, paths};

pub fn load<T: DeserializeOwned>(file: &str) -> Option<T> {
    let text = fs::read_to_string(paths::data_root().join(file)).ok()?;
    match serde_json::from_str(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            log::error(&format!("Could not read {file}: {error}"));
            None
        }
    }
}

pub fn save<T: Serialize>(file: &str, value: &T) {
    let _ = fs::create_dir_all(paths::data_root());
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let _ = fs::write(paths::data_root().join(file), text);
    }
}

pub fn delete(file: &str) {
    let _ = fs::remove_file(paths::data_root().join(file));
}
