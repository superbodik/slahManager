use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledTaskOperation {
    pub path: String,
    pub name: String,
}
