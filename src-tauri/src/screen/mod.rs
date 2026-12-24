//! Looks at ONE window: when the person picks it from a list, or while a lesson
//! they started in it is running.
//!
//! The picture stays in memory. Nothing in this file writes to disk.

use base64::Engine as _;
use serde::Serialize;

use crate::grounding::Rect;
use crate::platform;
pub use crate::platform::{frame_of, in_front, is_on_top, is_open, windows_of_app};

#[derive(Debug, Clone, Serialize)]
pub struct WindowInfo {
    /// The system's own number for this window.
    pub id: i64,
    pub title: String,
    pub app: String,
}

/// A picture waiting to be sent with the next question.
#[derive(Clone, Serialize)]
pub struct Picture {
    pub app: String,
    pub png_base64: String,
}

/// True if the person has told Jack never to look at this app.
/// The list holds words separated by commas, matched against app and title.
pub fn is_blocked(app: &str, title: &str, block_list: &str) -> bool {
    let (app, title) = (app.to_lowercase(), title.to_lowercase());
    block_list
        .split(',')
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .any(|word| app.contains(&word) || title.contains(&word))
}

/// Name and title, or `None` if it can't or mustn't be looked at.
pub fn info(window: isize, block_list: &str) -> Option<WindowInfo> {
    list(block_list)
        .ok()?
        .into_iter()
        .find(|w| w.id == window as i64)
}

/// Windows the person may choose from: visible, not blocked, and not Jack itself.
pub fn list(block_list: &str) -> Result<Vec<WindowInfo>, String> {
    let mut all = platform::visible_windows()?;
    all.retain(|w| !w.title.trim().is_empty() && !is_blocked(&w.app, &w.title, block_list));
    Ok(all)
}

/// One picture of a window and its open menus. Blocks for up to 3 seconds.
pub fn capture(window: isize) -> Result<Shot, String> {
    let shot = platform::picture_of(window)?;
    if is_blank(&shot.pixels) {
        return Err("That window came out black. It may be protected from capture.".into());
    }
    Ok(shot)
}

/// One picture, held in memory: 4 numbers per pixel (blue, green, red, opacity).
#[derive(Clone)]
pub struct Shot {
    pub pixels: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

impl Shot {
    pub fn bounds(&self) -> Rect {
        Rect {
            x: 0,
            y: 0,
            w: self.w as i32,
            h: self.h as i32,
        }
    }

    pub fn png_base64(&self) -> Result<String, String> {
        let png = platform::png(self)?;
        Ok(base64::engine::general_purpose::STANDARD.encode(png))
    }

    /// Part of the picture. `area` must already lie inside it.
    pub fn crop(&self, area: Rect) -> Shot {
        let (x, w) = (area.x as usize * 4, area.w as usize * 4);
        let rows = area.y as usize..(area.y + area.h) as usize;
        let start = |row| row * self.w as usize * 4 + x;
        let pixels = rows
            .flat_map(|row| &self.pixels[start(row)..start(row) + w])
            .copied()
            .collect();
        Shot {
            pixels,
            w: area.w as u32,
            h: area.h as u32,
        }
    }

