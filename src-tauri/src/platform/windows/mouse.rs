//! Tells the lesson about each press and release of the left mouse button, wherever it
//! happens. Runs only while a lesson does, never changes a click, and keeps nothing.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;

use crate::platform::Button;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, MSG,
    MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT,
};

/// Windows calls a plain function, so the way back to the lesson has to live here.
static LISTENER: Mutex<Option<Sender<Button>>> = Mutex::new(None);

pub struct Mouse {
    pub events: Receiver<Button>,
    thread: u32,
}

impl Mouse {
    pub fn listen() -> Option<Self> {
        let (send, events) = mpsc::channel();
        *LISTENER.lock().unwrap() = Some(send);
        let (ready, started) = mpsc::channel();
        std::thread::spawn(move || {
            // SAFETY: the hook belongs to this thread, which handles its messages until told
            // to quit and then removes the hook again.
            unsafe {
                let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(notice), None, 0);
                let _ = ready.send(hook.is_ok().then(|| GetCurrentThreadId()));
                let Ok(hook) = hook else { return };
                let mut message = MSG::default();
                while GetMessageW(&mut message, None, 0, 0).0 > 0 {}
                let _ = UnhookWindowsHookEx(hook);
            }
        });
        Some(Self {
            events,
            thread: started.recv().ok()??,
        })
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        // SAFETY: only asks our own thread to finish.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

unsafe extern "system" fn notice(code: i32, kind: WPARAM, data: LPARAM) -> LRESULT {
    if code >= 0 && (kind.0 as u32 == WM_LBUTTONDOWN || kind.0 as u32 == WM_LBUTTONUP) {
        // SAFETY: for this kind of message Windows passes a valid MSLLHOOKSTRUCT.
        let at = unsafe { (*(data.0 as *const MSLLHOOKSTRUCT)).pt };
        let button = if kind.0 as u32 == WM_LBUTTONDOWN {
            Button::Down(at.x, at.y)
        } else {
            Button::Up(at.x, at.y)
        };
        // Never make the person's mouse wait: skip it if the lock is taken.
        if let Ok(listener) = LISTENER.try_lock() {
            if let Some(send) = &*listener {
                let _ = send.send(button);
            }
        }
    }
    // SAFETY: always passes the click on, unchanged.
    unsafe { CallNextHookEx(None, code, kind, data) }
}
