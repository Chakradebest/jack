//! Jack on a Mac.
//!
//! macOS measures windows in points, and Jack in real pixels. On a sharp screen one point is
//! two pixels, so everything that comes from macOS is multiplied here, and only here.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Duration;

use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventType,
};
use objc2_foundation::{NSArray, NSData, NSDictionary};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};
use xcap::{Monitor, Window};

use super::shared::{lay_on, png};
use super::Button;
use crate::grounding::{Candidate, Rect};
use crate::screen::{Shot, WindowInfo};

/// Parts of macOS itself, which count as windows but are never what someone wants help with.
const SYSTEM: [&str; 7] = [
    "Dock",
    "Window Server",
    "Control Center",
    "Control Centre",
    "Notification Center",
    "Notification Centre",
    "Spotlight",
];

/// Every window on screen, front to back.
fn on_screen() -> Vec<Window> {
    let mut all = Window::all().unwrap_or_default();
    all.retain(|w| !w.app_name().is_ok_and(|n| SYSTEM.contains(&n.as_str())));
    all.sort_by_key(|w| std::cmp::Reverse(w.z().unwrap_or(0)));
    all
}

fn find(window: isize) -> Option<Window> {
    Window::all()
        .ok()?
        .into_iter()
        .find(|w| w.id().is_ok_and(|id| id as isize == window))
}

fn is_mine(window: &Window) -> bool {
    window.pid().is_ok_and(|p| p == std::process::id())
}

fn frame(w: &Window) -> Option<Rect> {
    let scale = w.current_monitor().ok()?.scale_factor().ok()?;
    let real = |points: f32| (points * scale).round() as i32;
    Some(Rect {
        x: real(w.x().ok()? as f32),
        y: real(w.y().ok()? as f32),
        w: real(w.width().ok()? as f32),
        h: real(w.height().ok()? as f32),
    })
}

pub fn visible_windows() -> Result<Vec<WindowInfo>, String> {
    let describe = |w: &Window| {
        let app = w.app_name().ok()?;
        // Without the "Screen Recording" permission macOS hides every title.
        let title = w
            .title()
            .ok()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| app.clone());
        let big = w.width().ok()? > 80 && w.height().ok()? > 80;
        big.then(|| {
            Some(WindowInfo {
                id: w.id().ok()?.into(),
                title,
                app,
            })
        })?
    };
    Ok(on_screen()
        .iter()
        .filter(|w| !is_mine(w))
        .filter_map(describe)
        .collect())
}

pub fn frame_of(window: isize) -> Rect {
    find(window).as_ref().and_then(frame).unwrap_or(Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    })
}

pub fn is_open(window: isize) -> bool {
    find(window).is_some_and(|w| !w.is_minimized().unwrap_or(false))
}

/// The window, plus the menus and dialogs its app has open right now.
pub fn windows_of_app(window: isize) -> Vec<isize> {
    let all = on_screen();
    let id = |w: &Window| w.id().map_or(0, |i| i as isize);
    let app = all
        .iter()
        .find(|w| id(w) == window)
        .and_then(|w| w.pid().ok());
    let area = all.iter().find(|w| id(w) == window).and_then(frame);
    let belongs = |w: &&Window| {
        // Another whole window of the same app isn't part of this one, but a menu inside it is.
        let small = area
            .zip(frame(w))
            .is_some_and(|(a, f)| f.w < a.w && f.h < a.h && a.grown(4).contains(f.center()));
        id(w) != window && app.is_some() && w.pid().ok() == app && small
    };
    std::iter::once(window)
        .chain(all.iter().filter(belongs).map(id))
        .collect()
}

/// Is the app (or its open menu) really what is visible at this spot?
pub fn is_on_top(window: isize, spot: (i32, i32)) -> bool {
    let all = on_screen();
    let there = all
        .iter()
        .find(|w| !is_mine(w) && frame(w).is_some_and(|f| f.contains(spot)));
    let id = there.and_then(|w| w.id().ok());
    id.is_some_and(|id| windows_of_app(window).contains(&(id as isize)))
}

/// The window the person is using now, unless it is Jack or the desktop itself.
pub fn in_front() -> Option<isize> {
    let all = on_screen();
    let window = all.iter().find(|w| w.is_focused().unwrap_or(false))?;
    (!is_mine(window)).then(|| window.id().ok().map(|i| i as isize))?
}

/// macOS already does as it's told.
pub fn insist_on_focus(_: &str) {}
pub fn let_clicks_through(_: &str) {}

