//! Windows' own ways to list, measure and picture windows.

use std::sync::mpsc;
use std::time::Duration;

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetCursorPos, GetForegroundWindow, GetWindow,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, WindowFromPoint, GA_ROOT,
    GW_OWNER,
};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::{ImageEncoder, ImageEncoderPixelFormat, ImageFormat};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

use crate::grounding::Rect;
use crate::screen::{Shot, WindowInfo};

fn describe(window: &Window) -> Option<WindowInfo> {
    let title = window.title().ok().filter(|t| !t.trim().is_empty())?;
    let mut app = tidy_name(&window.process_name().unwrap_or_default());
    // Windows hosts its own newer apps in one shared program, so use the title instead.
    if app == "ApplicationFrameHost" {
        app = title.clone();
    }
    Some(WindowInfo {
        id: window.as_raw_hwnd() as i64,
        title,
        app,
    })
}

/// "brave.exe" becomes "Brave".
fn tidy_name(program: &str) -> String {
    let name = match program.rsplit_once('.') {
        Some((name, end)) if end.eq_ignore_ascii_case("exe") => name,
        _ => program,
    };
    let mut letters = name.chars();
    letters
        .next()
        .map(|c| c.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn handle(window: isize) -> HWND {
    HWND(window as *mut std::ffi::c_void)
}

fn process_of(hwnd: HWND) -> u32 {
    let mut id = 0;
    // SAFETY: fills in our own number; a closed window just leaves it at 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut id)) };
    id
}

/// The window's visible edges on screen, in real pixels.
pub fn frame_of(window: isize) -> Rect {
    let mut r = RECT::default();
    let size = std::mem::size_of::<RECT>() as u32;
    // SAFETY: Windows writes one RECT into our own variable.
    unsafe {
        let _ = DwmGetWindowAttribute(
            handle(window),
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast(),
            size,
        );
    }
    Rect {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    }
}

pub fn is_open(window: isize) -> bool {
    // SAFETY: only asks about the handle.
    unsafe { IsWindow(Some(handle(window))).as_bool() && !IsIconic(handle(window)).as_bool() }
}

/// The window, plus the menus and dialogs it has open right now.
pub fn windows_of_app(window: isize) -> Vec<isize> {
    unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the Vec below, which outlives this call.
        unsafe { (*(list.0 as *mut Vec<HWND>)).push(hwnd) };
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: EnumWindows finishes before `all` is used again.
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&raw mut all as isize));
    }
    let (main, process) = (handle(window), process_of(handle(window)));
    let belongs = |hwnd: HWND| unsafe {
        hwnd != main
            && process_of(hwnd) == process
            && IsWindowVisible(hwnd).as_bool()
            && (GetWindow(hwnd, GW_OWNER).is_ok_and(|o| o == main) || is_menu(hwnd))
    };
    let extra = all
        .into_iter()
        .filter(|h| belongs(*h))
        .map(|h| h.0 as isize);
    std::iter::once(window).chain(extra).collect()
}

fn class_of(hwnd: HWND) -> String {
    let mut name = [0u16; 32];
    // SAFETY: Windows writes at most 32 characters into our own buffer.
    let n = unsafe { windows::Win32::UI::WindowsAndMessaging::GetClassNameW(hwnd, &mut name) };
    String::from_utf16_lossy(&name[..n as usize])
}

/// Windows gives every standard menu this class name.
fn is_menu(hwnd: HWND) -> bool {
    class_of(hwnd) == "#32768"
}

/// The taskbar and the wallpaper count as windows, but nobody wants help with those.
fn is_desktop(hwnd: HWND) -> bool {
    ["Shell_TrayWnd", "Progman", "WorkerW"].contains(&class_of(hwnd).as_str())
}

/// Is the app (or its open menu) really what is visible at this spot?
pub fn is_on_top(window: isize, (x, y): (i32, i32)) -> bool {
    // SAFETY: only asks which window is at a point.
    let there = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    windows_of_app(window).contains(&(there.0 as isize))
}

