use slah_core::tweaks::operations::Hive;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};

pub fn open(hive: Hive, path: &str, writable: bool) -> Option<RegKey> {
    let access = if writable { KEY_READ | KEY_WRITE } else { KEY_READ };
    root(hive).open_subkey_with_flags(path, access).ok()
}

pub fn open_or_create(hive: Hive, path: &str) -> Result<RegKey, String> {
    root(hive).create_subkey(path).map(|(key, _)| key).map_err(|error| format!("Could not open {path}: {error}"))
}

fn root(hive: Hive) -> RegKey {
    RegKey::predef(match hive {
        Hive::CurrentUser => HKEY_CURRENT_USER,
        Hive::LocalMachine => HKEY_LOCAL_MACHINE,
    })
}
