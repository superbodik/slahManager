use serde::Deserialize;

use super::ServiceStartup;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOperation {
    pub name: String,
    #[serde(default = "disabled")]
    pub startup: ServiceStartup,
    #[serde(default)]
    pub default_startup: Option<ServiceStartup>,
}

fn disabled() -> ServiceStartup {
    ServiceStartup::Disabled
}
