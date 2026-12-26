#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{open, prepare_console};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{autostart_enabled, open, prepare_console, reset_cursor, set_autostart, set_cursor};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{open, prepare_console};
