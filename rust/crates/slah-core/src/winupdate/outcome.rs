#[derive(Clone, Debug, Default)]
pub struct InstallOutcome {
    pub installed: Vec<String>,
    pub failed: usize,
    pub reboot_required: bool,
}
