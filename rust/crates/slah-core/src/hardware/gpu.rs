use super::GpuVendor;

#[derive(Clone, Debug)]
pub struct Gpu {
    pub name: String,
    pub vendor: GpuVendor,
    pub discrete: bool,
    pub driver_version: String,
}
