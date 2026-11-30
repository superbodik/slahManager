use std::borrow::Cow;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use slah_core::backup::Snapshot;
use slah_core::tweaks::operations::RegistryKind;
use winreg::enums::RegType;
use winreg::{RegKey, RegValue};

const EXISTS: &str = "exists";
const KIND: &str = "kind";
const VALUE: &str = "value";

pub fn to_string(value: &RegValue) -> String {
    let units: Vec<u16> = value.bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    String::from_utf16_lossy(&units).trim_end_matches('\0').to_string()
}

pub fn from_string(text: &str, vtype: RegType) -> RegValue<'static> {
    let bytes: Vec<u8> = text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect();
    RegValue { bytes: Cow::Owned(bytes), vtype }
}

pub fn typed(kind: RegistryKind, value: &serde_json::Value) -> RegValue<'static> {
    match kind {
        RegistryKind::Dword => RegValue { bytes: Cow::Owned((value.as_i64().unwrap_or(0) as u32).to_le_bytes().to_vec()), vtype: RegType::REG_DWORD },
        RegistryKind::Qword => RegValue { bytes: Cow::Owned(value.as_i64().unwrap_or(0).to_le_bytes().to_vec()), vtype: RegType::REG_QWORD },
        RegistryKind::String => from_string(value.as_str().unwrap_or_default(), RegType::REG_SZ),
    }
}

pub fn matches(current: &RegValue, kind: RegistryKind, expected: &serde_json::Value) -> bool {
    let target = typed(kind, expected);
    match kind {
        RegistryKind::Dword => current.vtype == RegType::REG_DWORD && current.bytes.get(..4) == target.bytes.get(..4),
        RegistryKind::Qword => current.vtype == RegType::REG_QWORD && current.bytes.get(..8) == target.bytes.get(..8),
        RegistryKind::String => matches!(current.vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) && to_string(current) == to_string(&target),
    }
}

pub fn encode(key: Option<&RegKey>, name: &str) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let Some(value) = key.and_then(|key| key.get_raw_value(name).ok()) else {
        snapshot.set(EXISTS, "0");
        return snapshot;
    };

    let (kind, text) = match value.vtype {
        RegType::REG_DWORD => ("DWord", i32::from_le_bytes(four(&value.bytes)).to_string()),
        RegType::REG_QWORD => ("QWord", i64::from_le_bytes(eight(&value.bytes)).to_string()),
        RegType::REG_EXPAND_SZ => ("ExpandString", to_string(&value)),
        RegType::REG_MULTI_SZ => ("MultiString", to_string(&value).trim_end_matches('\0').to_string()),
        RegType::REG_BINARY => ("Binary", STANDARD.encode(&value.bytes)),
        _ => ("String", to_string(&value)),
    };

    snapshot.set(EXISTS, "1");
    snapshot.set(KIND, kind);
    snapshot.set(VALUE, text);
    snapshot
}

pub fn existed(snapshot: &Snapshot) -> bool {
    snapshot.get(EXISTS) == Some("1")
}

pub fn decode(key: &RegKey, name: &str, snapshot: &Snapshot) -> Result<(), String> {
    if !existed(snapshot) {
        let _ = key.delete_value(name);
        return Ok(());
    }

    let raw = snapshot.get(VALUE).unwrap_or_default();
    let value = match snapshot.get(KIND).unwrap_or("String") {
        "DWord" => RegValue { bytes: Cow::Owned(raw.parse::<i32>().unwrap_or(0).to_le_bytes().to_vec()), vtype: RegType::REG_DWORD },
        "QWord" => RegValue { bytes: Cow::Owned(raw.parse::<i64>().unwrap_or(0).to_le_bytes().to_vec()), vtype: RegType::REG_QWORD },
        "Binary" => RegValue { bytes: Cow::Owned(STANDARD.decode(raw).unwrap_or_default()), vtype: RegType::REG_BINARY },
        "ExpandString" => from_string(raw, RegType::REG_EXPAND_SZ),
        "MultiString" => {
            let mut bytes: Vec<u8> = raw.encode_utf16().chain([0, 0]).flat_map(u16::to_le_bytes).collect();
            if raw.is_empty() {
                bytes = vec![0, 0];
            }
            RegValue { bytes: Cow::Owned(bytes), vtype: RegType::REG_MULTI_SZ }
        }
        _ => from_string(raw, RegType::REG_SZ),
    };

    key.set_raw_value(name, &value).map_err(|error| format!("Could not restore {name}: {error}"))
}

fn four(bytes: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (slot, byte) in out.iter_mut().zip(bytes) {
        *slot = *byte;
    }
    out
}

fn eight(bytes: &[u8]) -> [u8; 8] {
    let mut out = [0u8; 8];
    for (slot, byte) in out.iter_mut().zip(bytes) {
        *slot = *byte;
    }
    out
}
