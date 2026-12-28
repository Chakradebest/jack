//! Turns "the Titles button" into a verified place on screen, or refuses.
//!
//! The chat model may name a target. It never decides where a mark goes: two
//! independent kinds of evidence must agree before anything exact is shown.

use serde::{Deserialize, Serialize};

use crate::models::ai::Ai;
use crate::platform::{controls, read_text};
use crate::screen::{self, Shot};

/// A place in real pixels. Screen coordinates unless a comment says otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn moved(&self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..*self
        }
    }
    pub fn grown(&self, by: i32) -> Self {
        Self {
            x: self.x - by,
            y: self.y - by,
            w: self.w + 2 * by,
            h: self.h + 2 * by,
        }
    }
    /// The part that lies inside `outer`.
    pub fn clipped(&self, outer: Rect) -> Self {
        let (x, y) = (self.x.max(outer.x), self.y.max(outer.y));
        let right = (self.x + self.w).min(outer.x + outer.w);
        let bottom = (self.y + self.h).min(outer.y + outer.h);
        Self {
            x,
            y,
            w: (right - x).max(0),
            h: (bottom - y).max(0),
        }
    }
    fn around((x, y): (i32, i32), w: i32, h: i32) -> Self {
        Self {
            x: x - w / 2,
            y: y - h / 2,
            w,
            h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Windows reports this control, and it is visibly there.
    Confirmed,
    /// Found by sight, and the text at that spot agrees.
    Likely,
    /// Found by sight twice, but nothing independent agrees. Only the area is shown.
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Mark {
    pub rect: Rect,
    pub level: Level,
}

/// Something on screen the person could click: a control, or words that can be read.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub name: String,
    pub kind: &'static str,
    pub rect: Rect,
    /// Windows itself reported it. Otherwise it was read from the picture.
    pub reported: bool,
}

/// Everything clickable that Jack can name: Windows' list first, then readable words
/// that Windows didn't mention. Slow, so run it off the main thread.
pub fn candidates(window: isize, shot: &Shot) -> Vec<Candidate> {
    let mut all = controls(window);
    let origin = screen::frame_of(window);
    for (name, r) in phrases(&read_text(&shot.doubled()).unwrap_or_default()) {
        let rect = Rect {
            x: origin.x + r.x / 2,
            y: origin.y + r.y / 2,
            w: r.w / 2,
            h: r.h / 2,
        };
        let known = all
            .iter()
            .any(|c| c.reported && c.rect.contains(rect.center()));
        if !known && name.chars().count() <= 40 && name.chars().any(char::is_alphabetic) {
            all.push(Candidate {
                name,
                kind: "text",
                rect,
                reported: false,
            });
        }
    }
    // In a browser only the page counts. Its own menus, such as File and Tools, are never what
    // someone using a website is looking for.
    let bar = all.iter().find(|c| c.reported && is_address_bar(&c.name));
    if let Some(top) = bar.map(|c| c.rect.y + c.rect.h) {
        all.retain(|c| c.rect.center().1 > top);
    }
    all
}

/// What Firefox, Chrome, Edge and others call the box with the address in it.
pub fn is_address_bar(name: &str) -> bool {
    let name = name.to_lowercase();
    [
        "enter address",
        "address and search bar",
        "address field",
        "address bar",
    ]
    .iter()
    .any(|n| name.contains(n))
}

/// "https://cad.onshape.com/documents/1a2b" gives "cad.onshape.com".
pub fn site_in(address: &str) -> Option<String> {
    let address = address.trim();
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let site = rest.split(['/', '?', '#', ':']).next()?.to_lowercase();
    let whole = site.contains('.') && !site.contains(char::is_whitespace);
    whole.then(|| site.trim_start_matches("www.").to_string())
}

/// Joins words that sit close together on one line, such as "Add" "to" "timeline".
fn phrases(words: &[(String, Rect)]) -> Vec<(String, Rect)> {
    let mut out: Vec<(String, Rect)> = Vec::new();
    for (word, r) in words {
        if let Some((text, last)) = out.last_mut() {
            let gap = r.x - (last.x + last.w);
            let level = (r.center().1 - last.center().1).abs() < last.h / 2;
            if level && gap >= 0 && gap < last.h * 2 / 3 {
                let (top, bottom) = (last.y.min(r.y), (last.y + last.h).max(r.y + r.h));
                *last = Rect {
                    x: last.x,
                    y: top,
                    w: r.x + r.w - last.x,
                    h: bottom - top,
                };
                text.push(' ');
                text.push_str(word);
                continue;
            }
        }
        out.push((word.clone(), *r));
    }
    out
}

/// Is this exact name in the sentence, with the same capitals? "timeline" isn't "Timeline".
fn mentions(sentence: &str, name: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    !name.is_empty()
        && sentence.match_indices(name).any(|(i, _)| {
            edge(sentence[..i].chars().next_back())
                && edge(sentence[i + name.len()..].chars().next())
        })
}

/// "Drag a title" names nothing in particular. "Click Export" does.
fn names_something(sentence: &str) -> bool {
    sentence.split_whitespace().skip(1).any(|w| {
        w.trim_start_matches(['“', '"', '\''])
            .starts_with(char::is_uppercase)
    })
}

/// The numbered thing the model chose, unless its own words name something else. Then the
/// words win if exactly one thing has that name, and otherwise nothing is shown.
fn choose<'a>(say: &str, chosen: i64, all: &'a [Candidate]) -> Option<&'a Candidate> {
    let picked = usize::try_from(chosen).ok().and_then(|i| all.get(i));
    if picked.is_some_and(|c| mentions(say, &c.name) || !names_something(say)) {
        return picked;
    }
    let named = |c: &&Candidate| mentions(say, &c.name);
    let longest = all.iter().filter(named).map(|c| c.name.len()).max()?;
    let mut fits = all.iter().filter(|c| c.name.len() == longest && named(c));
    fits.next().filter(|_| fits.next().is_none())
}

