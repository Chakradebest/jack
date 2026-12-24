//! Jack on Linux, on desktops that use X11.
//!
//! Newer desktops use Wayland, which on purpose doesn't let one app see or point at another.
//! Jack says so there instead of pretending.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::composite::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xinput::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ClipOrdering, ConnectionExt as _, EventMask, ImageFormat,
    KeyButMask, MapState, Window,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use super::shared::{lay_on, png};
use super::Button;
use crate::grounding::{Candidate, Rect};
use crate::screen::{Shot, WindowInfo};

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        _NET_ACTIVE_WINDOW, _NET_CLIENT_LIST, _NET_WM_NAME, _NET_WM_PID, _NET_WM_STATE, _NET_WM_STATE_HIDDEN,
        _NET_WM_WINDOW_TYPE, _NET_WM_WINDOW_TYPE_DESKTOP, _NET_WM_WINDOW_TYPE_DOCK, UTF8_STRING,
    }
}

struct X {
    c: RustConnection,
    root: Window,
    a: Atoms,
}

/// One lasting connection to the screen, or `None` where there is no X11.
fn x() -> Option<&'static X> {
    static SCREEN: OnceLock<Option<X>> = OnceLock::new();
    let connect = || {
        let (c, screen) = x11rb::connect(None).ok()?;
        let root = c.setup().roots[screen].root;
        let a = Atoms::new(&c).ok()?.reply().ok()?;
        let _ = c.composite_query_version(0, 4).ok()?.reply();
        Some(X { c, root, a })
    };
    SCREEN.get_or_init(connect).as_ref()
}

impl X {
    fn numbers(&self, window: Window, name: Atom) -> Vec<u32> {
        let ask = self
            .c
            .get_property(false, window, name, AtomEnum::ANY, 0, 4096);
        let reply = ask.ok().and_then(|r| r.reply().ok());
        reply
            .and_then(|r| r.value32().map(Iterator::collect))
            .unwrap_or_default()
    }

    fn words(&self, window: Window, name: Atom, kind: Atom) -> String {
        let ask = self.c.get_property(false, window, name, kind, 0, 1024);
        let bytes = ask
            .ok()
            .and_then(|r| r.reply().ok())
            .map(|r| r.value)
            .unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn pid(&self, window: Window) -> u32 {
        self.numbers(window, self.a._NET_WM_PID)
            .first()
            .copied()
            .unwrap_or(0)
    }

    fn is_shown(&self, window: Window) -> bool {
        let ask = self.c.get_window_attributes(window);
        ask.ok()
            .and_then(|r| r.reply().ok())
            .is_some_and(|w| w.map_state == MapState::VIEWABLE)
    }

    fn is_desktop(&self, window: Window) -> bool {
        let kinds = self.numbers(window, self.a._NET_WM_WINDOW_TYPE);
        kinds.contains(&self.a._NET_WM_WINDOW_TYPE_DESKTOP)
            || kinds.contains(&self.a._NET_WM_WINDOW_TYPE_DOCK)
    }

    fn clients(&self) -> Vec<Window> {
        self.numbers(self.root, self.a._NET_CLIENT_LIST)
    }

    /// The window itself, or the frame that the desktop put around it.
    fn outermost(&self, mut window: Window) -> Window {
        while let Some(tree) = self.c.query_tree(window).ok().and_then(|r| r.reply().ok()) {
            if tree.parent == self.root || tree.parent == 0 {
                break;
            }
            window = tree.parent;
        }
        window
    }

    /// Everything directly on the screen, from back to front.
    fn stack(&self) -> Vec<Window> {
        self.c
            .query_tree(self.root)
            .ok()
            .and_then(|r| r.reply().ok())
            .map(|t| t.children)
            .unwrap_or_default()
    }

    /// The person's pointer: where it is, and which keys are held.
    fn hand(&self) -> Option<((i32, i32), KeyButMask)> {
        let p = self.c.query_pointer(self.root).ok()?.reply().ok()?;
        Some(((p.root_x.into(), p.root_y.into()), p.mask))
    }

    fn picture(&self, window: Window) -> Option<Shot> {
        let frame = frame_of(window as isize);
        let (w, h) = (u16::try_from(frame.w).ok()?, u16::try_from(frame.h).ok()?);
        let take = |from: u32, x: i32, y: i32| {
            let image = self
                .c
                .get_image(ImageFormat::Z_PIXMAP, from, x as i16, y as i16, w, h, !0)
                .ok()?;
            Some(image.reply().ok()?.data)
        };
        // Desktops keep a whole copy of every window, even of parts covered by others.
        let outer = self.outermost(window);
        let whole = frame_of(outer as isize);
        let copy = self.c.generate_id().ok()?;
        let kept = self
            .c
            .composite_name_window_pixmap(outer, copy)
            .ok()?
            .check()
            .is_ok();
        let image = if kept {
            take(copy, frame.x - whole.x, frame.y - whole.y)
        } else {
            None
        };
        if kept {
            let _ = self.c.free_pixmap(copy);
        }
        let mut pixels = image.or_else(|| take(window, 0, 0))?;
        if pixels.len() != w as usize * h as usize * 4 {
            return None;
        }
        pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p[3] = 255);
        Some(Shot {
            pixels,
            w: w.into(),
            h: h.into(),
        })
    }
}

