//! Short guides to popular apps: where things are, and the shortest way to common goals.
//! They only help Jack plan. It still has to find every button on the screen itself, and
//! apps without a guide are taught from what is visible.

use std::path::Path;
use std::sync::RwLock;

/// A longer guide would slow Jack down.
const LONGEST: u64 = 12000;

const GUIDES: [(&[&str], &str); 14] = [
    (&["onshape"], include_str!("../../guides/onshape.txt")),
    (
        &["kicad", "eeschema", "pcbnew"],
        include_str!("../../guides/kicad.txt"),
    ),
    (&["aeroflow"], include_str!("../../guides/aeroflow.txt")),
    (&["sorty"], include_str!("../../guides/sorty.txt")),
    (&["vfx studio"], include_str!("../../guides/vfx-studio.txt")),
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

const BROWSERS: [&str; 8] = [
    "firefox", "chrome", "edge", "brave", "opera", "vivaldi", "arc", "safari",
];

/// Is this a web browser? Then the site matters, not the program.
pub fn is_browser(app: &str) -> bool {
    let app = app.to_lowercase();
    BROWSERS.iter().any(|b| app.contains(b))
}

/// The name to use for what they are working in, and its guide if there is one. In a browser
/// that is the site, or what the page's title gives away where the site isn't known. A
/// misleading title can only pick the wrong one of these guides, never add words to one.
pub fn place(app: &str, title: &str, site: Option<&str>) -> (String, Option<&'static str>) {
    if !is_browser(app) {
        return (app.into(), guide_to(app));
    }
    // Onshape's own titles never say Onshape: "Knob | Part Studio 1 — Mozilla Firefox".
    const WEBSITES: [(&str, &[&str]); 2] = [
        ("Onshape", &["onshape", "| part studio", "| assembly"]),
        ("Figma", &["figma"]),
    ];
    let title = title.to_lowercase();
    let known = WEBSITES.iter().find(|(name, signs)| match site {
        Some(site) => site.contains(&name.to_lowercase()),
        None => signs.iter().any(|s| title.contains(s)),
    });
    if let Some((name, _)) = known {
        return (format!("{name}, a website open in {app}"), guide_to(name));
    }
    let own = OWN.read().unwrap();
    let place = site.unwrap_or(&title);
    let guide = own.iter().find(|(name, _)| place.contains(name.as_str()));
    let name = site.map_or(app.into(), |s| format!("{s}, a website open in {app}"));
    (name, guide.map(|(_, guide)| *guide))
}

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

/// A guide without its projects, which are long and only matter when one of them is chosen.
pub fn basics(guide: &'static str) -> &'static str {
    guide.split("\n# ").next().unwrap_or(guide)
}

/// A checked plan for a whole job. In the file it starts with "# " and its name.
pub struct Project {
    pub name: &'static str,
    pub facts: &'static str,
    pub parts: Vec<(&'static str, &'static str)>,
}

pub fn projects(guide: &'static str) -> impl Iterator<Item = Project> {
    guide.split("\n# ").skip(1).map(|text| {
        let (name, rest) = text.split_once('\n').unwrap_or((text, ""));
        let facts = rest.lines().next().filter(|l| l.ends_with('.'));
        let parts = rest.lines().filter(|l| !l.ends_with('.'));
        Project {
            name,
            facts: facts.unwrap_or_default(),
            parts: parts.filter_map(|l| l.split_once(": ")).collect(),
        }
    })
}

/// The tasks a guide knows, such as "Delete", each with its way: "Object > Delete (X)".
pub fn ways(guide: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    // General remarks are sentences, so they end with a full stop.
    let lines = basics(guide).lines().filter(|l| !l.ends_with('.'));
    lines.filter_map(|l| l.split_once(": "))
}

#[cfg(test)]
pub fn knows(app: &str, task: &str) -> bool {
    guide_to(app).is_some_and(|g| ways(g).any(|(name, _)| name == task))
}

/// Do they name the task nearly word for word? "I want to edit the shape of the cube" is "Edit the
/// shape of an object", whatever the object is.
pub fn says_the_same(wish: &str, task: &str) -> bool {
    const EMPTY: [&str; 32] = [
        "i",
        "want",
        "to",
        "the",
        "a",
        "an",
        "of",
        "my",
        "it",
        "this",
        "that",
        "please",
        "can",
        "you",
        "me",
        "help",
        "how",
        "do",
        "need",
        "would",
        "like",
        "in",
        "on",
        "for",
        "show",
        "object",
        "selected",
        "something",
        "is",
        "its",
        "let's",
        "lets",
    ];
    let words = |t: &str| -> Vec<String> {
        let t = t.to_lowercase();
        let words = t.split(|c: char| !c.is_alphanumeric() && c != '\'');
        let words = words.filter(|w| !w.is_empty() && !EMPTY.contains(w));
        words.map(str::to_string).collect()
    };
    let (wish, task) = (words(wish), words(task));
    // One word is too little to be sure, and much more means that they want more than this.
    task.len() > 1 && wish.len() <= task.len() + 1 && task.iter().all(|w| wish.contains(w))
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
    fn a_task_named_in_their_own_words() {
        let edit = "Edit the shape of an object";
        assert!(says_the_same("i want to edit the shape of the cube", edit));
        assert!(!says_the_same("change the colour of the cube", edit));
        assert!(!says_the_same(
            "edit the shape of the cube and paint it blue",
            edit
        ));
        assert!(!says_the_same("why can't I delete this", "Delete"));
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
    fn websites_are_known_by_their_title() {
        // A real title from Onshape, which doesn't say so.
        let title = "EC 11 knob | Part Studio 1 — Mozilla Firefox";
        let onshape = "Onshape, a website open in Firefox";
        for (title, site) in [(title, None), ("anything", Some("cad.onshape.com"))] {
            let (name, guide) = place("Firefox", title, site);
            assert_eq!(name, onshape);
            assert!(guide.unwrap().contains("Shift+E"));
        }
        // The site is right, whatever the title says.
        let (name, guide) = place("Firefox", "Onshape review", Some("news.com"));
        assert_eq!(
            (name.as_str(), guide),
            ("news.com, a website open in Firefox", None)
        );
        assert_eq!(place("Firefox", "News", None), ("Firefox".into(), None));
        // Only a browser is judged by its title.
        assert_eq!(
            place("Notepad", "Onshape notes", None),
            ("Notepad".into(), None)
        );
        assert!(place("KiCad", "led-button", None).1.is_some());
    }

    #[test]
    fn every_project_can_be_followed() {
        let mut found = 0;
        for project in GUIDES.iter().flat_map(|(_, guide)| projects(guide)) {
            found += 1;
            assert!(
                project.parts.len() > 3 && project.facts.len() > 20,
                "{}",
                project.name
            );
            for (title, way) in project.parts {
                assert!(title.len() < 60 && way.len() > 3, "{title}");
                // One clear thing to do at a time.
                assert!(!way.contains(", or "), "{way}");
                assert!(
                    super::super::Route::from_guide(way, "").unwrap().is_whole(),
                    "{way}"
                );
            }
        }
        assert!(found >= 4);
    }

    #[test]
    fn guides_stay_short_enough_to_think_fast() {
        for (names, guide) in GUIDES {
            assert!(
                basics(guide).len() < 4200,
                "{names:?} {}",
                basics(guide).len()
            );
        }
    }

    #[test]
    fn every_way_has_its_own_name_and_can_be_followed() {
        for (_, guide) in GUIDES {
            let names: Vec<_> = ways(guide).map(|(name, _)| name).collect();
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
