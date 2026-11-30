use serde::Deserialize;

use super::{
    AppxOperation, PowerPlanOperation, PowerSettingOperation, RegistryFlagOperation, RegistryOperation, ScheduledTaskOperation,
    ScriptOperation, ServiceOperation,
};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Operation {
    Registry(RegistryOperation),
    RegistryFlag(RegistryFlagOperation),
    Service(ServiceOperation),
    ScheduledTask(ScheduledTaskOperation),
    PowerPlan(PowerPlanOperation),
    PowerSetting(PowerSettingOperation),
    Appx(AppxOperation),
    Script(ScriptOperation),
}
