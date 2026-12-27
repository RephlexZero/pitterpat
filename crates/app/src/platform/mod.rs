#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ask, open, prepare_console};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{ask, autostart_enabled, open, prepare_console, reset_cursor, set_autostart, set_cursor};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{ask, open, prepare_console};
