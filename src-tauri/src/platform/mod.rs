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

/// The app someone means by a name: the same name, or the only one, not counting versions,
/// that holds all its words. "Blender" means "Blender 5.0", but "Adobe" could mean anything.
#[cfg_attr(not(windows), allow(dead_code))]
fn best_match(wanted: &str, names: &[&str]) -> Option<usize> {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit()))
            .map(str::to_string)
            .collect()
    };
    let wanted = words(wanted);
    if wanted.is_empty() {
        return None;
    }
    let harmful = [
        "uninstall",
        "remove",
        "repair",
        "help",
        "manual",
        "readme",
        "website",
    ];
    let fits = |n: &&str| {
        let has = words(n);
        wanted.iter().all(|w| has.contains(w)) && !has.iter().any(|w| harmful.contains(&w.as_str()))
    };
    if let Some(i) = names.iter().position(|n| words(n) == wanted) {
        return Some(i);
    }
    let mut found: Vec<usize> = (0..names.len()).filter(|&i| fits(&names[i])).collect();
    found.dedup_by_key(|i| words(names[*i]));
    match found.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::best_match;

    #[test]
    fn opens_only_what_was_meant() {
        let names = [
            "Uninstall Blender",
            "Blender 5.0",
            "Adobe Photoshop 2026",
            "Adobe Premiere Pro 2026",
            "Steam",
        ];
        assert_eq!(best_match("blender", &names), Some(1));
        assert_eq!(best_match("photoshop", &names), Some(2));
        assert_eq!(best_match("Steam", &names), Some(4));
        assert_eq!(best_match("adobe", &names), None);
        assert_eq!(best_match("the edge menu", &names), None);
        assert_eq!(best_match("5.0", &names), None);
    }
}