pub fn visible_windows() -> Result<Vec<WindowInfo>, String> {
    let x = x().ok_or("This desktop doesn't let Jack see other windows. Choose an X11 or Xorg session when you log in.")?;
    let mine = std::process::id();
    let usable = |w: &Window| {
        let hidden = x
            .numbers(*w, x.a._NET_WM_STATE)
            .contains(&x.a._NET_WM_STATE_HIDDEN);
        x.is_shown(*w) && !hidden && !x.is_desktop(*w) && x.pid(*w) != mine
    };
    let describe = |w: Window| {
        let mut title = x.words(w, x.a._NET_WM_NAME, x.a.UTF8_STRING);
        if title.is_empty() {
            title = x.words(w, AtomEnum::WM_NAME.into(), AtomEnum::ANY.into());
        }
        // Two names, each ending in a zero. The second is the app's own.
        let class = x.words(w, AtomEnum::WM_CLASS.into(), AtomEnum::ANY.into());
        let app = class
            .split('\0')
            .filter(|n| !n.is_empty())
            .last()
            .unwrap_or(&title)
            .to_string();
        let mut letters = app.chars();
        let app = letters
            .next()
            .map(|c| c.to_uppercase().chain(letters).collect())
            .unwrap_or_default();
        WindowInfo {
            id: w.into(),
            title,
            app,
        }
    };
    Ok(x.clients()
        .into_iter()
        .filter(usable)
        .map(describe)
        .collect())
}

pub fn frame_of(window: isize) -> Rect {
    let ask = || {
        let x = x()?;
        let size = x.c.get_geometry(window as u32).ok()?.reply().ok()?;
        let at =
            x.c.translate_coordinates(window as u32, x.root, 0, 0)
                .ok()?
                .reply()
                .ok()?;
        Some(Rect {
            x: at.dst_x.into(),
            y: at.dst_y.into(),
            w: size.width.into(),
            h: size.height.into(),
        })
    };
    ask().unwrap_or(Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    })
}

pub fn is_open(window: isize) -> bool {
    x().is_some_and(|x| x.is_shown(window as u32))
}

/// The window, plus the menus and dialogs it has open right now.
pub fn windows_of_app(window: isize) -> Vec<isize> {
    let mut all = vec![window];
    let Some(x) = x() else { return all };
    let (main, pid) = (window as u32, x.pid(window as u32));
    let dialog =
        |w: &Window| x.numbers(*w, AtomEnum::WM_TRANSIENT_FOR.into()).first() == Some(&main);
    // Menus aren't managed by the desktop, so they aren't in its list.
    let menu = |w: &Window| {
        let attributes =
            x.c.get_window_attributes(*w)
                .ok()
                .and_then(|r| r.reply().ok());
        attributes.is_some_and(|a| a.override_redirect && a.map_state == MapState::VIEWABLE)
    };
    let dialogs = x
        .clients()
        .into_iter()
        .filter(|w| *w != main && dialog(w) && x.is_shown(*w));
    let menus = x
        .stack()
        .into_iter()
        .filter(|w| pid != 0 && x.pid(*w) == pid && menu(w));
    all.extend(dialogs.chain(menus).map(|w| w as isize));
    all
}

/// Is the app (or its open menu) really what is visible at this spot?
pub fn is_on_top(window: isize, spot: (i32, i32)) -> bool {
    let Some(x) = x() else { return false };
    let mine = std::process::id();
    let clients: Vec<(Window, Window)> = x
        .clients()
        .into_iter()
        .map(|w| (x.outermost(w), w))
        .collect();
    let app = windows_of_app(window);
    for outer in x.stack().into_iter().rev() {
        let inside = clients
            .iter()
            .find(|(o, _)| *o == outer)
            .map_or(outer, |(_, w)| *w);
        // Jack's own pointer lies over everything, but clicks go through it.
        if x.is_shown(outer) && frame_of(outer as isize).contains(spot) && x.pid(inside) != mine {
            return app.contains(&(inside as isize));
        }
    }
    false
}

