#[derive(Clone, Debug)]
pub struct UpdateItem {
    pub id: String,
    pub title: String,
    pub category: String,
    pub version: String,
    pub size_bytes: u64,
    pub security: bool,
}
