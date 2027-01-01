//! Every choice the person can make, its normal value, and what it may be set to.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::storage::Store;

const YES_NO: &[&str] = &["true", "false"];

enum Allowed {
    OneOf(&'static [&'static str]),
    Between(f32, f32),
    /// Free text up to this many letters.
    Text(usize),
    /// A short name from a list the interface keeps. An unknown one looks like the normal one.
    Name,
    /// What to call Jack: 2 to 14 plain letters, because the listener has to spell it.
    Called,
    Colour,
    /// A secure web address, or empty.
    Address,
}
use Allowed::*;

const ALL: &[(&str, &str, Allowed)] = &[
    // The AI
    ("ai", "local", OneOf(&["local", "online"])),
    ("model", "qwen3.5-9b", Text(200)),
    ("online_address", "", Address),
    ("online_model", "", Text(200)),
    ("keep_ready", "false", OneOf(YES_NO)),
    // Jack's pointer and its words
    ("pointer_colour", "#ff7a1a", Colour),
    ("pointer_shape", "arrow", Name),
    ("icon_style", "bare", Name),
    ("theme", "midnight", Name),
    (
        "manner",
        "calm",
        OneOf(&["calm", "cheerful", "witty", "direct"]),
    ),
    ("name", "Jack", Called),
    ("suggest", "true", OneOf(YES_NO)),
    ("pointer_size", "1", Between(0.7, 2.5)),
    ("pointer_speed", "1", Between(0.5, 2.0)),
    ("text_size", "13", Between(10.0, 22.0)),
    (
        "text_length",
        "short",
        OneOf(&["action", "short", "detailed"]),
    ),
    // Voice
    ("speak", "true", OneOf(YES_NO)),
    ("voice", "3", Between(0.0, crate::voice::OWN as f32)),
    ("voice_speed", "1", Between(0.7, 1.5)),
    (
        "voice_mood",
        "auto",
        OneOf(&[
            "auto", "calm", "cheerful", "gentle", "excited", "serious", "curious",
        ]),
    ),
    ("voice_effect", "studio", OneOf(crate::voice::EFFECTS)),
    ("voice_pitch", "1", Between(0.8, 1.25)),
    // A second voice to mix in. -1 is none.
    ("voice_blend", "-1", Between(-1.0, 27.0)),
    ("voice_blend_share", "0.4", Between(0.1, 0.9)),
    ("voice_volume", "0.9", Between(0.0, 1.0)),
    (
        "voice_from",
        "kokoro",
        OneOf(&["kokoro", "google", "elevenlabs"]),
    ),
    ("google_voice", "Charon", Text(40)),
    ("elevenlabs_voice", "JBFqnCBsd6RMkjVDRZzb", Text(60)),
    ("microphone", "true", OneOf(YES_NO)),
    ("wake_word", "true", OneOf(YES_NO)),
    // Everything else
    ("web", "true", OneOf(YES_NO)),
    ("block_list", "", Text(2000)),
];

#[derive(Debug, Clone, Serialize)]
pub struct Settings(BTreeMap<&'static str, String>);

impl Settings {
    pub fn read(store: &Store) -> Result<Self, String> {
        let mut all = BTreeMap::new();
        for (key, normal, allowed) in ALL {
            let saved = store.setting(key).map_err(|e| e.to_string())?;
            let value = saved.filter(|v| is_allowed(allowed, v));
            all.insert(*key, value.unwrap_or_else(|| normal.to_string()));
        }
        Ok(Self(all))
    }

    /// How Jack should sound, as words for the model.
    pub fn manner(&self) -> &'static str {
        match self.get("manner") {
            "cheerful" => "Sound cheerful and encouraging.",
            "witty" => "Be lightly witty, never at the cost of being clear or kind.",
            "direct" => "Be very direct. No greetings, no filler.",
            _ => "Sound calm and warm.",
        }
    }

    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map(String::as_str).unwrap_or_default()
    }

    pub fn on(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    pub fn number(&self, key: &str) -> f32 {
        self.get(key).parse().unwrap_or_default()
    }
}

pub fn check(key: &str, value: &str) -> Result<(), String> {
    let (_, _, allowed) = ALL.iter().find(|s| s.0 == key).ok_or("Unknown setting")?;
    if is_allowed(allowed, value) {
        return Ok(());
    }
    Err(match allowed {
        Address => "Use a secure address that starts with https://".into(),
        _ => "That value can't be used here.".into(),
    })
}

fn is_allowed(allowed: &Allowed, value: &str) -> bool {
    match allowed {
        OneOf(choices) => choices.contains(&value),
        Between(low, high) => value
            .parse::<f32>()
            .is_ok_and(|v| (*low..=*high).contains(&v)),
        Text(most) => value.chars().count() <= *most,
        Name => {
            (1..=20).contains(&value.len())
                && value.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        }
        Called => (2..=14).contains(&value.len()) && value.chars().all(|c| c.is_ascii_alphabetic()),
        Colour => {
            value.len() == 7
                && value.starts_with('#')
                && value[1..].chars().all(|c| c.is_ascii_hexdigit())
        }
        // Plain http would send the key and pictures where others could read them.
        Address => value.is_empty() || value.len() < 300 && value.starts_with("https://"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_normal_value_is_allowed() {
        for (key, normal, _) in ALL {
            assert_eq!(check(key, normal), Ok(()), "{key}");
        }
    }

    #[test]
    fn unsafe_or_silly_values_are_refused() {
        for (key, value) in [
            ("online_address", "http://example.com"),
            ("pointer_size", "NaN"),
            ("pointer_size", "99"),
            ("pointer_colour", "#12345é"),
            ("pointer_colour", "red;}"),
            ("speak", "maybe"),
            ("nonsense", "1"),
        ] {
            assert!(check(key, value).is_err(), "{key} = {value}");
        }
    }
}
