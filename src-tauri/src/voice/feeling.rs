//! How a sentence is meant, and what that does to the voice.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Feeling {
    #[default]
    Calm,
    Cheerful,
    Gentle,
    Excited,
    Serious,
    Curious,
}
use Feeling::*;

pub const NAMES: [&str; 6] = [
    "calm", "cheerful", "gentle", "excited", "serious", "curious",
];

/// What a feeling does to the offline voice: how fast, how high, and how long the pauses are.
pub struct Manner {
    pub speed: f32,
    pub pitch: f32,
    pub pause: f32,
}

impl Feeling {
    pub fn named(name: &str) -> Option<Self> {
        serde_json::from_value(name.into()).ok()
    }

    /// People never say two sentences with the same melody, so neither does Jack. `place` is the
    /// sentence's place in what is said.
    pub fn manner(self, place: usize, last: bool) -> Manner {
        let (speed, pitch, pause) = match self {
            Calm => (0.98, 0.995, 0.16),
            Cheerful => (1.05, 1.035, 0.1),
            Gentle => (0.92, 0.985, 0.24),
            Excited => (1.1, 1.065, 0.05),
            Serious => (0.95, 0.955, 0.22),
            Curious => (1.0, 1.025, 0.14),
        };
        let melody = [0.0, 0.014, -0.01, 0.008][place % 4];
        let landing = if last && place > 0 { 0.97 } else { 1.0 };
        Manner {
            speed: speed * (1.0 - melody) * landing,
            pitch: pitch * (1.0 + melody),
            pause,
        }
    }

    /// The same, as a direction for a voice that understands words.
    pub fn direction(self) -> &'static str {
        match self {
            Calm => "calm and warm, like a relaxed friend sitting beside me",
            Cheerful => "cheerful and bright, with a smile in the voice",
            Gentle => "gentle and patient, soft and reassuring, with small pauses",
            Excited => "excited and proud, full of energy, celebrating with me",
            Serious => "serious and clear, steady and a little lower",
            Curious => "curious and interested, with a light, rising tone",
        }
    }

    /// For ElevenLabs: lower lets the voice move more freely.
    pub fn stability(self) -> f32 {
        match self {
            Excited => 0.28,
            Cheerful | Curious => 0.38,
            Calm | Gentle => 0.5,
            Serious => 0.62,
        }
    }

    /// An excited sentence ends like one.
    pub fn punctuate(self, sentence: &str) -> String {
        match (self, sentence.strip_suffix('.')) {
            (Excited | Cheerful, Some(words)) => format!("{words}!"),
            _ => sentence.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feelings_have_names_and_really_differ() {
        for name in NAMES {
            assert!(Feeling::named(name).is_some(), "{name}");
        }
        assert_eq!(Feeling::named("bored"), None);
        let (happy, serious) = (Excited.manner(0, true), Serious.manner(0, true));
        assert!(happy.pitch / serious.pitch > 1.1 && happy.speed > serious.speed);
        assert_ne!(Calm.manner(0, false).pitch, Calm.manner(1, false).pitch);
        assert_eq!(Excited.punctuate("You did it."), "You did it!");
    }
}
