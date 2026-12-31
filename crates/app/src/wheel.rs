#[cfg(target_os = "linux")]
pub use crate::platform::wheel::{set, state};

#[cfg(not(target_os = "linux"))]
pub fn state() -> Option<bool> {
    None
}

#[cfg(not(target_os = "linux"))]
pub fn set(_: bool) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}
