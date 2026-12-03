#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionKind {
    None,
    Cable,
    WiFi,
    Other,
}
