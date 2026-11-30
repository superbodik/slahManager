use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScriptOperation {
    pub prelude: String,
    pub check: String,
    pub capture: String,
    pub apply: String,
    pub restore: String,
}
