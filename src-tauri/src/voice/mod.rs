//! Jack's speaking voice: Kokoro, running offline on this PC. If its files are
//! missing, the plain voice built into the system is used instead.

mod copied;
mod effects;
pub mod feeling;
mod pronounce;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

pub use copied::{is_there as has_own, Copied, OWN};
pub use effects::NAMES as EFFECTS;
use feeling::{Feeling, Manner};
use pronounce::Pronouncer;
use sherpa_onnx::{GeneratedAudio, GenerationConfig, OfflineTts, OfflineTtsConfig};

use crate::platform::{self, Player};

/// The voice needs a lot of memory, so it is let go after this long without speaking.
const REST_AFTER: Duration = Duration::from_secs(300);

const GOOGLE_VOICE: &str =
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.8-flash-tts:generateContent";

/// How Jack should sound.
pub struct Choice {
    speaker: i32,
    speed: f32,
    volume: f64,
    pitch: f32,
    effect: String,
    /// Always this feeling, or `None` to follow what is said.
    mood: Option<Feeling>,
    /// A second voice to mix in, and how much of it.
    blend: Option<(i32, f32)>,
    online: Option<Online>,
}

/// An online voice: its key, and which of its voices.
enum Online {
    Google(String, String),
    ElevenLabs(String, String),
}

impl From<&Settings> for Choice {
    fn from(s: &Settings) -> Self {
        let online = match s.get("voice_from") {
            "google" => secrets::google(s).map(|k| Online::Google(k, s.get("google_voice").into())),
            "elevenlabs" => secrets::read("voice")
                .map(|k| Online::ElevenLabs(k, s.get("elevenlabs_voice").into())),
            _ => None,
        };
        Self {
            speaker: s.number("voice") as i32,
            speed: s.number("voice_speed"),
            volume: s.number("voice_volume") as f64,
            pitch: s.number("voice_pitch"),
            effect: s.get("voice_effect").into(),
            mood: Feeling::named(s.get("voice_mood")),
            blend: Some((
                s.number("voice_blend") as i32,
                s.number("voice_blend_share"),
            ))
            .filter(|b| b.0 >= 0),
            online,
        }
    }
}

use crate::secrets;
use crate::settings::Settings;

/// Where the speech files are.
pub fn models() -> Option<PathBuf> {
    crate::models::engine::folder("voice")
}

/// The first folder inside `models/voice` whose name starts like this.
pub fn model(start: &str) -> Option<PathBuf> {
    let folders = std::fs::read_dir(models()?).ok()?;
    let mut paths = folders.flatten().map(|e| e.path());
    paths.find(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(start))
    })
}

pub fn file(folder: &Path, name: &str) -> Option<String> {
    Some(folder.join(name).to_string_lossy().into_owned())
}

/// Which speech it is, what to say with which feeling, and how to sound.
type Speech = (u64, Vec<(String, Feeling)>, Choice);

pub struct Voice {
    /// Goes up whenever Jack should stop talking, which cancels anything older.
    turn: Arc<AtomicU64>,
    player: Arc<Mutex<Option<Player>>>,
    ask: Mutex<mpsc::Sender<Speech>>,
    /// When it will have finished talking, for the ears.
    ends: Arc<Mutex<Option<Instant>>>,
}