#[derive(Deserialize)]
struct Found {
    found: bool,
    #[serde(default)]
    x: f64,
    #[serde(default)]
    y: f64,
}

/// Asks the vision model where something is. The answer is a point in the picture.
async fn point_at(ai: &Ai, shot: &Shot, target: &str) -> Option<(i32, i32)> {
    let prompt = format!(
        "This is a screenshot. Find: {target}. If that exact thing is not visible, reply with \
         found false. If it is, give its centre as x and y from 0 to 1000, measured from the left \
         and top of the picture."
    );
    let shape = serde_json::json!({
        "type": "object", "required": ["found", "x", "y"],
        "properties": { "found": {"type": "boolean"}, "x": {"type": "number"}, "y": {"type": "number"} }
    });
    let f: Found = ai
        .ask_json(&prompt, &[shot.png_base64().ok()?], shape)
        .await
        .ok()?;
    let inside = (0.0..=1000.0).contains(&f.x) && (0.0..=1000.0).contains(&f.y);
    (f.found && inside).then(|| {
        (
            (f.x / 1000.0 * shot.w as f64) as i32,
            (f.y / 1000.0 * shot.h as f64) as i32,
        )
    })
}

/// Finds what the instruction is about. `None` means "I'm not sure", so nothing is shown.
pub async fn locate(
    ai: &Ai,
    window: isize,
    shot: &Shot,
    all: &[Candidate],
    step: Step<'_>,
    say: &mut String,
) -> Option<Mark> {
    // 1. Something with a name: its place is known exactly.
    if let Some(c) = choose(say, step.chosen, all) {
        // The words and the pointer must always name the same thing.
        if !mentions(say, &c.name) {
            *say = (step.instruction)(&c.name);
        }
        if !c.reported {
            return Some(Mark {
                rect: c.rect.grown(10),
                level: Level::Likely,
            });
        }
        // Windows also lists controls that are covered, for example by the app's own dialog.
        // While another app is in front nothing is drawn, and the place is checked again later.
        let in_front =
            screen::in_front().is_some_and(|w| screen::windows_of_app(window).contains(&w));
        let there = !in_front || screen::is_on_top(window, c.rect.center());
        return there.then_some(Mark {
            rect: c.rect,
            level: Level::Confirmed,
        });
    }
    // 2. Something without words, such as an icon. Look, then zoom in and look again:
    // the two answers must agree. Sight alone is rough, so only the area is shown.
    by_sight(ai, window, shot, step.looks).await
}

/// Finds something that has no name to read, such as an icon or a line in a drawing.
pub async fn by_sight(ai: &Ai, window: isize, shot: &Shot, looks: &str) -> Option<Mark> {
    if looks.trim().is_empty() {
        return None;
    }
    let first = point_at(ai, shot, looks).await?;
    let area = Rect::around(first, 640, 400).clipped(shot.bounds());
    let second = point_at(ai, &shot.crop(area).doubled(), looks).await?;
    let second = (area.x + second.0 / 2, area.y + second.1 / 2);
    if (first.0 - second.0).abs() > 70 || (first.1 - second.1).abs() > 50 {
        return None;
    }
    let origin = screen::frame_of(window);
    let rect = Rect::around(second, 130, 96)
        .clipped(shot.bounds())
        .moved(origin.x, origin.y);
    Some(Mark {
        rect,
        level: Level::Area,
    })
}

/// A rough place to drop something, such as an empty timeline. Big and without words, so
/// sight is good enough, and it is only ever shown as an area.
pub async fn locate_area(ai: &Ai, window: isize, shot: &Shot, looks: &str) -> Option<Rect> {
    if looks.trim().is_empty() {
        return None;
    }
    let target = format!("the middle of this empty or droppable area: {looks}");
    let point = point_at(ai, shot, &target).await?;
    let origin = screen::frame_of(window);
    Some(
        Rect::around(point, 260, 90)
            .clipped(shot.bounds())
            .moved(origin.x, origin.y),
    )
}

