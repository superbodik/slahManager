use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::PowerSettingOperation;

use super::power_api;

const SCHEME: &str = "scheme";
const AC: &str = "ac";
const DC: &str = "dc";

pub fn is_applied(operation: &PowerSettingOperation) -> Result<bool, String> {
    let scheme = power_api::active_scheme()?;
    let (subgroup, setting) = ids(operation)?;
    let ac = operation.ac_value.is_none_or(|ac| power_api::read_ac(&scheme, &subgroup, &setting) == Some(ac));
    let dc = operation.dc_value.is_none_or(|dc| power_api::read_dc(&scheme, &subgroup, &setting) == Some(dc));
    Ok(ac && dc)
}

pub fn capture(operation: &PowerSettingOperation) -> Result<Snapshot, String> {
    let scheme = power_api::active_scheme()?;
    let (subgroup, setting) = ids(operation)?;
    let mut snapshot = Snapshot::default();
    snapshot.set(SCHEME, format!("{scheme:?}").to_ascii_lowercase());
    snapshot.set(AC, power_api::read_ac(&scheme, &subgroup, &setting).map(|value| value.to_string()).unwrap_or_default());
    snapshot.set(DC, power_api::read_dc(&scheme, &subgroup, &setting).map(|value| value.to_string()).unwrap_or_default());
    Ok(snapshot)
}

pub fn apply(operation: &PowerSettingOperation) -> Result<(), String> {
    let scheme = power_api::active_scheme()?;
    let (subgroup, setting) = ids(operation)?;
    if let Some(ac) = operation.ac_value {
        power_api::write_ac(&scheme, &subgroup, &setting, ac)?;
    }
    if let Some(dc) = operation.dc_value {
        power_api::write_dc(&scheme, &subgroup, &setting, dc)?;
    }
    power_api::activate(&scheme);
    Ok(())
}

pub fn restore(operation: &PowerSettingOperation, snapshot: Option<&Snapshot>) -> Result<(), String> {
    let (subgroup, setting) = ids(operation)?;
    let active = power_api::active_scheme()?;
    let scheme = snapshot.and_then(|snapshot| snapshot.get(SCHEME)).and_then(|text| power_api::parse(text).ok()).unwrap_or(active);
    let ac = match snapshot {
        Some(snapshot) => snapshot.get(AC).and_then(|text| text.parse().ok()),
        None => operation.default_ac_value,
    };
    let dc = match snapshot {
        Some(snapshot) => snapshot.get(DC).and_then(|text| text.parse().ok()),
        None => operation.default_dc_value,
    };

    if operation.ac_value.is_some() {
        if let Some(value) = ac {
            if power_api::write_ac(&scheme, &subgroup, &setting, value).is_err() {
                return Ok(());
            }
        }
    }
    if operation.dc_value.is_some() {
        if let Some(value) = dc {
            if power_api::write_dc(&scheme, &subgroup, &setting, value).is_err() {
                return Ok(());
            }
        }
    }
    power_api::activate(&active);
    Ok(())
}

fn ids(operation: &PowerSettingOperation) -> Result<(windows::core::GUID, windows::core::GUID), String> {
    Ok((power_api::parse(&operation.subgroup_guid)?, power_api::parse(&operation.setting_guid)?))
}
