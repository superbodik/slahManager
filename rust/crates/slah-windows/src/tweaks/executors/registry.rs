use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::RegistryOperation;

use super::{registry_access, registry_value};

pub fn is_applied(operation: &RegistryOperation) -> Result<bool, String> {
    let key = registry_access::open(operation.hive, &operation.path, false);
    Ok(key
        .and_then(|key| key.get_raw_value(&operation.name).ok())
        .map(|current| registry_value::matches(&current, operation.kind, &operation.value))
        .unwrap_or(false))
}

pub fn capture(operation: &RegistryOperation) -> Result<Snapshot, String> {
    let key = registry_access::open(operation.hive, &operation.path, false);
    Ok(registry_value::encode(key.as_ref(), &operation.name))
}

pub fn apply(operation: &RegistryOperation) -> Result<(), String> {
    let key = registry_access::open_or_create(operation.hive, &operation.path)?;
    key.set_raw_value(&operation.name, &registry_value::typed(operation.kind, &operation.value))
        .map_err(|error| format!("Could not write {}\\{}: {error}", operation.path, operation.name))
}

pub fn restore(operation: &RegistryOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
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
    match &operation.default_value {
        Some(fallback) => key
            .set_raw_value(&operation.name, &registry_value::typed(operation.kind, fallback))
            .map_err(|error| error.to_string()),
        None => {
            let _ = key.delete_value(&operation.name);
            Ok(())
        }
    }
}