/// What the model wants the person to do next.
pub struct Step<'a> {
    /// How to say it, given the exact name of the thing.
    pub instruction: &'a (dyn Fn(&str) -> String + Sync),
    pub chosen: i64,
    /// Only for things without words: what it looks like and where it is.
    pub looks: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_site_but_nothing_more() {
        for (address, site) in [
            (
                "https://cad.onshape.com/documents/1a2b/w/3c?x=1",
                Some("cad.onshape.com"),
            ),
            ("cad.onshape.com/documents", Some("cad.onshape.com")),
            ("www.figma.com", Some("figma.com")),
            ("how to make a knob", None),
            ("", None),
        ] {
            assert_eq!(site_in(address).as_deref(), site, "{address}");
        }
        assert!(is_address_bar("Search with Google or enter address"));
        assert!(!is_address_bar("Filter by name or type"));
    }

    fn thing(name: &str, x: i32) -> Candidate {
        Candidate {
            name: name.into(),
            kind: "text",
            rect: Rect {
                x,
                y: 0,
                w: 10,
                h: 10,
            },
            reported: false,
        }
    }

    #[test]
    fn a_number_that_contradicts_the_instruction_is_not_trusted() {
        let all = [thing("Media", 0), thing("Effects", 50)];
        assert_eq!(
            choose("Click the Effects tab.", 0, &all).unwrap().rect.x,
            50
        );
        assert_eq!(
            choose("Click the Effects tab.", 1, &all).unwrap().rect.x,
            50
        );
        assert!(choose("Click Export.", 0, &all).is_none());
        assert!(choose("Click Export.", 99, &all).is_none());
    }

    /// This happened in DaVinci Resolve: it pointed at the Timeline menu.
    #[test]
    fn a_word_in_passing_is_not_a_name() {
        let all = [thing("Timeline", 0), thing("Background Reveal", 50)];
        let say = "Drag a title to the timeline.";
        assert_eq!(choose(say, 1, &all).unwrap().rect.x, 50);
        assert!(choose(say, -1, &all).is_none());
        assert!(!mentions("Open Timelines", "Timeline"));
    }

    #[test]
    fn two_equal_names_need_the_number() {
        let all = [thing("Reset", 0), thing("Reset", 50)];
        assert!(choose("Click Reset.", -1, &all).is_none());
        assert_eq!(choose("Click Reset.", 1, &all).unwrap().rect.x, 50);
    }

    #[test]
    fn the_longer_name_wins() {
        let all = [thing("Add", 0), thing("Add to timeline", 50)];
        assert_eq!(
            choose("Click “Add to timeline”.", -1, &all).unwrap().rect.x,
            50
        );
    }

    #[test]
    fn close_words_join_and_distant_ones_do_not() {
        let word = |t: &str, x| {
            (
                t.to_string(),
                Rect {
                    x,
                    y: 10,
                    w: 40,
                    h: 20,
                },
            )
        };
        let got = phrases(&[word("Media", 0), word("Pool", 46), word("Effects", 300)]);
        assert_eq!(
            got[0],
            (
                "Media Pool".into(),
                Rect {
                    x: 0,
                    y: 10,
                    w: 86,
                    h: 20
                }
            )
        );
        assert_eq!(got[1].0, "Effects");
    }

    #[test]
    fn clipping_keeps_a_mark_inside_the_window() {
        let window = Rect {
            x: -100,
            y: 0,
            w: 200,
            h: 100,
        };
        let r = Rect {
            x: -150,
            y: 90,
            w: 100,
            h: 50,
        }
        .clipped(window);
        assert_eq!(
            r,
            Rect {
                x: -100,
                y: 90,
                w: 50,
                h: 10
            }
        );
    }

    /// Shows what Jack can read in open windows whose title holds JACK_SEE. Saves nothing.
    #[test]
    #[ignore = "needs a real app on screen"]
    fn what_it_reads() {
        let wanted = std::env::var("JACK_SEE").unwrap();
        for w in screen::list("").unwrap() {
            if !w.title.contains(&wanted) {
                continue;
            }
            let began = std::time::Instant::now();
            let shot = screen::capture(w.id as isize).unwrap();
            let seen = began.elapsed();
            let all = candidates(w.id as isize, &shot);
            println!(
                "{} [{}] {}x{} picture {seen:?}, all {:?}",
                w.title,
                w.app,
                shot.w,
                shot.h,
                began.elapsed()
            );
            println!("  site: {:?}", crate::platform::website(w.id as isize));
            for (i, c) in all.iter().enumerate() {
                println!("  {i}: {} \"{}\" {},{}", c.kind, c.name, c.rect.x, c.rect.y);
            }
        }
    }
}
