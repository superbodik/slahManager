mod cleanup;
mod install;
mod registration;
mod shortcuts;
mod targets;
mod uninstall;

pub use install::install;
pub use registration::{installed_version, refresh_version};
pub use targets::{InstallTargets, TEST_OVERRIDE};
pub use uninstall::{remove_files, uninstall};
