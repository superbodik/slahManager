#[derive(Clone, Copy, Debug)]
pub struct FirstRunPlan {
    pub apply_recommended: bool,
    pub enable_game_boost: bool,
    pub enable_startup: bool,
    pub install_drivers: bool,
}

impl Default for FirstRunPlan {
    fn default() -> Self {
        Self { apply_recommended: true, enable_game_boost: true, enable_startup: true, install_drivers: true }
    }
}
