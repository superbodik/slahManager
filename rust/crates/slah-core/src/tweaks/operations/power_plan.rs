use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlanOperation {
    pub source_guid: String,
    pub target_guid: String,
    pub name: String,
}
