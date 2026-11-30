use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Gaming,
    Input,
    Network,
    Performance,
    Privacy,
    Debloat,
    Updates,
}

impl Category {
    pub const OPTIMIZATION: [Category; 6] = [
        Category::Gaming,
        Category::Input,
        Category::Network,
        Category::Performance,
        Category::Privacy,
        Category::Debloat,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Category::Gaming => "gaming",
            Category::Input => "input",
            Category::Network => "network",
            Category::Performance => "performance",
            Category::Privacy => "privacy",
            Category::Debloat => "debloat",
            Category::Updates => "updates",
        }
    }
}