pub fn picture_of(window: isize) -> Result<Shot, String> {
    let take = |id: isize| {
        let picture = find(id)?.capture_image().ok()?;
        let (w, h) = picture.dimensions();
        let mut pixels = picture.into_raw();
        pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p.swap(0, 2));
        Some(Shot { pixels, w, h })
    };
    let refused = "macOS didn't let Jack see that window. Allow Jack under System Settings, Privacy & Security, Screen Recording, then open Jack again.";
    let mut shot = take(window).ok_or(refused)?;
    let at = frame_of(window);
    for extra in windows_of_app(window).into_iter().skip(1) {
        if let Some(top) = take(extra) {
            lay_on(&mut shot, at, &top, frame_of(extra));
        }
    }
    Ok(shot)
}

/// Not asked for on a Mac yet, so everything is found by reading.
pub fn controls(_: isize) -> Vec<Candidate> {
    vec![]
}

/// Reads text in a picture with macOS's own offline reader. Positions are inside the picture.
pub fn read_text(shot: &Shot) -> Result<Vec<(String, Rect)>, String> {
    let picture = NSData::with_bytes(&png(shot)?);
    let mut found = Vec::new();
    // SAFETY: ordinary calls on objects made here, all on this thread.
    unsafe {
        let options = NSDictionary::<objc2_vision::VNImageOption, AnyObject>::new();
        let reader = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &picture,
            &options,
        );
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(false); // button names aren't sentences
        let asked: &VNRequest = &request;
        reader
            .performRequests_error(&NSArray::from_slice(&[asked]))
            .map_err(|e| e.to_string())?;
        for line in request.results().iter().flat_map(|all| all.iter()) {
            let Some(best) = line.topCandidates(1).firstObject() else {
                continue;
            };
            // From 0 to 1, measured from the bottom left.
            let b = line.boundingBox();
            let (w, h) = (shot.w as f64, shot.h as f64);
            let rect = Rect {
                x: (b.origin.x * w) as i32,
                y: ((1.0 - b.origin.y - b.size.height) * h) as i32,
                w: (b.size.width * w) as i32,
                h: (b.size.height * h) as i32,
            };
            found.push((best.string().to_string(), rect));
        }
    }
    Ok(found)
}

/// Where the person's own pointer is.
pub fn pointer() -> (i32, i32) {
    let at = CGEvent::location(CGEvent::new(None).as_deref());
    let screen = Monitor::from_point(at.x as i32, at.y as i32);
    let scale = screen
        .ok()
        .and_then(|m| m.scale_factor().ok())
        .unwrap_or(1.0) as f64;
    ((at.x * scale) as i32, (at.y * scale) as i32)
}

pub(super) fn modifiers_held() -> bool {
    let keys = CGEventFlags::MaskControl
        | CGEventFlags::MaskAlternate
        | CGEventFlags::MaskCommand
        | CGEventFlags::MaskShift;
    CGEventSource::flags_state(CGEventSourceStateID::HIDSystemState).intersects(keys)
}

/// Tells the lesson about each press and release of the left mouse button. macOS counts them,
/// and reading the counters needs no permission.
pub struct Mouse {
    pub events: Receiver<Button>,
    done: Arc<AtomicBool>,
}

impl Mouse {
    pub fn listen() -> Option<Self> {
        let count = |kind| {
            CGEventSource::counter_for_event_type(CGEventSourceStateID::HIDSystemState, kind)
        };
        let (send, events) = mpsc::channel();
        let done = Arc::new(AtomicBool::new(false));
        let stop = done.clone();
        std::thread::spawn(move || {
            let mut before = (
                count(CGEventType::LeftMouseDown),
                count(CGEventType::LeftMouseUp),
            );
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
                let now = (
                    count(CGEventType::LeftMouseDown),
                    count(CGEventType::LeftMouseUp),
                );
                let (x, y) = pointer();
                if now.0 != before.0 {
                    let _ = send.send(Button::Down(x, y));
                }
                if now.1 != before.1 {
                    let _ = send.send(Button::Up(x, y));
                }
                before = now;
            }
        });
        Some(Self { events, done })
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
    }
}

/// Opens the app with this name.
pub fn open_app(name: &str) -> Option<String> {
    let done = std::process::Command::new("/usr/bin/open")
        .args(["-a", name])
        .status();
    done.is_ok_and(|s| s.success()).then(|| name.to_string())
}
