//! Short guides to popular apps: where things are, and the shortest way to common goals.
//! They only help Jack plan. It still has to find every button on the screen itself, and
//! apps without a guide are taught from what is visible.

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

/// `app` is the program's own name, never a window title, which anyone could choose.
pub fn guide_to(app: &str) -> Option<&'static str> {
    let app = app.to_lowercase();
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
