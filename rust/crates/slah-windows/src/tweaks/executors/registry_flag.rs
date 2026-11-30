use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::RegistryFlagOperation;
use winreg::enums::RegType;

use super::{flag_text, registry_access, registry_value};

pub fn is_applied(operation: &RegistryFlagOperation) -> Result<bool, String> {
    let current = read(operation);
    Ok(current.is_some_and(|text| flag_text::get(&text, &operation.flag).as_deref() == Some(operation.flag_value.as_str())))
}

pub fn capture(operation: &RegistryFlagOperation) -> Result<Snapshot, String> {
    let key = registry_access::open(operation.hive, &operation.path, false);
    Ok(registry_value::encode(key.as_ref(), &operation.name))
}

pub fn apply(operation: &RegistryFlagOperation) -> Result<(), String> {
    let key = registry_access::open_or_create(operation.hive, &operation.path)?;
    let current = read(operation).unwrap_or_default();
    let updated = flag_text::with(&current, &operation.flag, &operation.flag_value);
    key.set_raw_value(&operation.name, &registry_value::from_string(&updated, RegType::REG_SZ)).map_err(|error| error.to_string())
}

pub fn restore(operation: &RegistryFlagOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    if let Some(snapshot) = snapshot {
        if !registry_value::existed(snapshot) {
            if let Some(key) = registry_access::open(operation.hive, &operation.path, true) {
                let _ = key.delete_value(&operation.name);
            }
            return Ok(());
        }
        let key = registry_access::open_or_create(operation.hive, &operation.path)?;
        return registry_value::decode(&key, &operation.name, snapshot);
    }

    let key = registry_access::open_or_create(operation.hive, &operation.path)?;
    let remaining = flag_text::without(&read(operation).unwrap_or_default(), &operation.flag);
    if remaining.is_empty() {
        let _ = key.delete_value(&operation.name);
        Ok(())
    } else {
        key.set_raw_value(&operation.name, &registry_value::from_string(&remaining, RegType::REG_SZ)).map_err(|error| error.to_string())
    }
}

fn read(operation: &RegistryFlagOperation) -> Option<String> {
    let key = registry_access::open(operation.hive, &operation.path, false)?;
    let value = key.get_raw_value(&operation.name).ok()?;
    matches!(value.vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ).then(|| registry_value::to_string(&value))
}