impl Voice {
    pub fn new(ends: Arc<Mutex<Option<Instant>>>) -> Self {
        let ending = ends.clone();
        let (ask, asked) = mpsc::channel::<Speech>();
        let turn = Arc::new(AtomicU64::new(0));
        let player = Arc::new(Mutex::new(None));
        let (now, playing) = (turn.clone(), player.clone());
        std::thread::spawn(move || {
            let mut talker: Option<Option<Talker>> = None;
            let mut made_for = None;
            loop {
                let (id, parts, choice) = match asked.recv_timeout(REST_AFTER) {
                    Ok(asked) => asked,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        talker = None;
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                let feels = |feeling: Feeling| choice.mood.unwrap_or(feeling);
                let still_wanted = || now.load(Ordering::SeqCst) == id;
                let mut free_at = Instant::now();
                // Plays one piece as soon as the one before it has finished.
                let mut play = |sound: Sound, length: Duration, last: bool| {
                    while Instant::now() < free_at && still_wanted() {
                        std::thread::sleep(Duration::from_millis(15));
                    }
                    let mut playing = playing.lock().unwrap();
                    if still_wanted() {
                        // Jack shows every word on screen too, so a failure loses nothing.
                        *playing = Player::play(&sound, choice.volume);
                        free_at = Instant::now() + length;
                        // The next piece may take a moment. Jack mustn't take it for the person.
                        let more = Duration::from_secs(if last { 0 } else { 6 });
                        *ending.lock().unwrap() = Some(free_at + more);
                    }
                };
                for (part, (text, feeling)) in parts.iter().enumerate() {
                    let last_part = part + 1 == parts.len();
                    let feeling = feels(*feeling);
                    if let Some(online) = &choice.online {
                        if let Some(Sound::Samples(mut samples, rate)) =
                            from_online(online, text, choice.speed, feeling)
                        {
                            let length = Duration::from_secs_f32(
                                samples.len() as f32 / rate as f32 / choice.pitch + 0.15,
                            );
                            effects::apply(&choice.effect, &mut samples, rate);
                            play(
                                Sound::Samples(samples, (rate as f32 * choice.pitch) as u32),
                                length,
                                last_part,
                            );
                            continue;
                        }
                        // Offline or refused: speak with the voice on this PC instead.
                    }
                    let wanted = (
                        choice.speaker,
                        choice.blend.map(|(b, s)| (b, (s * 100.0) as i32)),
                    );
                    let changed =
                        made_for.is_some_and(|(s, _)| (s == OWN) != (choice.speaker == OWN));
                    if talker.is_none()
                        || changed
                        || choice.blend.is_some() && made_for != Some(wanted)
                        || choice.blend.is_none() && made_for.is_some_and(|(_, b)| b.is_some())
                    {
                        talker = Some(Talker::load(choice.speaker, choice.blend));
                        made_for = Some(wanted);
                    }
                    // Sentence by sentence, so the first words come quickly.
                    let sentences: Vec<&str> = text
                        .split_inclusive(['.', '!', '?'])
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .collect();
                    let sentences = match &talker {
                        Some(Some(Talker::Copied(_))) => copied::with_short_ones_joined(&sentences),
                        _ => sentences.iter().map(|s| s.to_string()).collect(),
                    };
                    for (place, sentence) in sentences.iter().enumerate() {
                        if !still_wanted() {
                            break;
                        }
                        let manner = feeling.manner(place, place + 1 == sentences.len());
                        let made = synthesize(
                            talker.as_ref().and_then(Option::as_ref),
                            &feeling.punctuate(sentence),
                            &choice,
                            &manner,
                        );
                        let Some((sound, length)) = made else { break };
                        play(sound, length, last_part && place + 1 == sentences.len());
                    }
                }
            }
        });
        Self {
            turn,
            player,
            ask: Mutex::new(ask),
            ends,
        }
    }

    /// Starts speaking and returns at once. Anything still being said is cut off.
    pub fn say(&self, parts: Vec<(String, Feeling)>, choice: Choice) {
        self.hush();
        let id = self.turn.load(Ordering::SeqCst);
        // Making the first words takes a moment, and they mustn't come as a surprise.
        *self.ends.lock().unwrap() = Some(Instant::now() + Duration::from_secs(4));
        let _ = self.ask.lock().unwrap().send((id, parts, choice));
    }

    pub fn hush(&self) {
        self.turn.fetch_add(1, Ordering::SeqCst);
        *self.ends.lock().unwrap() = None;
        if let Some(player) = self.player.lock().unwrap().take() {
            player.stop();
        }
    }
}

/// Who speaks on this PC.
pub enum Talker {
    Kokoro(Kokoro),
    Copied(Copied),
}

impl Talker {
    /// The person's own voice if they chose it and its files are there. Otherwise Kokoro.
    fn load(speaker: i32, blend: Option<(i32, f32)>) -> Option<Self> {
        if speaker == OWN {
            if let Some(copied) = Copied::load() {
                return Some(Self::Copied(copied));
            }
        }
        Kokoro::load(speaker, blend).map(Self::Kokoro)
    }
}

pub struct Kokoro(OfflineTts, Pronouncer);

impl Kokoro {
    pub fn load(speaker: i32, blend: Option<(i32, f32)>) -> Option<Self> {
        let folder = model("kokoro-multi")?;
        let list = std::fs::read_to_string(folder.join("lexicon-us-en.txt")).ok()?;
        let mut config = OfflineTtsConfig::default();
        config.model.kokoro.model = file(&folder, "model.onnx");
        let mixed =
            blend.and_then(|(other, share)| mix(&folder.join("voices.bin"), speaker, other, share));
        config.model.kokoro.voices = mixed
            .map(|m| m.to_string_lossy().into_owned())
            .or(file(&folder, "voices.bin"));
        config.model.kokoro.tokens = file(&folder, "tokens.txt");
        config.model.kokoro.lexicon = file(&folder, "lexicon-us-en.txt");
        config.model.num_threads = 4;
        Some(Self(OfflineTts::create(&config)?, Pronouncer::new(&list)))
    }

