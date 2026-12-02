mod client;
mod installer;
mod manifest;
mod release;
mod source;
mod verifier;

pub use client::{UpdateClient, UpdateError};
pub use installer::{cleanup_previous, install};
pub use manifest::UpdateManifest;
pub use release::AppRelease;
pub use source::is_newer;