/// The window the person is using now, unless it is Jack or the desktop itself.
pub fn in_front() -> Option<isize> {
    // SAFETY: only asks for the current window.
    let hwnd = unsafe { GetForegroundWindow() };
    let process = process_of(hwnd);
    (!hwnd.is_invalid() && process != 0 && process != std::process::id() && !is_desktop(hwnd))
        .then_some(hwnd.0 as isize)
}

/// Minimised windows have no picture; "cloaked" ones are hidden by Windows.
fn can_be_seen(window: &Window) -> bool {
    let hwnd = HWND(window.as_raw_hwnd());
    let mut cloaked = 0u32;
    // SAFETY: Windows only reads the handle and fills in our own 4-byte number.
    unsafe {
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        cloaked == 0 && !IsIconic(hwnd).as_bool()
    }
}

/// Windows the person may choose from: visible, not blocked, and not Jack itself.
pub fn visible_windows() -> Result<Vec<WindowInfo>, String> {
    let me = std::process::id();
    Ok(Window::enumerate()
        .map_err(|e| e.to_string())?
        .iter()
        .filter(|w| w.is_valid() && can_be_seen(w) && w.process_id().is_ok_and(|p| p != me))
        .filter_map(describe)
        .filter(|w| w.title != "Program Manager")
        .collect())
}

struct OnePicture(mpsc::Sender<Shot>);

impl GraphicsCaptureApiHandler for OnePicture {
    type Flags = mpsc::Sender<Shot>;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self(ctx.flags))
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let (width, height) = (frame.width(), frame.height());
        let mut packed = Vec::new();
        let pixels = frame.buffer()?.as_nopadding_buffer(&mut packed).to_vec();
        let _ = self.0.send(Shot {
            pixels,
            w: width,
            h: height,
        });
        control.stop();
        Ok(())
    }
}

pub fn picture_of(window: isize) -> Result<Shot, String> {
    let take = |border, extra| {
        let (send, receive) = mpsc::channel();
        let settings = Settings::new(
            Window::from_raw_hwnd(window as *mut std::ffi::c_void),
            CursorCaptureSettings::WithoutCursor,
            border,
            extra,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Bgra8,
            send,
        );
        let control = OnePicture::start_free_threaded(settings).map_err(|e| e.to_string())?;
        let result = receive.recv_timeout(Duration::from_secs(3));
        let _ = control.stop();
        result.map_err(|_| "Windows didn't provide a picture of that window.".to_string())
    };
    // Jack shows its own "seeing" sign, so the yellow Windows border isn't needed.
    // Older versions of Windows 11 don't offer these two choices.
    take(
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Include,
    )
    .or_else(|_| {
        take(
            DrawBorderSettings::Default,
            SecondaryWindowSettings::Default,
        )
    })
}

pub fn png(shot: &Shot) -> Result<Vec<u8>, String> {
    ImageEncoder::new(ImageFormat::Png, ImageEncoderPixelFormat::Bgra8)
        .and_then(|e| e.encode(&shot.pixels, shot.w, shot.h))
        .map_err(|e| e.to_string())
}

/// Where the person's own pointer is.
pub fn pointer() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: Windows fills in our own point.
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_names_are_tidied() {
        assert_eq!(tidy_name("Explorer.EXE"), "Explorer");
        assert_eq!(tidy_name("brave.exe"), "Brave");
        assert_eq!(tidy_name(""), "");
    }
}

/// Is a game, a video or a presentation filling the screen?
pub fn screen_is_taken() -> bool {
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    // SAFETY: only asks Windows what is going on.
    let state = unsafe { SHQueryUserNotificationState() };
    state.is_ok_and(|s| {
        [
            QUNS_BUSY,
            QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        ]
        .contains(&s)
    })
}

/// How long ago the person last used the mouse or keyboard. Windows says only when, never what.
pub fn idle() -> Option<std::time::Duration> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: Windows fills in the one number of our own struct.
    let known = unsafe { GetLastInputInfo(&raw mut last) }.as_bool();
    // SAFETY: only reads the clock.
    let now = unsafe { GetTickCount() };
    known.then(|| std::time::Duration::from_millis(now.wrapping_sub(last.dwTime).into()))
}
