//! Jack on Windows.

mod apps;
mod helper;
mod icons;
mod mouse;
mod reading;
mod screen;
mod secrets;
mod sound;
mod typing;

pub use apps::open_app;
pub use helper::*;
pub use mouse::Mouse;
pub use reading::*;
pub use screen::*;
pub use secrets::*;
pub use sound::*;
pub use typing::*;

/// Windows already does as it's told.
pub fn insist_on_focus(_: &str) {}
pub fn let_clicks_through(_: &str) {}

/// Gives Jack's window, its taskbar button and its shortcuts the chosen icon.
pub fn wear_icon(window: &tauri::WebviewWindow, png: Vec<u8>, folder: Option<std::path::PathBuf>) {
    if let Ok(window) = window.hwnd() {
        icons::on_taskbar(windows::Win32::Foundation::HWND(window.0 as _), &png);
    }
    if let Some(folder) = folder {
        std::thread::spawn(move || icons::on_shortcuts(&folder, &png));
    }
}
