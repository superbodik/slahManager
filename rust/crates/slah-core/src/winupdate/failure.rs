#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateFailure {
    ServiceDisabled,
    Offline,
    NotElevated,
    Other,
}

impl UpdateFailure {
    pub fn from_code(code: u32) -> Self {
        match code {
            0x8007_0422 | 0x8024_A000 => UpdateFailure::ServiceDisabled,
            0x8024_402C | 0x8007_2EE7 | 0x8007_2EFD | 0x8024_401C => UpdateFailure::Offline,
            0x8007_0005 | 0x8024_0044 => UpdateFailure::NotElevated,
            _ => UpdateFailure::Other,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            UpdateFailure::ServiceDisabled => "servicedisabled",
            UpdateFailure::Offline => "offline",
            UpdateFailure::NotElevated => "notelevated",
            UpdateFailure::Other => "other",
        }
    }
}
