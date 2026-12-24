//! Short guides to popular apps: where things are, and the shortest way to common goals.
//! They only help Jack plan. It still has to find every button on the screen itself, and
//! apps without a guide are taught from what is visible.

use std::path::Path;
use std::sync::RwLock;

/// A longer guide would slow Jack down.
const LONGEST: u64 = 6000;

const GUIDES: [(&[&str], &str); 9] = [
    (&["blender"], include_str!("../../guides/blender.txt")),
    (&["resolve"], include_str!("../../guides/resolve.txt")),
    (&["photoshop"], include_str!("../../guides/photoshop.txt")),
    (
        &["after effects", "afterfx"],
        include_str!("../../guides/aftereffects.txt"),
    ),
    (&["premiere"], include_str!("../../guides/premiere.txt")),
    (&["figma"], include_str!("../../guides/figma.txt")),
    (&["godot"], include_str!("../../guides/godot.txt")),
    (
        &["systemsettings", "settings"],
        include_str!("../../guides/windows-settings.txt"),
    ),
    (
        &["file explorer", "explorer"],
        include_str!("../../guides/file-explorer.txt"),
    ),
];

/// Guides the person added themselves: "Krita.txt" is about Krita. Plain text, never code.
static OWN: RwLock<Vec<(String, &'static str)>> = RwLock::new(Vec::new());

/// Reads the person's own guides again. A guide is kept in memory until Jack closes, and only
/// read into it again when it has changed.
pub fn read_own(folder: &Path) {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut own = OWN.write().unwrap();
    let old = std::mem::take(&mut *own);
    for file in files.take(50) {
        let path = file.path();
        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let small = file.metadata().is_ok_and(|m| m.len() < LONGEST);
        if name.is_empty() || !small || path.extension().is_none_or(|e| e != "txt") {
            continue;
        }
        if let Ok(guide) = std::fs::read_to_string(&path) {
            let guide = guide.trim_start_matches('\u{feff}').trim();
            let same = old.iter().find(|(_, g)| *g == guide).map(|(_, g)| *g);
            let guide = same.unwrap_or_else(|| guide.to_string().leak());
            own.push((name.to_lowercase(), guide));
        }
    }
}

/// `app` is the program's own name, never a window title, which anyone could choose.
pub fn guide_to(app: &str) -> Option<&'static str> {
    let app = app.to_lowercase();
    let own = OWN.read().unwrap();
    if let Some((_, guide)) = own.iter().find(|(name, _)| app.contains(name)) {
        return Some(guide);
    }
    let mut fits = GUIDES.iter();
    fits.find(|(names, _)| names.iter().any(|n| app.contains(n)))
        .map(|(_, guide)| *guide)
}

/// The tasks a guide knows, such as "Delete", each with its way: "Object > Delete (X)".
pub fn ways(guide: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    // General remarks are sentences, so they end with a full stop.
    let lines = guide.lines().filter(|l| !l.ends_with('.'));
    lines.filter_map(|l| l.split_once(": "))
}

#[cfg(test)]
pub fn knows(app: &str, task: &str) -> bool {
    guide_to(app).is_some_and(|g| ways(g).any(|(name, _)| name == task))
}

/// The way in a line that the model copied from the guide. `None` if it made the line up.
pub fn quoted(guide: &'static str, line: &str) -> Option<&'static str> {
    let same = |(name, way): &(&str, &str)| line.contains(way) || line.trim() == *name;
    ways(guide).find(same).map(|(_, way)| way)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_right_guide() {
        assert!(guide_to("Blender").unwrap().contains("Up is Z"));
        assert!(guide_to("AfterFX").unwrap().contains("Easy Ease"));
        assert!(guide_to("Notepad").is_none());
    }

    #[test]
    fn only_real_lines_count_as_quoted() {
        let guide = guide_to("Blender").unwrap();
        assert_eq!(quoted(guide, "Add text: Add > Text"), Some("Add > Text"));
        assert_eq!(quoted(guide, "Add text"), Some("Add > Text"));
        assert_eq!(quoted(guide, "Add > Magic"), None);
        assert_eq!(quoted(guide, ""), None);
    }

    #[test]
    fn reads_guides_the_person_adds() {
        let folder = std::env::temp_dir().join(format!("jack-guides-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("TestPaint.txt"), "Blur: Filter > Blur").unwrap();
        std::fs::write(folder.join("program.exe"), "no").unwrap();
        read_own(&folder);
        assert_eq!(guide_to("TestPaint 5"), Some("Blur: Filter > Blur"));
        assert!(guide_to("Blender").is_some() && guide_to("program").is_none());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn guides_stay_short_enough_to_think_fast() {
        for (names, guide) in GUIDES {
            assert!(guide.len() < 3000, "{names:?}");
        }
    }

    #[test]
    fn every_way_has_its_own_name_and_can_be_followed() {
        for (_, guide) in GUIDES {
            let names: Vec<_> = ways(guide).map(|(name, _)| name).collect();
            assert!(names.len() > 5);
            for (name, way) in ways(guide) {
                assert_eq!(names.iter().filter(|n| **n == name).count(), 1, "{name}");
                assert!(
                    super::super::Route::from_guide(way, guide).is_some(),
                    "{way}"
                );
            }
        }
    }
}
