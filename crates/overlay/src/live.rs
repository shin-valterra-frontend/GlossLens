//! What is behind the window, taken from the screen about 30 times a second. Only the part behind the glass is copied out.
#[cfg_attr(windows, path = "live/win.rs")] #[cfg_attr(target_os = "macos", path = "live/mac.rs")]
mod os;
pub use os::*;

/// A rectangle of the desktop: left, top, width, height in physical pixels.
pub type Area = [i32; 4];
/// Latest picture: where it was taken and its BGRA pixels, tightly packed.
#[derive(Default)]
pub struct Shot { pub area: Area, pub px: Vec<u8>, pub dark_frames: u32 }
impl Shot {
    /// Counts pictures that are black all over, as protected video is.
    fn put(&mut self, area: Area, px: Vec<u8>) {
        let n = px.len() / 4; let sum: u64 = px.chunks_exact(4).step_by(37).map(|p| p[0].max(p[1]).max(p[2]) as u64).sum(); let black = sum < 2 * (n / 37).max(1) as u64;
        self.dark_frames = if black { self.dark_frames + 1 } else { 0 }; self.area = area; self.px = px;
    }
}

/// Accessibility settings of the system that change how the overlay looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access { pub motion: bool, pub contrast: bool }
