//! Everything that is done differently on Windows and on macOS.
#[cfg_attr(windows, path = "sys/win.rs")] #[cfg_attr(target_os = "macos", path = "sys/mac.rs")]
mod os;
pub use os::*;

/// A place on the desktop in physical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point { pub x: i32, pub y: i32 }
