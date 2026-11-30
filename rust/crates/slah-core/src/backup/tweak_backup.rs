use serde::{Deserialize, Serialize};

use super::Snapshot;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TweakBackup {
    pub tweak_id: String,
    pub created_utc: String,
    pub snapshots: Vec<Snapshot>,
}