/// The window the person is using now, unless it is Jack or the desktop itself.
pub fn in_front() -> Option<isize> {
    let x = x()?;
    let window = *x.numbers(x.root, x.a._NET_ACTIVE_WINDOW).first()?;
    (window != 0 && x.pid(window) != std::process::id() && !x.is_desktop(window))
        .then_some(window as isize)
}

/// Does something to Jack's own window with this title, once it has appeared.
fn with_my_window(title: &'static str, act: impl Fn(&X, Window) + Send + 'static) {
    std::thread::spawn(move || {
        let Some(x) = x() else { return };
        // Twice, because the desktop may still be busy opening it the first time.
        for wait in [120, 400] {
            std::thread::sleep(Duration::from_millis(wait));
            let mine = |w: &Window| {
                x.pid(*w) == std::process::id()
                    && x.words(*w, x.a._NET_WM_NAME, x.a.UTF8_STRING) == title
            };
            if let Some(window) = x.clients().into_iter().chain(x.stack()).find(mine) {
                act(x, window);
                let _ = x.c.flush();
            }
        }
    });
}

/// Linux desktops often refuse to let a program take the keyboard. The person just pressed
/// Jack's key, so ask in the name of the person.
pub fn insist_on_focus(title: &'static str) {
    with_my_window(title, |x, window| {
        let ask = ClientMessageEvent::new(32, window, x.a._NET_ACTIVE_WINDOW, [2, 0, 0, 0, 0]);
        let to = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        let _ = x.c.send_event(false, x.root, to, ask);
    });
}

/// Every click goes to the app below this window: the part that takes clicks is made empty.
pub fn let_clicks_through(title: &'static str) {
    with_my_window(title, |x, window| {
        for w in [window, x.outermost(window)] {
            let _ = x.c.shape_rectangles(
                shape::SO::SET,
                shape::SK::INPUT,
                ClipOrdering::UNSORTED,
                w,
                0,
                0,
                &[],
            );
        }
    });
}

pub fn picture_of(window: isize) -> Result<Shot, String> {
    let x = x().ok_or("This desktop doesn't let Jack see other windows.")?;
    let mut shot = x
        .picture(window as u32)
        .ok_or("The desktop didn't provide a picture of that window.")?;
    let at = frame_of(window);
    for extra in windows_of_app(window).into_iter().skip(1) {
        if let Some(top) = x.picture(extra as u32) {
            lay_on(&mut shot, at, &top, frame_of(extra));
        }
    }
    Ok(shot)
}

/// Not asked for on Linux yet, so everything is found by reading.
pub fn controls(_: isize) -> Vec<Candidate> {
    vec![]
}

/// Reads text in a picture with Tesseract. Positions are inside the picture.
pub fn read_text(shot: &Shot) -> Result<Vec<(String, Rect)>, String> {
    let missing = |_| {
        "Jack needs the free program “tesseract-ocr” to read the screen. Install it with your system's app store.".to_string()
    };
    let mut reader = Command::new("tesseract")
        .args(["stdin", "stdout", "--psm", "11", "tsv"])
        .env("OMP_THREAD_LIMIT", "4")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(missing)?;
    let picture = png(shot)?;
    let mut input = reader.stdin.take().ok_or("Tesseract didn't listen.")?;
    let sending = std::thread::spawn(move || input.write_all(&picture));
    let output = reader.wait_with_output().map_err(|e| e.to_string())?;
    let _ = sending.join();
    Ok(read_table(&String::from_utf8_lossy(&output.stdout)))
}

/// Tesseract answers with a table: level, page, block, paragraph, line, word, x, y, w, h, how sure, text.
fn read_table(table: &str) -> Vec<(String, Rect)> {
    let word = |line: &str| {
        let parts: Vec<&str> = line.split('\t').collect();
        let number = |i: usize| parts.get(i)?.parse::<f32>().ok();
        // The lines around buttons are often taken for a "|" or a "[".
        let text = parts
            .get(11)?
            .trim_matches(|c: char| c.is_whitespace() || "|[]{}_~".contains(c));
        let sure =
            number(0)? == 5.0 && number(10)? > 35.0 && text.chars().any(char::is_alphanumeric);
        let rect = Rect {
            x: number(6)? as i32,
            y: number(7)? as i32,
            w: number(8)? as i32,
            h: number(9)? as i32,
        };
        sure.then(|| (text.to_string(), rect))
    };
    table.lines().filter_map(word).collect()
}

/// Where the person's own pointer is.
pub fn pointer() -> (i32, i32) {
    x().and_then(X::hand).map_or((0, 0), |(at, _)| at)
}

