mod appx;
mod flag_text;
mod power_api;
mod power_plan;
mod power_setting;
mod registry;
mod registry_access;
mod registry_flag;
mod registry_value;
mod scheduled_task;
mod script;
mod service;

use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::Operation;

pub fn is_applied(operation: &Operation) -> Result<bool, String> {
    match operation {
        Operation::Registry(op) => registry::is_applied(op),
        Operation::RegistryFlag(op) => registry_flag::is_applied(op),
        Operation::Service(op) => service::is_applied(op),
        Operation::ScheduledTask(op) => scheduled_task::is_applied(op),
        Operation::PowerPlan(op) => power_plan::is_applied(op),
        Operation::PowerSetting(op) => power_setting::is_applied(op),
        Operation::Appx(op) => appx::is_applied(op),
        Operation::Script(op) => script::is_applied(op),
    }
}

pub fn capture(operation: &Operation) -> Result<Snapshot, String> {
    match operation {
        Operation::Registry(op) => registry::capture(op),
        Operation::RegistryFlag(op) => registry_flag::capture(op),
        Operation::Service(op) => service::capture(op),
        Operation::ScheduledTask(op) => scheduled_task::capture(op),
        Operation::PowerPlan(op) => power_plan::capture(op),
        Operation::PowerSetting(op) => power_setting::capture(op),
        Operation::Appx(op) => appx::capture(op),
        Operation::Script(op) => script::capture(op),
    }
}

pub fn apply(operation: &Operation) -> Result<(), String> {
    match operation {
        Operation::Registry(op) => registry::apply(op),
        Operation::RegistryFlag(op) => registry_flag::apply(op),
        Operation::Service(op) => service::apply(op),
        Operation::ScheduledTask(op) => scheduled_task::apply(op),
        Operation::PowerPlan(op) => power_plan::apply(op),
        Operation::PowerSetting(op) => power_setting::apply(op),
        Operation::Appx(op) => appx::apply(op),
        Operation::Script(op) => script::apply(op),
    }
}

pub fn restore(operation: &Operation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    match operation {
        Operation::Registry(op) => registry::restore(op, snapshot),
        Operation::RegistryFlag(op) => registry_flag::restore(op, snapshot),
        Operation::Service(op) => service::restore(op, snapshot),
        Operation::ScheduledTask(op) => scheduled_task::restore(op, snapshot),
        Operation::PowerPlan(op) => power_plan::restore(op, snapshot),
        Operation::PowerSetting(op) => power_setting::restore(op, snapshot),
        Operation::Appx(op) => appx::restore(op, snapshot),
        Operation::Script(op) => script::restore(op, snapshot),
    }
}