    pub fn speak(&self, text: &str, speaker: i32, speed: f32) -> Option<GeneratedAudio> {
        let sounds = self.1.sentence(text);
        if sounds.is_empty() {
            return None;
        }
        let options = GenerationConfig {
            sid: speaker,
            speed,
            phoneme_codepoints: Some(vec![sounds]),
            ..Default::default()
        };
        self.0
            .generate_with_config("", &options, None::<fn(&[f32], f32) -> bool>)
    }
}

/// Something to play.
pub enum Sound {
    /// Plain sound: the samples, and how many there are in a second.
    Samples(Vec<f32>, u32),
    /// A whole file, as an online voice or the system's own voice makes it.
    File(Vec<u8>, &'static str),
}

fn synthesize(
    talker: Option<&Talker>,
    text: &str,
    choice: &Choice,
    manner: &Manner,
) -> Option<(Sound, Duration)> {
    // Playing faster raises the voice, so to change only its height it is spoken slower first.
    let (made, height) = match talker {
        // It already speaks with feeling, and bending its height would only blur it.
        Some(Talker::Copied(c)) => (c.speak(text, choice.speed / choice.pitch), choice.pitch),
        Some(Talker::Kokoro(k)) => {
            let height = choice.pitch * manner.pitch;
            let speaker = if choice.speaker == OWN {
                3
            } else {
                choice.speaker
            };
            let made = k.speak(text, speaker, choice.speed * manner.speed / height);
            let made = made.map(|a| (a.samples().to_vec(), a.sample_rate() as u32));
            (made, height)
        }
        None => (None, 1.0),
    };
    let Some((mut samples, rate)) = made else {
        return platform::system_voice(text);
    };
    let length = samples.len() as f32 / (rate as f32 * height) + manner.pause;
    effects::apply(&choice.effect, &mut samples, rate);
    Some((
        Sound::Samples(samples, (rate as f32 * height) as u32),
        Duration::from_secs_f32(length),
    ))
}

/// Sends only the words to be spoken. `None` if anything goes wrong.
fn from_online(from: &Online, text: &str, speed: f32, feeling: Feeling) -> Option<Sound> {
    match from {
        Online::ElevenLabs(key, voice) => from_elevenlabs(key, voice, text, speed, feeling),
        Online::Google(key, voice) => from_google(key, voice, text, speed, feeling),
    }
}

fn from_google(key: &str, voice: &str, text: &str, speed: f32, feeling: Feeling) -> Option<Sound> {
    use base64::Engine as _;
    // Gemini follows directions about how to speak, which is what makes it sound human.
    let pace = if speed > 1.1 {
        "at a brisk pace"
    } else if speed < 0.9 {
        "slowly"
    } else {
        "at an easy pace"
    };
    let body = serde_json::json!({
        "contents": [{ "parts": [{ "text": format!(
            "Say this so it sounds {}, {pace}: {text}", feeling.direction()
        ) }] }],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": { "voiceConfig": { "prebuiltVoiceConfig": { "voiceName": voice } } }
        }
    });
    let reply: serde_json::Value = tauri::async_runtime::block_on(async {
        let client = reqwest::Client::builder().https_only(true).build().ok()?;
        let request = client
            .post(GOOGLE_VOICE)
            .header("x-goog-api-key", key)
            .json(&body);
        let reply = request.timeout(Duration::from_secs(12)).send().await.ok()?;
        reply.error_for_status().ok()?.json().await.ok()
    })?;
    // Plain 16-bit sound at 24,000 samples a second.
    let sound = reply["candidates"][0]["content"]["parts"][0]["inlineData"]["data"].as_str()?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(sound)
        .ok()?;
    Some(Sound::Samples(from_16_bit(&bytes), 24_000))
}

fn from_elevenlabs(
    key: &str,
    voice: &str,
    text: &str,
    speed: f32,
    feeling: Feeling,
) -> Option<Sound> {
    if voice.is_empty() || !voice.chars().all(char::is_alphanumeric) {
        return None;
    }
    let address =
        format!("https://api.elevenlabs.io/v1/text-to-speech/{voice}?output_format=pcm_24000");
    let body = serde_json::json!({
        "text": text, "model_id": "eleven_flash_v2_5",
        "voice_settings": { "speed": speed.clamp(0.7, 1.2), "stability": feeling.stability() }
    });
    let bytes = tauri::async_runtime::block_on(async {
        let client = reqwest::Client::builder().https_only(true).build().ok()?;
        let request = client.post(address).header("xi-api-key", key).json(&body);
        let reply = request.timeout(Duration::from_secs(10)).send().await.ok()?;
        reply.error_for_status().ok()?.bytes().await.ok()
    })?;
    Some(Sound::Samples(from_16_bit(&bytes), 24_000))
}

fn from_16_bit(bytes: &[u8]) -> Vec<f32> {
    let samples = bytes.as_chunks::<2>().0.iter();
    samples
        .map(|b| i16::from_le_bytes(*b) as f32 / 32768.0)
        .collect()
}

/// Mixes two voices into a new one: every number that describes a voice lands somewhere
/// between theirs. The result takes the first voice's place in a copy of the voices file.
fn mix(voices: &Path, first: i32, second: i32, share: f32) -> Option<PathBuf> {
    /// 510 lengths of 256 numbers, 4 bytes each.
    const SIZE: usize = 510 * 256 * 4;
    let mut all = std::fs::read(voices).ok()?;
    let place = |v: i32| usize::try_from(v).ok().map(|v| v * SIZE..(v + 1) * SIZE);
    let (a, b) = (place(first)?, place(second)?);
    let other = all.get(b)?.to_vec();
    for (x, y) in all
        .get_mut(a)?
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(other.as_chunks::<4>().0)
    {
        *x =
            (f32::from_le_bytes(*x) * (1.0 - share) + f32::from_le_bytes(*y) * share).to_le_bytes();
    }
    let file = std::env::temp_dir().join(format!("jack-voice-{}.bin", std::process::id()));
    std::fs::write(&file, all).ok()?;
    Some(file)
}

/// One sentence exactly as Jack would play it.
#[cfg(test)]
pub fn effects_for_test(
    voice: &Talker,
    text: &str,
    feeling: Feeling,
    effect: &str,
) -> (Vec<f32>, u32) {
    let choice = Choice {
        speaker: 3,
        speed: 1.0,
        volume: 1.0,
        pitch: 1.0,
        effect: effect.into(),
        mood: None,
        blend: None,
        online: None,
    };
    match synthesize(Some(voice), text, &choice, &feeling.manner(0, true)) {
        Some((Sound::Samples(samples, rate), _)) => (samples, rate),
        _ => panic!("no sound"),
    }
}
