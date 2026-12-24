//! What Jack remembers: only what the person asked it to, and only on this PC.

use tauri::{AppHandle, Emitter, State};

use crate::permissions::Action;
use crate::storage::Memory;
use crate::{ask, text, ApprovalRequest, Jack, Reply};

const LONGEST: usize = 300;
/// More would slow every answer down.
const MOST: usize = 60;

/// "Remember that I edit vertical videos" gives "I edit vertical videos".
pub fn asked_to_remember(said: &str) -> Option<&str> {
    let said = said.trim();
    let start = [
        "please remember that ",
        "remember that ",
        "please remember ",
        "remember ",
    ]
    .iter()
    .find(|s| {
        said.get(..s.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(s))
    })?;
    let what = said[start.len()..].trim().trim_end_matches('.');
    // "Remember how to..." and "remember when..." are questions.
    let question = ["how ", "when ", "where ", "what ", "why ", "who "];
    let lower = what.to_lowercase();
    (what.len() > 2 && !question.iter().any(|q| lower.starts_with(q))).then_some(what)
}

/// Things that don't belong in a plain file.
fn is_secret(what: &str) -> bool {
    let lower = what.to_lowercase();
    let words = [
        "password",
        "passcode",
        "pin code",
        "pin is",
        "api key",
        "secret key",
        "security code",
        "cvv",
    ];
    let digits = what.chars().filter(char::is_ascii_digit).count();
    words.iter().any(|w| lower.contains(w)) || digits >= 12
}

pub fn remember(jack: &Jack, what: &str) -> Reply<()> {
    let what = what.trim();
    if what.is_empty() || what.chars().count() > LONGEST {
        return Err("Write one or two sentences.".into());
    }
    if is_secret(what) {
        return Err(
            "I don’t keep passwords, keys or card numbers. A password manager is safer.".into(),
        );
    }
    let all = jack.store.memories().map_err(text)?;
    if all.iter().any(|m| m.what.eq_ignore_ascii_case(what)) {
        return Ok(());
    }
    if all.len() >= MOST {
        return Err("My memory is full. Delete something you no longer need first.".into());
    }
    jack.store.add_memory(what).map_err(text)
}

/// For the model. Empty if there is nothing.
pub fn for_the_model(jack: &Jack) -> String {
    let all = jack.store.memories().unwrap_or_default();
    let lines: Vec<String> = all.iter().map(|m| format!("- {}", m.what)).collect();
    if lines.is_empty() {
        String::new()
    } else {
        format!(
            "They asked you to remember this about them. Use it only where it helps, and never mention it otherwise:\n{}\n",
            lines.join("\n")
        )
    }
}

#[tauri::command]
pub fn memories(jack: State<'_, Jack>) -> Reply<Vec<Memory>> {
    jack.store.memories().map_err(text)
}

#[tauri::command]
pub fn add_memory(app: AppHandle, jack: State<'_, Jack>, what: String) -> Reply<()> {
    remember(&jack, &what)?;
    app.emit("memory", ()).map_err(text)
}

#[tauri::command]
pub fn change_memory(jack: State<'_, Jack>, id: i64, what: String) -> Reply<()> {
    let what = what.trim();
    if what.is_empty() || what.chars().count() > LONGEST {
        return Err("Write one or two sentences.".into());
    }
    if is_secret(what) {
        return Err(
            "I don’t keep passwords, keys or card numbers. A password manager is safer.".into(),
        );
    }
    jack.store.change_memory(id, what).map_err(text)
}

/// Forgets one thing, or everything if there is no id. Needs a yes, like every deletion.
#[tauri::command]
pub fn request_forget(jack: State<'_, Jack>, id: Option<i64>) -> Reply<ApprovalRequest> {
    let action = match id {
        None => Action::ForgetEverything,
        Some(id) => {
            let all = jack.store.memories().map_err(text)?;
            let what = all
                .into_iter()
                .find(|m| m.id == id)
                .ok_or("Already deleted.")?
                .what;
            Action::Forget { id, what }
        }
    };
    Ok(ask(&jack, action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_when_it_should_remember() {
        assert_eq!(
            asked_to_remember("Remember that I edit vertical videos."),
            Some("I edit vertical videos")
        );
        assert_eq!(
            asked_to_remember("please remember my font is Inter"),
            Some("my font is Inter")
        );
        for no in [
            "remember how to add a title?",
            "do you remember me",
            "remember",
            "add a title",
        ] {
            assert_eq!(asked_to_remember(no), None, "{no}");
        }
    }

    #[test]
    fn refuses_secrets() {
        for secret in [
            "my password is hunter2",
            "card 4111 1111 1111 1111",
            "the PIN is 1234",
        ] {
            assert!(is_secret(secret), "{secret}");
        }
        assert!(!is_secret("I edit in 1080 by 1920 at 30 frames"));
    }
}
