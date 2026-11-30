#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuVendor {
    Unknown,
    Nvidia,
    Amd,
    Intel,
}
