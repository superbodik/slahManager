#[derive(Clone, Debug, Default)]
pub struct Availability {
    pub available: bool,
    pub reason_key: Option<String>,
    pub argument: String,
}

impl Availability {
    pub fn open() -> Self {
        Self { available: true, reason_key: None, argument: String::new() }
    }

    pub fn blocked(key: &str, argument: String) -> Self {
        Self { available: false, reason_key: Some(key.to_string()), argument }
    }
}
