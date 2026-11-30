use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceStartup {
    Automatic,
    Manual,
    Disabled,
}

impl ServiceStartup {
    pub fn code(self) -> u32 {
        match self {
            ServiceStartup::Automatic => 2,
            ServiceStartup::Manual => 3,
            ServiceStartup::Disabled => 4,
        }
    }
}
