//! The way to the goal, step by step. The model chooses it once; after that it is followed
//! exactly, so most steps need no thinking at all.

use crate::grounding::Candidate;

#[derive(Debug, Default)]
pub struct Route {
    /// A step that starts with a capital is something to click. Any other is a thing to do.
    steps: Vec<String>,
    at: usize,
    shortcut: Option<String>,
    ends_at_goal: bool,
    /// The whole guide, to tell two equal words apart by their neighbours.
    guide: &'static str,
}

#[derive(Debug, PartialEq)]
pub enum Next {
    /// Which thing, and its proper name, because the one on screen may have been misread.
    Click(usize, String),
    /// Something to do by hand, such as moving the mouse.
    Do(String),
    /// Something to drag: only the model can see which one and where to.
    Drag(String),
    /// The next step isn't on the screen, or could be two things.
    Lost,
}

impl Route {
    /// Reads a line such as "Delete: Object > Delete (X)".
    pub fn from_guide(way: &str, guide: &'static str) -> Option<Self> {
        let first = way.find(" > ").unwrap_or(way.len());
        let way = way[..first].rfind(": ").map_or(way, |i| &way[i + 2..]);
        let (way, shortcut) = match way.rsplit_once(" (") {
            Some((before, after)) => (before, after.split_once(')').map(|(keys, _)| keys)),
            None => (way, None),
        };
        let mut route = Self {
            shortcut: shortcut.map(str::to_string),
            ends_at_goal: true,
            guide,
            ..Self::default()
        };
        for step in way.split(" > ") {
            // "Sun, Spot or Area": the model has to look at the menu and choose.
            if is_name(step) && step.contains(", ") {
                route.ends_at_goal = false;
                break;
            }
            route.steps.push(step.to_string());
        }
        (!route.steps.is_empty()).then_some(route)
    }

    /// The model's own idea. Its first step is the one it is suggesting now.
    pub fn from_model(steps: Vec<String>, ends_at_goal: bool) -> Self {
        Self {
            steps: steps.iter().map(|s| just_the_name(s)).collect(),
            ends_at_goal,
            ..Self::default()
        }
    }

    /// Leaves out what they already clicked.
    pub fn skip(&mut self, used: &[String]) {
        while let Some(step) = self.steps.get(self.at) {
            if !used.iter().any(|u| plain(u) == plain(step)) {
                break;
            }
            self.at += 1;
        }
    }

    /// The name of the step in hand, if it is this thing. Settles which of two equal names it is.
    pub fn is_now(&self, thing: &str) -> Option<String> {
        let step = self.steps.get(self.at)?;
        (is_name(step) && plain(step) == plain(thing)).then(|| step.clone())
    }

    /// The step in hand is being done another way.
    pub fn pass(&mut self) {
        self.at += 1;
    }

    pub fn next(&mut self, before: &[Candidate], now: &[Candidate]) -> Next {
        let Some(step) = self.steps.get(self.at) else {
            return Next::Lost;
        };
        let drag = step.starts_with("drag ");
        // Its own idea of a later drag is a guess, so it should look again by then.
        if drag && self.guide.is_empty() {
            return Next::Lost;
        }
        if !is_name(step) {
            self.at += 1;
            return if drag {
                Next::Drag(step.clone())
            } else {
                Next::Do(step.clone())
            };
        }
        // Some steps are only there sometimes, such as "New", so the one after will do too.
        let later = self.steps.get(self.at + 1).filter(|s| is_name(s));
        for (skipped, step) in [Some(step), later].into_iter().flatten().enumerate() {
            if let Some(i) = find(step, before, now).or_else(|| among(step, self.guide, now)) {
                let name = step.clone();
                self.at += skipped + 1;
                return Next::Click(i, name);
            }
        }
        Next::Lost
    }

    /// Nothing is left, and the last step should have reached the goal.
    pub fn is_complete(&self) -> bool {
        self.ends_at_goal && self.at >= self.steps.len()
    }

    /// The quick way, to learn once the last click has been shown.
    pub fn shortcut(&self) -> Option<&str> {
        self.shortcut.as_deref().filter(|_| self.is_complete())
    }

