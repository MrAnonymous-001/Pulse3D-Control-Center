//! Everything that differs between operating systems, behind one interface.
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct App {
    pub exe: String,
    pub volume: f32,
}

pub const PLAY_PAUSE: u16 = 0xB3;
pub const NEXT_TRACK: u16 = 0xB0;
pub const PREV_TRACK: u16 = 0xB1;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use crate::linux::*;

/// Settings directory. `P3D_DATA_DIR` overrides it (used by tests).
pub fn data_dir() -> PathBuf {
    std::env::var_os("P3D_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(default_data_dir)
}
