//! Keys for online services, kept in the system's own store: Credential Manager on Windows,
//! Keychain on a Mac, and the login keyring on Linux.
//! They are never written to Jack's files or log, and never sent back to a window.

use crate::platform;
use crate::settings::Settings;

/// The keys Jack can hold: for online thinking, ElevenLabs, and Google's voice.
pub const NAMES: [&str; 3] = ["ai", "voice", "google"];

/// The Google key, from either place: one key does voice, search and thinking.
pub fn google(settings: &Settings) -> Option<String> {
    let thinks_with_google = settings.get("online_address").contains("googleapis.com");
    read("google").or_else(|| thinks_with_google.then(|| read("ai")).flatten())
}

pub fn read(name: &str) -> Option<String> {
    platform::read_secret(&format!("Jack assistant: {name} key")).filter(|k| !k.is_empty())
}

/// Saves a key. An empty one removes it.
pub fn write(name: &str, key: &str) -> Result<(), String> {
    platform::write_secret(&format!("Jack assistant: {name} key"), key)
}
