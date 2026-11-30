use std::collections::HashMap;

use super::Language;

const ENGLISH: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Strings/en.json"));
const RUSSIAN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Strings/ru.json"));
const EXTRA_ENGLISH: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Strings/app.en.json"));
const EXTRA_RUSSIAN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/Strings/app.ru.json"));

pub struct Localizer {
    language: Language,
    fallback: HashMap<String, String>,
    current: HashMap<String, String>,
}

impl Localizer {
    pub fn new(language: Language) -> Self {
        let fallback = Self::table(Language::English);
        let current = if language == Language::English { fallback.clone() } else { Self::table(language) };
        Self { language, fallback, current }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn get(&self, key: &str) -> String {
        self.try_get(key).unwrap_or_else(|| key.to_string())
    }

    pub fn try_get(&self, key: &str) -> Option<String> {
        self.current.get(key).or_else(|| self.fallback.get(key)).cloned()
    }

    pub fn format(&self, key: &str, arguments: &[&str]) -> String {
        let mut text = self.get(key);
        for (index, argument) in arguments.iter().enumerate() {
            text = text.replace(&format!("{{{index}}}"), argument);
        }
        text
    }

    fn table(language: Language) -> HashMap<String, String> {
        let (main, extra) = match language {
            Language::English => (ENGLISH, EXTRA_ENGLISH),
            Language::Russian => (RUSSIAN, EXTRA_RUSSIAN),
        };

        let mut table: HashMap<String, String> = serde_json::from_str(main).unwrap_or_default();
        let additions: HashMap<String, String> = serde_json::from_str(extra).unwrap_or_default();
        table.extend(additions);
        table
    }
}
