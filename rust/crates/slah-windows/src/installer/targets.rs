use std::path::PathBuf;

use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::HKEY;

pub const TEST_OVERRIDE: &str = "SLAHMANAGER_INSTALL_TEST";

const FOLDER: &str = "slahManager";
const EXECUTABLE: &str = "SlahManager.exe";
const UNINSTALL_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\slahManager";
const TEST_KEY: &str = "Software\\slahManagerInstallTest";

pub struct InstallTargets {
    pub folder: PathBuf,
    pub desktop: PathBuf,
    pub start_menu: PathBuf,
    pub registry_root: HKEY,
    pub registry_key: &'static str,
    pub test: bool,
}

impl InstallTargets {
    pub fn current() -> Self {
        if let Some(base) = std::env::var_os(TEST_OVERRIDE).filter(|_| cfg!(debug_assertions)).map(PathBuf::from) {
            return Self {
                folder: base.join("Program Files").join(FOLDER),
                desktop: base.join("Desktop"),
                start_menu: base.join("Start Menu"),
                registry_root: HKEY_CURRENT_USER,
                registry_key: TEST_KEY,
                test: true,
            };
        }

        let variable = |name: &str, fallback: &str| std::env::var_os(name).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(fallback));
        Self {
            folder: variable("ProgramW6432", "C:\\Program Files").join(FOLDER),
            desktop: variable("PUBLIC", "C:\\Users\\Public").join("Desktop"),
            start_menu: variable("ProgramData", "C:\\ProgramData").join("Microsoft\\Windows\\Start Menu\\Programs"),
            registry_root: HKEY_LOCAL_MACHINE,
            registry_key: UNINSTALL_KEY,
            test: false,
        }
    }

    pub fn executable(&self) -> PathBuf {
        self.folder.join(EXECUTABLE)
    }

    pub fn shortcuts(&self) -> [PathBuf; 2] {
        [self.start_menu.join("slahManager.lnk"), self.desktop.join("slahManager.lnk")]
    }
}
