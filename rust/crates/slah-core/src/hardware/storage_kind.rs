#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Unknown,
    Hdd,
    Ssd,
    Nvme,
}
