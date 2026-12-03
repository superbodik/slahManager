#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HopZone {
    Home,
    Provider,
    Internet,
    Silent,
}

impl HopZone {
    pub fn key(self) -> &'static str {
        match self {
            HopZone::Home => "home",
            HopZone::Provider => "provider",
            HopZone::Internet => "internet",
            HopZone::Silent => "silent",
        }
    }
}
