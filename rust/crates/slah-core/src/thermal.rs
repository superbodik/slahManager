#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThermalProfile {
    Quiet,
    Balanced,
    Performance,
    Turbo,
    Eco,
}

impl ThermalProfile {
    pub const ALL: [ThermalProfile; 5] = [
        ThermalProfile::Quiet,
        ThermalProfile::Balanced,
        ThermalProfile::Performance,
        ThermalProfile::Turbo,
        ThermalProfile::Eco,
    ];

    pub fn code(self) -> u8 {
        match self {
            ThermalProfile::Quiet => 0x00,
            ThermalProfile::Balanced => 0x01,
            ThermalProfile::Performance => 0x04,
            ThermalProfile::Turbo => 0x05,
            ThermalProfile::Eco => 0x06,
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|profile| profile.code() == code)
    }

    pub fn key(self) -> &'static str {
        match self {
            ThermalProfile::Quiet => "quiet",
            ThermalProfile::Balanced => "balanced",
            ThermalProfile::Performance => "performance",
            ThermalProfile::Turbo => "turbo",
            ThermalProfile::Eco => "eco",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|profile| profile.key() == key)
    }
}
