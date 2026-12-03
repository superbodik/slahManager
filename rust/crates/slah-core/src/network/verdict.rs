#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteVerdict {
    Clean,
    Home,
    Provider,
    Internet,
    Unreachable,
}

impl RouteVerdict {
    pub fn key(self) -> &'static str {
        match self {
            RouteVerdict::Clean => "clean",
            RouteVerdict::Home => "home",
            RouteVerdict::Provider => "provider",
            RouteVerdict::Internet => "internet",
            RouteVerdict::Unreachable => "unreachable",
        }
    }
}
