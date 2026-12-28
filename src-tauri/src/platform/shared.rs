//! What Mac and Linux can do in the same way.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use enigo::{Enigo, Keyboard, Settings};
use sherpa_onnx::LinearResampler;
use tokio::process::Command;

use super::{in_front, modifiers_held};
use crate::grounding::Rect;
use crate::screen::Shot;
use crate::voice::Sound;

pub fn png(shot: &Shot) -> Result<Vec<u8>, String> {
    let mut colours = shot.pixels.clone();
    for p in colours.as_chunks_mut::<4>().0 {
        p.swap(0, 2); // blue first becomes red first
    }
    let mut file = Vec::new();
    let mut picture = png::Encoder::new(&mut file, shot.w, shot.h);
    picture.set_color(png::ColorType::Rgba);
    picture.set_depth(png::BitDepth::Eight);
    picture.set_compression(png::Compression::Fast);
    let text = |e: png::EncodingError| e.to_string();
    picture
        .write_header()
        .and_then(|mut w| w.write_image_data(&colours))
        .map_err(text)?;
    Ok(file)
}

/// Draws an open menu onto the picture of its app. Both places are on the screen.
pub(super) fn lay_on(base: &mut Shot, at: Rect, top: &Shot, place: Rect) {
    let part = place.clipped(at);
    for y in 0..part.h {
        let from = (((y + part.y - place.y) * top.w as i32 + part.x - place.x) * 4) as usize;
        let to = (((y + part.y - at.y) * base.w as i32 + part.x - at.x) * 4) as usize;
        let length = part.w as usize * 4;
        if from + length <= top.pixels.len() && to + length <= base.pixels.len() {
            base.pixels[to..to + length].copy_from_slice(&top.pixels[from..from + length]);
        }
    }
}

/// Asks the password store without ever freezing Jack. It may be missing, slow, or waiting for
/// the person to unlock it.
fn ask_store<T: Send + 'static>(
    patience: Duration,
    ask: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (send, answer) = mpsc::channel();
    std::thread::spawn(move || send.send(ask()));
    answer.recv_timeout(patience).ok()
}

pub fn read_secret(name: &str) -> Option<String> {
    // Once it hasn't answered, it's not asked again until a key is saved.
    if NO_ANSWER.load(Ordering::SeqCst) {
        return None;
    }
    let entry = name.to_string();
    let read = move || {
        keyring::Entry::new("Jack", &entry)
            .ok()?
            .get_password()
            .ok()
    };
    let answer = ask_store(Duration::from_millis(1500), read);
    NO_ANSWER.store(answer.is_none(), Ordering::SeqCst);
    answer.flatten()
}

static NO_ANSWER: AtomicBool = AtomicBool::new(false);

pub fn write_secret(name: &str, key: &str) -> Result<(), String> {
    let (entry, key) = (name.to_string(), key.to_string());
    let write = move || {
        let entry = keyring::Entry::new("Jack", &entry).map_err(|e| e.to_string())?;
        if key.is_empty() {
            let _ = entry.delete_credential(); // failing because there was none is fine
            return Ok(());
        }
        entry.set_password(&key).map_err(|e| e.to_string())
    };
    // Long enough to type a password, if the system asks for one.
    let answer = ask_store(Duration::from_secs(60), write);
    NO_ANSWER.store(answer.is_none(), Ordering::SeqCst);
    let answer = answer.unwrap_or(Err("it didn't answer".into()));
    answer.map_err(|e| format!("Your system's password store said no: {e}"))
}

pub fn window_in_front() -> isize {
    in_front().unwrap_or(0)
}

/// Types into `window` and nowhere else. Fails instead of typing into the wrong place.
pub fn type_into(window: isize, words: &str) -> Result<(), &'static str> {
    // Held keys would turn letters into shortcuts.
    let began = Instant::now();
    while modifiers_held() {
        if began.elapsed() > Duration::from_secs(3) {
            return Err("Let go of the keys, then try again.");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if window == 0 || window_in_front() != window {
        return Err("You moved to another window, so nothing was typed.");
    }
    let mut keyboard = Enigo::new(&Settings::default())
        .map_err(|_| "Your system doesn't let Jack type. Allow it in the privacy settings.")?;
    keyboard
        .text(words)
        .map_err(|_| "That app doesn't let Jack type into it.")
}

/// Plays sound until it is dropped or stopped.
pub struct Player(#[allow(dead_code)] cpal::Stream);

impl Player {
    pub fn play(sound: &Sound, volume: f64) -> Option<Self> {
        let Sound::Samples(samples, rate) = sound else {
            return None;
        };
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        let (channels, speed) = (config.channels() as usize, config.sample_rate());
        let samples = if speed == *rate {
            samples.clone()
        } else {
            LinearResampler::create(*rate as i32, speed as i32)?.resample(samples, true)
        };
        let mut next = 0;
        let stream = device
            .build_output_stream(
                config.into(),
                move |out: &mut [f32], _: &_| {
                    for frame in out.chunks_mut(channels) {
                        frame.fill(samples.get(next).copied().unwrap_or(0.0) * volume as f32);
                        next += 1;
                    }
                },
                |_| {},
                None,
            )
            .ok()?;
        stream.play().ok()?;
        Some(Self(stream))
    }

    pub fn stop(self) {}
}

/// Without Jack's own voice files there is only text here.
pub fn system_voice(_: &str) -> Option<(Sound, Duration)> {
    None
}

pub fn wear_icon(_: &tauri::WebviewWindow, _: Vec<u8>, _: Option<std::path::PathBuf>) {}

/// Less important than the app the person is using, and gone when Jack is.
pub fn in_background(command: &mut Command) {
    // SAFETY: both calls are allowed between starting a program and running it.
    unsafe {
        command.pre_exec(|| {
            libc::setpriority(libc::PRIO_PROCESS, 0, 5);
            #[cfg(target_os = "linux")]
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
}

pub fn end_with_jack(_: &tokio::process::Child) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_is_drawn_where_it_is() {
        let shot = |w: u32, h: u32, c: u8| Shot {
            pixels: vec![c; (w * h * 4) as usize],
            w,
            h,
        };
        let mut base = shot(4, 4, 0);
        let at = Rect {
            x: 10,
            y: 10,
            w: 4,
            h: 4,
        };
        lay_on(
            &mut base,
            at,
            &shot(3, 3, 9),
            Rect {
                x: 12,
                y: 13,
                w: 3,
                h: 3,
            },
        );
        let bright: Vec<usize> = (0..16).filter(|i| base.pixels[i * 4] == 9).collect();
        assert_eq!(bright, [14, 15]);
    }

    #[test]
    fn a_png_starts_like_one() {
        let file = png(&Shot {
            pixels: vec![1, 2, 3, 255],
            w: 1,
            h: 1,
        })
        .unwrap();
        assert_eq!(&file[1..4], b"PNG");
    }
}

/// Only Windows can say whether a game or video fills the screen.
pub fn screen_is_taken() -> bool {
    false
}

/// Only Windows says when the person last did something. Elsewhere Jack looks every so often.
pub fn idle() -> Option<Duration> {
    None
}

/// Only Windows lets Jack ask a browser which site is open. Elsewhere the title has to do.
pub fn website(_: isize) -> Option<String> {
    None
}
