use std::ffi::OsString;

use slah_windows::startup::TRAY_ARGUMENT;

const INSTALL_ARGUMENT: &str = "--install";
const UNINSTALL_ARGUMENT: &str = "--uninstall";
const FIRST_RUN_ARGUMENT: &str = "--first-run";
const SETUP_MARKER: &str = "setup";

pub enum Launch {
    Install,
    Uninstall,
    App { hidden: bool, first_run: bool },
}

impl Launch {
    pub fn detect() -> Self {
        let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
        let has = |name: &str| arguments.iter().any(|argument| argument.eq_ignore_ascii_case(name));

        if has(UNINSTALL_ARGUMENT) {
            return Self::Uninstall;
        }
        if has(INSTALL_ARGUMENT) || (arguments.is_empty() && named_setup()) {
            return Self::Install;
        }
        Self::App { hidden: has(TRAY_ARGUMENT), first_run: has(FIRST_RUN_ARGUMENT) }
    }
}

fn named_setup() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.file_stem().map(|name| name.to_string_lossy().to_lowercase()))
        .is_some_and(|name| name.contains(SETUP_MARKER))
}
