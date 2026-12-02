use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename = "AcerGamingFunction")]
pub struct AcerGamingFunction {
    #[serde(rename = "__Path")]
    pub path: String,
}

#[derive(Serialize)]
pub struct ReadInput {
    #[serde(rename = "gmInput")]
    pub gm_input: u32,
}

#[derive(Serialize)]
pub struct WriteInput {
    #[serde(rename = "gmInput")]
    pub gm_input: u64,
}

#[derive(Deserialize)]
pub struct ReadOutput {
    #[serde(rename = "gmOutput")]
    pub gm_output: u64,
}

#[derive(Deserialize)]
pub struct WriteOutput {
    #[serde(rename = "gmOutput")]
    pub gm_output: u32,
}