    pub fn words(&self) -> String {
        self.steps.join(" > ")
    }
}

/// It often writes "Click “Add” in the top bar.", although it was asked for just the name.
fn just_the_name(step: &str) -> String {
    let step = step.trim().trim_end_matches('.');
    let Some(rest) = [
        "click on ",
        "Click on ",
        "click ",
        "Click ",
        "Open ",
        "open ",
    ]
    .iter()
    .find_map(|c| step.strip_prefix(c)) else {
        return step.to_string();
    };
    let rest = rest.strip_prefix("the ").unwrap_or(rest);
    let quote = ['"', '“', '”', '\'', '‘', '’'];
    if !is_name(rest.trim_start_matches(quote)) {
        return step.to_string();
    }
    let place = [" in the ", " on the ", " at the ", " from the "];
    let end = place.iter().filter_map(|p| rest.find(p)).min();
    let name = &rest[..end.unwrap_or(rest.len())];
    let kind = [" tab", " menu", " button", " panel", " option"];
    let name = kind
        .iter()
        .find_map(|k| name.strip_suffix(k))
        .unwrap_or(name);
    name.trim_matches(quote).to_string()
}

fn is_name(step: &str) -> bool {
    !step.starts_with(char::is_lowercase)
}

fn plain(name: &str) -> String {
    name.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Finds something by its name. What has just appeared, such as an item in a menu, wins over
/// the same word elsewhere. `None` if there is any doubt.
fn find(name: &str, before: &[Candidate], now: &[Candidate]) -> Option<usize> {
    let wanted = plain(name);
    if wanted.is_empty() {
        return None;
    }
    let only = |fits: &dyn Fn(usize) -> bool| {
        let mut all = (0..now.len()).filter(|&i| fits(i));
        all.next().filter(|_| all.next().is_none())
    };
    let new = |i: usize| {
        let place = now[i].rect.center();
        let mut same = before
            .iter()
            .filter(|b| plain(&b.name) == plain(&now[i].name));
        !same.any(|b| b.rect.contains(place))
    };
    let same = |i: usize| plain(&now[i].name) == wanted;
    if (0..now.len()).any(same) {
        return only(&|i| same(i) && new(i))
            .or_else(|| only(&same).filter(|_| !(0..now.len()).any(|i| same(i) && new(i))))
            // "Shading" is the tab. "> Shading" is a closed section elsewhere.
            .or_else(|| only(&|i| now[i].name == name));
    }
    // "Duplicate Objects Shift D": the shortcut was read along with the name.
    let start = format!("{wanted} ");
    let longer = |i: usize| {
        let long = plain(&now[i].name);
        long.starts_with(&start) && long.len() < start.len() + 14
    };
    // "Quplicate Objects": menus underline a letter, which is then easily misread.
    only(&|i| new(i) && longer(i))
        .or_else(|| only(&|i| new(i) && nearly(&plain(&now[i].name), &wanted)))
}

/// Blender has two menus called "View". The right one is in the row with the most other words
/// that the guide knows. `None` if two rows are equally good.
fn among(name: &str, guide: &str, now: &[Candidate]) -> Option<usize> {
    let row = |i: usize| {
        let y = now[i].rect.center().1;
        let near = now.iter().filter(|c| (c.rect.center().1 - y).abs() < 8);
        near.filter(|c| c.name.len() > 2 && guide.contains(&format!(" {} >", c.name)))
            .count()
    };
    let mut rows: Vec<(usize, usize)> = (0..now.len())
        .filter(|&i| now[i].name == name)
        .map(|i| (row(i), i))
        .collect();
    rows.sort_unstable_by(|a, b| b.cmp(a));
    match rows.as_slice() {
        [(best, i), (second, _), ..] if best > second => Some(*i),
        _ => None,
    }
}

/// The same length, with one letter different, or two in a long name.
fn nearly(a: &str, b: &str) -> bool {
    let length = b.chars().count();
    let different = a.chars().zip(b.chars()).filter(|(a, b)| a != b).count();
    a.chars().count() == length && length > 4 && different <= if length > 9 { 2 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grounding::Rect;

    fn thing(name: &str, x: i32) -> Candidate {
        let (y, w, h) = (0, 40, 10);
        Candidate {
            name: name.into(),
            kind: "text",
            rect: Rect { x, y, w, h },
            reported: false,
        }
    }

    fn click(i: usize, name: &str) -> Next {
        Next::Click(i, name.into())
    }

    #[test]
    fn follows_the_guide_word_for_word() {
        let line = "Round the edges: Object Mode > Edit Mode > Edge > Bevel Edges > move the mouse, then click (Ctrl+B)";
        let mut route = Route::from_guide(line, "").unwrap();
        let screen = [
            thing("Object", 0),
            thing("Object Mode", 50),
            thing("Edge", 100),
        ];
        assert_eq!(route.next(&[], &screen), click(1, "Object Mode"));
        // Edit Mode is not there, but Edge already is.
        assert_eq!(route.next(&screen, &screen), click(2, "Edge"));
        assert_eq!(route.next(&screen, &screen), Next::Lost);
        route.pass();
        assert_eq!(
            route.next(&screen, &screen),
            Next::Do("move the mouse, then click".into())
        );
        assert!(route.is_complete());
        assert_eq!(route.shortcut(), Some("Ctrl+B"));
    }

    #[test]
    fn reads_the_models_own_steps() {
        let steps = [
            "click Add",
            "Click \"Mesh\" in the top bar.",
            "Open the Edge menu",
            "click the top face",
        ];
        let steps = steps.map(String::from);
        let route = Route::from_model(steps.into(), true);
        assert_eq!(route.steps, ["Add", "Mesh", "Edge", "click the top face"]);
    }

    #[test]
    fn a_choice_is_left_to_the_model() {
        let route = Route::from_guide("Light: Add > Light > Point, Sun, Spot or Area", "").unwrap();
        assert_eq!(route.steps, ["Add", "Light"]);
        assert!(!route.ends_at_goal);
    }

    #[test]
    fn done_steps_are_left_out() {
        let mut route = Route::from_guide("Delete: Object > Delete", "").unwrap();
        route.skip(&["Object".into()]);
        let now = [thing("Object", 0), thing("Delete", 50)];
        assert_eq!(route.next(&[], &now), click(1, "Delete"));
    }

    #[test]
    fn points_only_without_doubt() {
        let before = [thing("Add", 0), thing("Cube", 200)];
        // Cube was already in a list on the right. The new one is in the menu.
        let now = [thing("Add", 0), thing("Cube", 200), thing("> cube", 60)];
        assert_eq!(find("Cube", &before, &now), Some(2));
        assert_eq!(find("Cube", &before, &before), Some(1));
        assert_eq!(find("Mesh", &before, &now), None);
        assert_eq!(
            find("Cube", &[], &[thing("Cube", 60), thing("Cube", 120)]),
            None
        );
        assert_eq!(find("…", &[], &[thing("...", 0)]), None);
        let twice = [thing("> Shading", 0), thing("Shading", 90)];
        assert_eq!(find("Shading", &twice, &twice), Some(1));
    }

    #[test]
    fn two_equal_words_are_told_apart_by_their_row() {
        let mut low = thing("View", 0);
        low.rect.y = 900;
        let now = [low, thing("View", 0), thing("Object", 50), thing("Add", 90)];
        let guide = "Camera: View > Cameras\nDelete: Object > Delete\nText: Add > Text";
        assert_eq!(among("View", guide, &now), Some(1));
        assert_eq!(among("View", "", &now), None);
    }

    #[test]
    fn forgives_what_the_reader_got_wrong() {
        let menu = [thing("Object", 0), thing("Duplicate Objects Shift D", 50)];
        assert_eq!(find("Duplicate Objects", &menu[..1], &menu), Some(1));
        assert_eq!(find("Duplicate Objects", &menu, &menu), None);
        // This happened in Blender.
        let misread = [thing("Quplicate Objects", 0), thing("Copy Qbjects", 50)];
        assert_eq!(find("Duplicate Objects", &[], &misread), Some(0));
        assert_eq!(find("Fade", &[], &[thing("Face", 0)]), None);
    }
}