pub(super) fn modifiers_held() -> bool {
    let held = x()
        .and_then(X::hand)
        .map(|(_, keys)| u16::from(keys))
        .unwrap_or(0);
    held & u16::from(KeyButMask::CONTROL | KeyButMask::MOD1 | KeyButMask::SHIFT) != 0
}

/// Tells the lesson about each press and release of the left mouse button.
pub struct Mouse {
    pub events: Receiver<Button>,
    done: Arc<AtomicBool>,
}

impl Mouse {
    pub fn listen() -> Option<Self> {
        let screen = x()?;
        let (c, _) = x11rb::connect(None).ok()?;
        c.xinput_xi_query_version(2, 2).ok()?.reply().ok()?;
        let wanted =
            xinput::XIEventMask::RAW_BUTTON_PRESS | xinput::XIEventMask::RAW_BUTTON_RELEASE;
        let all = xinput::EventMask {
            deviceid: xinput::Device::ALL_MASTER.into(),
            mask: vec![wanted],
        };
        c.xinput_xi_select_events(screen.root, &[all])
            .ok()?
            .check()
            .ok()?;
        let (send, events) = mpsc::channel();
        let done = Arc::new(AtomicBool::new(false));
        let stop = done.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                let button = match c.poll_for_event() {
                    Ok(Some(Event::XinputRawButtonPress(e))) if e.detail == 1 => {
                        Button::Down as fn(i32, i32) -> Button
                    }
                    Ok(Some(Event::XinputRawButtonRelease(e))) if e.detail == 1 => Button::Up,
                    Ok(Some(_)) => continue,
                    Ok(None) => {
                        std::thread::sleep(Duration::from_millis(4));
                        continue;
                    }
                    Err(_) => return,
                };
                let (x, y) = pointer();
                if send.send(button(x, y)).is_err() {
                    return;
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs a desktop with X11, python3-tk and xdotool.
    /// Run from the Jack folder: cargo test real_desktop -- --ignored --nocapture
    #[test]
    #[ignore]
    fn works_on_a_real_desktop() {
        let mut app = Command::new("python3")
            .arg("../tests/practice_app.py")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_secs(3));
        let found = visible_windows().unwrap();
        let window = found
            .iter()
            .find(|w| w.title == "Practice Editor")
            .expect("the window is listed")
            .id as isize;
        assert!(is_open(window));
        assert_eq!(in_front(), Some(window), "it is in front");
        let frame = frame_of(window);
        let shot = picture_of(window).unwrap();
        assert_eq!((shot.w as i32, shot.h as i32), (frame.w, frame.h));
        let words = read_text(&shot.doubled()).unwrap();
        println!(
            "{frame:?}, read: {}",
            words
                .iter()
                .map(|w| w.0.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        );
        let (_, r) = words
            .iter()
            .find(|w| w.0 == "Effects")
            .expect("a button is read");
        let spot = (frame.x + (r.x + r.w / 2) / 2, frame.y + (r.y + r.h / 2) / 2);
        assert!(is_on_top(window, spot));
        let mouse = Mouse::listen().expect("clicks can be noticed");
        std::thread::sleep(Duration::from_millis(200));
        let at = [spot.0.to_string(), spot.1.to_string()];
        assert!(Command::new("xdotool")
            .args(["mousemove", &at[0], &at[1], "click", "1"])
            .status()
            .unwrap()
            .success());
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(pointer(), spot);
        let clicks: Vec<Button> = mouse.events.try_iter().collect();
        assert_eq!(
            clicks,
            [Button::Down(spot.0, spot.1), Button::Up(spot.0, spot.1)]
        );
        assert!(
            !shot.looks_like(&picture_of(window).unwrap()),
            "the click changed the picture"
        );
        app.kill().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        assert!(!is_open(window));
    }

    #[test]
    fn the_table_of_words_is_read() {
        let table = "level\tpage\tblock\tpar\tline\tword\tleft\ttop\twidth\theight\tconf\ttext\n\
            4\t1\t1\t1\t1\t0\t5\t5\t90\t20\t-1\t\n5\t1\t1\t1\t1\t1\t5\t6\t40\t20\t96.5\tAdd\n5\t1\t1\t1\t1\t2\t50\t6\t20\t20\t12\tzz\n5\t1\t1\t1\t1\t3\t60\t6\t4\t20\t95\t|\n";
        assert_eq!(
            read_table(table),
            [(
                "Add".to_string(),
                Rect {
                    x: 5,
                    y: 6,
                    w: 40,
                    h: 20
                }
            )]
        );
    }
}

/// Not on Linux yet.
pub fn open_app(_: &str) -> Option<String> {
    None
}
