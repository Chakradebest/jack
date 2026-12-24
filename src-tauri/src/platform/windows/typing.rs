//! Types dictated words into the app the person is using, as if they had typed them.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VK_CONTROL, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

pub fn window_in_front() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Types into `window` and nowhere else. Fails instead of typing into the wrong place.
pub fn type_into(window: isize, words: &str) -> Result<(), &'static str> {
    // Held Ctrl or Alt would turn letters into shortcuts.
    let began = Instant::now();
    while [VK_CONTROL, VK_MENU]
        .iter()
        .any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0)
    {
        if began.elapsed() > Duration::from_secs(3) {
            return Err("Let go of the keys, then try again.");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if window_in_front() != window {
        let _ = unsafe { SetForegroundWindow(HWND(window as *mut _)) };
        std::thread::sleep(Duration::from_millis(80));
        if window_in_front() != window {
            return Err("You moved to another window, so nothing was typed.");
        }
    }
    let press = |unit: u16, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wScan: unit,
                dwFlags: KEYEVENTF_UNICODE | flags,
                ..Default::default()
            },
        },
    };
    let keys: Vec<INPUT> = words
        .encode_utf16()
        .flat_map(|u| [press(u, KEYBD_EVENT_FLAGS(0)), press(u, KEYEVENTF_KEYUP)])
        .collect();
    let sent = unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    if sent as usize == keys.len() {
        Ok(())
    } else {
        Err("That app doesn't let Jack type into it.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens a small text box for a few seconds. Run with: cargo test dictated -- --ignored
    #[test]
    #[ignore]
    fn dictated_words_arrive_and_never_go_elsewhere() {
        const BOX: &str = "import tkinter as t,sys\nr=t.Tk();r.title('Jack typing test');r.attributes('-topmost',1)\n\
            e=t.Entry(r,width=60);e.pack();r.update();r.focus_force();e.focus_force();r.update()\n\
            print(int(r.frame(),16),flush=True)\n\
            r.after(2500,lambda:(sys.stdout.buffer.write(e.get().encode()),r.destroy()));r.mainloop()";
        use std::io::{BufRead, Read};
        let mut child = std::process::Command::new("python")
            .args(["-c", BOX])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut id = String::new();
        out.read_line(&mut id).unwrap();
        let window: isize = id.trim().parse().unwrap();
        assert!(
            type_into(1, "must not appear").is_err(),
            "typed without its window"
        );
        type_into(window, "Café, 100% done… ünïcode").unwrap();
        let mut got = String::new();
        out.read_to_string(&mut got).unwrap();
        child.wait().unwrap();
        assert_eq!(got, "Café, 100% done… ünïcode");
    }
}
