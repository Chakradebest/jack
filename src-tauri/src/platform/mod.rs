//! Everything that differs between Windows, Mac and Linux. Each folder or file here offers the
//! same functions, so the rest of Jack never needs to know which system it runs on.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(windows))]
mod shared;
#[cfg(not(windows))]
pub use shared::*;

/// A press or release of the left mouse button, in real pixels on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Button {
    Down(i32, i32),
    Up(i32, i32),
}