    /// Small enough for the model to read quickly. Exact places never come from this picture.
    pub fn for_the_model(&self) -> Shot {
        const WIDEST: u32 = 1600;
        let by = self.w.div_ceil(WIDEST).max(1) as usize;
        if by == 1 {
            return Shot {
                pixels: self.pixels.clone(),
                w: self.w,
                h: self.h,
            };
        }
        let (w, h) = (self.w as usize / by, self.h as usize / by);
        let mut pixels = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                for colour in 0..4 {
                    let mut sum = 0;
                    for row in y * by..(y + 1) * by {
                        for column in x * by..(x + 1) * by {
                            sum +=
                                self.pixels[(row * self.w as usize + column) * 4 + colour] as usize;
                        }
                    }
                    pixels.push((sum / (by * by)) as u8);
                }
            }
        }
        Shot {
            pixels,
            w: w as u32,
            h: h as u32,
        }
    }

    /// Twice as large, blending between pixels. Small text is easier to read this way.
    pub fn doubled(&self) -> Shot {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut pixels = Vec::with_capacity(w * h * 16);
        for y in 0..h * 2 {
            for x in 0..w * 2 {
                let (x0, y0) = (x / 2, y / 2);
                let (x1, y1) = ((x0 + x % 2).min(w - 1), (y0 + y % 2).min(h - 1));
                for c in 0..4 {
                    let at = |x: usize, y: usize| self.pixels[(y * w + x) * 4 + c] as u32;
                    pixels.push(((at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1)) / 4) as u8);
                }
            }
        }
        Shot {
            pixels,
            w: self.w * 2,
            h: self.h * 2,
        }
    }

    /// True if almost nothing changed. A blinking text cursor doesn't count.
    pub fn looks_like(&self, other: &Shot) -> bool {
        if (self.w, self.h) != (other.w, other.h) {
            return false;
        }
        let pairs = self
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(other.pixels.as_chunks::<4>().0);
        let changed = pairs.filter(|(a, b)| a[..3] != b[..3]).count();
        changed < 200
    }

    /// How different an area looks in another picture: 0 is identical, 255 the most.
    pub fn difference(&self, other: &Shot, area: Rect) -> u32 {
        if (self.w, self.h) != (other.w, other.h) {
            return 255;
        }
        let (a, b) = (
            self.crop(area.clipped(self.bounds())),
            other.crop(area.clipped(self.bounds())),
        );
        let total: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(a, b)| a.abs_diff(*b) as u64)
            .sum();
        (total / a.pixels.len().max(1) as u64) as u32
    }
}

/// Takes one picture of the chosen window, to send with the next question.
pub fn look(id: i64, block_list: &str) -> Result<Picture, String> {
    // Check the live list again: the window may have closed, or be blocked.
    let info =
        info(id as isize, block_list).ok_or("That window is closed, minimised or blocked.")?;
    Ok(Picture {
        app: info.app,
        png_base64: capture(id as isize)?.png_base64()?,
    })
}

/// Completely black, ignoring the fourth value (opacity) of each pixel.
fn is_blank(bgra: &[u8]) -> bool {
    bgra.as_chunks::<4>().0.iter().all(|p| p[..3] == [0, 0, 0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_list_matches_app_or_title_in_any_case() {
        let list = "Bitwarden, my bank ,";
        assert!(is_blocked("bitwarden", "Vault", list));
        assert!(is_blocked("chrome", "My Bank - Sign in", list));
        assert!(!is_blocked("Photoshop", "Untitled-1", list));
    }

    fn shot(w: u32, h: u32) -> Shot {
        Shot {
            pixels: (0..w * h).flat_map(|i| [i as u8, 0, 0, 255]).collect(),
            w,
            h,
        }
    }

    #[test]
    fn cropping_and_doubling_keep_the_right_pixels() {
        let part = shot(4, 3).crop(Rect {
            x: 1,
            y: 1,
            w: 2,
            h: 2,
        });
        let blues: Vec<u8> = part.pixels.chunks(4).map(|p| p[0]).collect();
        assert_eq!(blues, [5, 6, 9, 10]);
        let big = part.doubled();
        assert_eq!((big.w, big.h, big.pixels.len()), (4, 4, 64));
        assert_eq!(big.pixels[0], 5);
    }

    #[test]
    fn a_change_is_noticed_only_where_it_happened() {
        let (before, mut after) = (shot(4, 3), shot(4, 3));
        after.pixels[0] = 200;
        assert!(before.looks_like(&after) && !before.looks_like(&shot(2, 2)));
        assert!(
            before.difference(
                &after,
                Rect {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 1
                }
            ) > 0
        );
        assert_eq!(
            before.difference(
                &after,
                Rect {
                    x: 2,
                    y: 1,
                    w: 2,
                    h: 2
                }
            ),
            0
        );
        assert_eq!(
            before.difference(
                &shot(2, 2),
                Rect {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 1
                }
            ),
            255
        );
    }

    #[test]
    fn an_empty_block_list_blocks_nothing() {
        assert!(!is_blocked("chrome", "News", ""));
        assert!(!is_blocked("chrome", "News", " , ,"));
    }

    #[test]
    fn a_protected_window_is_recognised_as_blank() {
        assert!(is_blank(&[0, 0, 0, 255, 0, 0, 0, 255]));
        assert!(!is_blank(&[0, 0, 0, 255, 0, 1, 0, 255]));
    }
}
