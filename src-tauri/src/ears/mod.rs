//! Jack's hearing. Everything happens on this PC and nothing is ever saved.
//!
//! The microphone is open only while it's switched on AND either "Hey Jack" is on
//! or the talk key is held. Switching it off closes it; it isn't just ignored.

mod spell;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use sherpa_onnx::{
    KeywordSpotter, KeywordSpotterConfig, LinearResampler, OfflineRecognizer,
    OfflineRecognizerConfig, OnlineStream, VadModelConfig, VoiceActivityDetector,
};

use crate::voice::{file, model, models};

/// What all the speech models expect: 16,000 samples a second.
const RATE: i32 = 16_000;
fn length(samples: usize) -> Duration {
    Duration::from_secs_f32(samples as f32 / RATE as f32)
}

/// How long a pause may be before Jack takes it as the end. "Next" should work at once. Anyone
/// saying more than that stops to think, and longer the longer it gets. After "and" or "with a"
/// there is always more to come. Too long costs a moment, and the button with the tick skips it.
/// Too short cuts people off, which is far worse.
fn patience(samples: usize, words: &str) -> Duration {
    const MORE: [&str; 53] = [
        "and",
        "or",
        "but",
        "so",
        "because",
        "with",
        "without",
        "the",
        "a",
        "an",
        "to",
        "of",
        "for",
        "in",
        "on",
        "at",
        "from",
        "that",
        "which",
        "then",
        "also",
        "like",
        "um",
        "uh",
        "uhm",
        "er",
        "my",
        "is",
        "are",
        "be",
        "should",
        "by",
        "about",
        "if",
        "when",
        "where",
        "maybe",
        "plus",
        "want",
        "need",
        "make",
        "has",
        "have",
        "i",
        "can",
        "could",
        "will",
        "just",
        "how",
        "what",
        "why",
        "basically",
        "actually",
    ];
    const WISH: [&str; 12] = [
        "want", "need", "make", "making", "build", "create", "design", "model", "draw", "should",
        "would", "help",
    ];
    let unfinished = words.trim_end().ends_with([',', '-', '…']) || words.ends_with("...");
    let words: Vec<String> = words.split_whitespace().map(bare).collect();
    // They say themselves that this was all.
    let end = words.join(" ");
    let over = [
        "thats all",
        "thats it",
        "thats everything",
        "go ahead",
        "start now",
    ];
    if over.iter().any(|o| end.ends_with(o)) {
        return Duration::from_millis(900);
    }
    // The short answers that steer a lesson.
    const COMMANDS: [&str; 24] = [
        "next",
        "next step",
        "yes",
        "no",
        "yeah",
        "yep",
        "nope",
        "done",
        "stop",
        "pause",
        "wait",
        "start",
        "start it",
        "back",
        "go back",
        "again",
        "repeat that",
        "continue",
        "cancel",
        "ok",
        "okay",
        "slow down",
        "too fast",
        "i did it",
    ];
    let without_call = words
        .iter()
        .skip_while(|w| ["hey", "jack", "hi"].contains(&w.as_str()));
    let command = without_call.cloned().collect::<Vec<_>>().join(" ");
    if COMMANDS.contains(&command.as_str()) {
        return Duration::from_millis(1500);
    }
    // They only announce what comes next.
    const OPENING: [&str; 8] = [
        "question",
        "idea",
        "listen",
        "explain",
        "problem",
        "the thing",
        "tell you something",
        "you know what",
    ];
    let opens = words.len() < 9 && OPENING.iter().any(|o| end.ends_with(o));
    let by_length = match samples as f32 / RATE as f32 {
        ..4.5 => 2500,
        ..12.0 => 4000,
        _ => 6000,
    };
    let hanging = words.len() > 1 && words.last().is_some_and(|w| MORE.contains(&w.as_str()));
    let least = if opens || unfinished || hanging {
        8000
    } else if words.len() > 3 && words.iter().any(|w| WISH.contains(&w.as_str())) {
        4000
    } else {
        0
    };
    Duration::from_millis(by_length.max(least))
}

const SAME_CALLER: Duration = Duration::from_secs(600);
/// Jack's voice hangs in the room for a moment.
const ECHO: Duration = Duration::from_millis(700);
const GIVE_UP: Duration = Duration::from_secs(8);
/// Only so that a forgotten microphone doesn't stay open for ever.
const LONGEST: Duration = Duration::from_secs(60 * 60);
/// What they say is turned into text stretch by stretch, while they go on. The reader gives up
/// after the first long pause in a recording and drops the rest, so it never gets one: a
/// stretch ends in a pause, or at the latest after this much.
const LONGEST_PIECE: usize = RATE as usize * 24;
const PAUSE: Duration = Duration::from_millis(450);
/// Free the reader's memory after this long without speech.
const REST_AFTER: Duration = Duration::from_secs(300);
/// How much sound to keep from before "Hey Jack" was recognised. People don't pause after
/// it, so their first words are already in there.
const LOOK_BACK: usize = RATE as usize * 3 / 2;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// The microphone is closed.
    Off,
    /// Open, but only waiting for "Hey Jack".
    Waiting,
    Listening,
    /// Turning speech into text. The microphone is no longer being recorded.
    Understanding,
    /// No microphone, or the speech files are missing.
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub enum News {
    State(State),
    /// How loud it is, from 0 to 1, while listening.
    Level(f32),
    /// The words so far, while they are still talking.
    SoFar(String),
    Heard(String),
}

#[derive(Default)]
pub struct Switches {
    /// What the person calls Jack.
    pub name: Mutex<String>,
    pub on: AtomicBool,
    pub wake_word: AtomicBool,
    pub holding: AtomicBool,
    pub cancel: AtomicBool,
    /// They pressed the button that says they have finished talking.
    pub done: AtomicBool,
    /// Until then, whatever they say belongs to what they asked for, without "Hey Jack". Set
    /// while Jack thinks or shows a plan, when people go on talking.
    pub more_until: Mutex<Option<Instant>>,
    /// When Jack's own voice ends, so that it never listens to itself.
    pub jack_talks: Arc<Mutex<Option<Instant>>>,
}

/// One thing the person is saying, from start to end.
struct Turn {
    held: bool,
    /// What hasn't been turned into text yet.
    sound: Vec<f32>,
    /// The text so far, what is still being read, and how many samples that came from.
    words: String,
    reading: VecDeque<mpsc::Receiver<String>>,
    heard: usize,
    /// There is a voice in what hasn't been turned into text yet.
    voiced: bool,
    began: Instant,
    /// Samples since the last voice, or `None` if there was none yet. Counted in the sound itself:
    /// a clock would run on while Jack is busy reading, and take that for their silence.
    silence: Option<usize>,
    /// They said only "Hey Jack" and then paused, so Jack is still waiting for the rest.
    waited: bool,
    /// They went on without saying "Hey Jack" again.
    follows: bool,
    /// How loud the voice was: the squares added up, and the plain numbers. Dividing them gives a
    /// level that the small pauses between words don't pull down.
    loud: (f32, f32),
}

/// Starts listening on its own thread, following the switches from then on.
pub fn start(switches: Arc<Switches>, tell: impl Fn(News) + Send + 'static) {
    std::thread::spawn(move || Ears::new(switches, tell).run());
}

/// Turns sound into text on a thread of its own. It takes a second or two for a long stretch,
/// and meanwhile the ears have to go on listening.
struct Reader(mpsc::Sender<(Vec<f32>, mpsc::Sender<String>)>);

impl Reader {
    fn start() -> Self {
        let (ask, asked) = mpsc::channel::<(Vec<f32>, mpsc::Sender<String>)>();
        std::thread::spawn(move || {
            let mut reader: Option<OfflineRecognizer> = None;
            loop {
                match asked.recv_timeout(REST_AFTER) {
                    Ok((sound, answer)) => {
                        if reader.is_none() {
                            reader = speech_reader();
                        }
                        let text = reader.as_ref().filter(|_| !sound.is_empty());
                        let text = text.map(|r| read_speech(r, &sound)).unwrap_or_default();
                        let _ = answer.send(text);
                    }
                    // It needs a lot of memory, so it goes when nobody has talked for a while.
                    Err(RecvTimeoutError::Timeout) => reader = None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        Self(ask)
    }

    /// The text comes later. Without sound, it only gets ready.
    fn read(&self, sound: Vec<f32>) -> mpsc::Receiver<String> {
        let (send, text) = mpsc::channel();
        let _ = self.0.send((sound, send));
        text
    }
}

struct Ears<F> {
    switches: Arc<Switches>,
    tell: F,
    state: State,
    wake: Option<KeywordSpotter>,
    /// Exists only while someone is speaking. The detector goes stale if it runs on and
    /// on, so each time speech starts it gets a fresh one.
    phrase: Option<OnlineStream>,
    /// The last moments of sound, so the start of "Hey" isn't cut off.
    recent: Vec<f32>,
    /// Samples since the last voice.
    quiet: usize,
    /// The loudest sound lately, to turn a quiet microphone up.
    loudest: f32,
    /// How loud it really was just now, before turning it up.
    near: f32,
    now: f32,
    /// How loud the person is who said "Hey Jack". Only a voice like that may go on without
    /// the name: a television or someone further away is quieter.
    caller: Option<(f32, Instant)>,
    voice_check: Option<VoiceActivityDetector>,
    reader: Reader,
    turn: Option<Turn>,
    /// The name the detector was made for, and how the reader writes it.
    name: String,
    heard_as: Vec<String>,
}

impl Turn {
    fn add(&mut self, text: &str) {
        self.words = format!("{} {}", self.words, text.trim()).trim().to_string();
    }
}

/// The quietest moment in the last seconds.
fn quietest(sound: &[f32]) -> usize {
    let step = RATE as usize / 10;
    let from = sound.len().saturating_sub(RATE as usize * 6);
    let loud = |at: &usize| sound[*at..at + step].iter().map(|s| s * s).sum::<f32>();
    let places = (from..sound.len().saturating_sub(step)).step_by(step);
    places
        .min_by(|a, b| loud(a).total_cmp(&loud(b)))
        .map_or(sound.len(), |at| at + step / 2)
}

impl<F: Fn(News)> Ears<F> {
    fn new(switches: Arc<Switches>, tell: F) -> Self {
        let state = State::Off;
        Self {
            switches,
            tell,
            state,
            wake: None,
            phrase: None,
            recent: Vec::new(),
            quiet: 0,
            loudest: 0.0,
            near: 0.0,
            now: 0.0,
            caller: None,
            voice_check: None,
            reader: Reader::start(),
            turn: None,
            name: "Jack".into(),
            heard_as: Vec::new(),
        }
    }

    fn set(&mut self, state: State) {
        if self.state != state {
            self.state = state;
            (self.tell)(News::State(state));
        }
    }

    fn run(mut self) {
        let mut microphone: Option<(cpal::Stream, mpsc::Receiver<Vec<f32>>, LinearResampler)> =
            None;
        loop {
            let name = self.switches.name.lock().unwrap().clone();
            if name != self.name {
                // A new name needs a new detector.
                (self.name, self.wake, self.phrase) = (name, None, None);
                microphone = None;
            }
            let on = |s: &AtomicBool| s.load(Ordering::SeqCst);
            let (allowed, wake) = (on(&self.switches.on), on(&self.switches.wake_word));
            if self.switches.cancel.swap(false, Ordering::SeqCst) || !allowed {
                self.turn = None;
            }
            if !allowed || !(wake || on(&self.switches.holding) || self.turn.is_some()) {
                microphone = None; // closes it
                self.set(State::Off);
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            if microphone.is_none() {
                microphone = open_microphone();
                if microphone.is_none() || !self.load(wake) {
                    microphone = None;
                    self.set(State::Unavailable);
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
            }
            let Some((_, sound, resampler)) = &microphone else {
                continue;
            };
            match sound.recv_timeout(Duration::from_millis(100)) {
                Ok(raw) => {
                    let mut samples = resampler.resample(&raw, false);
                    if !samples.is_empty() {
                        self.turn_up(&mut samples);
                        self.hear(&samples, wake);
                    }
                }
                Err(RecvTimeoutError::Timeout) => self.hear(&[], wake),
                // Unplugged: try again from the top.
                Err(RecvTimeoutError::Disconnected) => microphone = None,
            }
        }
    }

    /// Loads the small models. The big one, for turning speech into text, waits until needed.
    fn load(&mut self, wake: bool) -> bool {
        if wake && self.wake.is_none() {
            self.wake = wake_detector(&self.name);
            self.learn_name();
        }
        if self.voice_check.is_none() {
            self.voice_check = voice_detector();
        }
        self.voice_check.is_some() && (!wake || self.wake.is_some())
    }

    /// Many laptop microphones are very quiet. Makes speech loud enough to recognise, without
    /// blowing up the noise of a silent room.
    fn turn_up(&mut self, samples: &mut [f32]) {
        self.now = loudness(samples);
        self.near = self.now.max(self.near * 0.97);
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        self.loudest = peak.max(self.loudest * 0.985);
        if self.loudest > 0.004 {
            let gain = (0.35 / self.loudest).clamp(1.0, 12.0);
            samples
                .iter_mut()
                .for_each(|s| *s = (*s * gain).clamp(-1.0, 1.0));
        }
    }

    /// Handles the next bit of sound, already at 16,000 samples a second.
    fn hear(&mut self, samples: &[f32], wake: bool) {
        let holding = self.switches.holding.load(Ordering::SeqCst);
        if self.turn.is_none() {
            if holding {
                self.begin(true, Vec::new());
            } else {
                self.set(if wake { State::Waiting } else { State::Off });
                let called = wake && self.heard_wake_word(samples) && self.really_said_it();
                let goes_on = !called && wake && self.goes_on();
                if called || goes_on {
                    let already = std::mem::take(&mut self.recent);
                    self.begin(false, already);
                    if let Some(turn) = &mut self.turn {
                        turn.follows = goes_on;
                    }
                }
                return;
            }
        }
        if let Some(v) = &self.voice_check {
            v.accept_waveform(samples);
            while !v.is_empty() {
                v.pop(); // or everything they ever said piles up in there
            }
        }
        let speaking = self.voice_check.as_ref().is_some_and(|v| v.detected());
        let Some(turn) = &mut self.turn else { return };
        turn.sound.extend_from_slice(samples);
        // What has been read meanwhile, in the order it was said.
        let mut news = false;
        while let Some(Ok(text)) = turn.reading.front().map(|t| t.try_recv()) {
            turn.reading.pop_front();
            turn.add(&text);
            news = true;
        }
        if news {
            (self.tell)(News::SoFar(turn.words.clone()));
        }
        if speaking {
            turn.silence = Some(0);
            turn.voiced = true;
            turn.loud = (turn.loud.0 + self.now * self.now, turn.loud.1 + self.now);
        } else if let Some(silence) = &mut turn.silence {
            // Nothing at all from the microphone for a tenth of a second is silence too. Sound
            // itself comes in far smaller bits, and each counts only for as long as it is.
            *silence += match samples.len() {
                0 => RATE as usize / 10,
                some => some,
            };
        }
        let so_far = turn.heard + turn.sound.len();
        let paused = |least: Duration| turn.silence.is_some_and(|s| length(s) > least);
        // The last words are still being read, and they may say that more is coming. The first
        // time, the reader has to load as well. It is never cut short on a guess.
        let patience = match turn.reading.is_empty() {
            true => patience(so_far, &turn.words),
            false => Duration::from_secs(30),
        };
        let pressed = self.switches.done.swap(false, Ordering::SeqCst);
        let finished = turn.held && !holding
            || pressed
            || !turn.held && paused(patience)
            || length(so_far) > LONGEST;
        let nothing = !turn.held && turn.silence.is_none() && length(so_far) > GIVE_UP;
        let by_pause = !turn.held && length(so_far) <= LONGEST && !pressed;
        if finished {
            // Too quiet for the detector, but perhaps there were words.
            if !(by_pause && self.still_talking()) {
                self.finish();
            }
        } else if nothing {
            self.turn = None;
        } else if turn.voiced && (turn.sound.len() > LONGEST_PIECE || paused(PAUSE)) {
            self.read_piece();
        } else if !samples.is_empty() {
            let loud = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
            (self.tell)(News::Level((loud.sqrt() * 8.0).min(1.0)));
        }
    }

    fn begin(&mut self, held: bool, already: Vec<f32>) {
        if let Some(v) = &self.voice_check {
            v.reset();
        }
        self.switches.done.store(false, Ordering::SeqCst);
        self.reader.read(Vec::new()); // gets ready while they talk
        let voiced = !already.is_empty();
        self.turn = Some(Turn {
            held,
            silence: voiced.then_some(0),
            sound: already,
            words: String::new(),
            reading: VecDeque::new(),
            heard: 0,
            voiced,
            began: Instant::now(),
            waited: false,
            follows: false,
            loud: (0.0, 0.0),
        });
        self.set(State::Listening);
    }

    /// Has what was said so far turned into text, while they go on.
    fn read_piece(&mut self) {
        let Some(turn) = &mut self.turn else { return };
        let mut sound = std::mem::take(&mut turn.sound);
        turn.voiced = false;
        if sound.len() > LONGEST_PIECE {
            // They haven't paused for a long while. Cut where it is quietest, not inside a word.
            turn.sound = sound.split_off(quietest(&sound));
            turn.voiced = true;
        }
        turn.heard += sound.len();
        turn.reading.push_back(self.reader.read(sound));
    }

    /// A quiet or distant voice can slip past the detector. So before Jack takes a pause as the
    /// end, the careful reader listens to it. If there are words in it, it wasn't a pause.
    fn still_talking(&mut self) -> bool {
        let Some(turn) = &mut self.turn else {
            return false;
        };
        let peak = turn.sound.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        if turn.voiced || !turn.reading.is_empty() || peak < 0.01 {
            return false;
        }
        let sound = std::mem::take(&mut turn.sound);
        let samples = sound.len();
        let text = self.reader.read(sound).recv().unwrap_or_default();
        let Some(turn) = &mut self.turn else {
            return false;
        };
        turn.heard += samples;
        if !has_words(&text) {
            return false;
        }
        turn.add(&text);
        turn.silence = Some(0);
        (self.tell)(News::SoFar(turn.words.clone()));
        true
    }

    /// Someone goes on talking while Jack is still thinking or showing its plan.
    fn goes_on(&self) -> bool {
        let now = Instant::now();
        let until = *self.switches.more_until.lock().unwrap();
        let talks = *self.switches.jack_talks.lock().unwrap();
        until.is_some_and(|t| now < t)
            && talks.is_none_or(|t| now > t + ECHO)
            && self.voice_check.as_ref().is_some_and(|v| v.detected())
            && self.caller_level().is_some_and(|l| self.near > l * 0.6)
    }

    /// After ten minutes they may sit somewhere else. Someone who typed never called at all.
    fn caller_level(&self) -> Option<f32> {
        let recent = self.caller.filter(|(_, at)| at.elapsed() < SAME_CALLER);
        recent.map(|(level, _)| level)
    }

    fn finish(&mut self) {
        let Some(mut turn) = self.turn.take() else {
            return;
        };
        // A quick tap of the key means "let me type".
        if turn.held && turn.began.elapsed() < Duration::from_millis(350) || turn.silence.is_none()
        {
            return;
        }
        let level = turn.loud.0 / turn.loud.1.max(1e-9);
        if !turn.follows && level > 0.0 {
            self.caller = Some((level, Instant::now()));
        } else if self.caller_level().is_some_and(|l| level < l * 0.45) {
            return; // somebody else, further away
        }
        self.set(State::Understanding);
        // What comes next is something new. Or the end of this would be heard twice.
        self.recent.clear();
        self.phrase = None;
        if let Some(v) = &self.voice_check {
            v.reset();
        }
        if turn.voiced {
            turn.reading
                .push_back(self.reader.read(std::mem::take(&mut turn.sound)));
        }
        while let Some(text) = turn.reading.pop_front() {
            turn.add(&text.recv().unwrap_or_default());
        }
        let text = std::mem::take(&mut turn.words);
        let words = if turn.held {
            text
        } else {
            without_name(&text, &self.name, &self.heard_as).unwrap_or(text)
        };
        if words.chars().filter(|c| c.is_alphanumeric()).count() > 1 {
            (self.tell)(News::Heard(words));
        } else if !turn.held && !turn.waited && !turn.follows {
            // Only "Hey Jack" so far: keep listening for what they want.
            self.begin(false, Vec::new());
            if let Some(turn) = &mut self.turn {
                turn.waited = true;
            }
        }
    }

    /// A name like "Zephyr" may be written down as "Zefir". So Jack says the new name in a few of
    /// his own voices, reads what he hears, and remembers those spellings.
    fn learn_name(&mut self) {
        self.heard_as.clear();
        if self.name == "Jack" {
            return; // his own near misses are known
        }
        let Some(voice) = crate::voice::Kokoro::load(3, None) else {
            return;
        };
        for speaker in [2, 3, 16, 21, 26] {
            let Some(audio) = voice.speak(&format!("Hey {}, hello.", self.name), speaker, 1.0)
            else {
                continue;
            };
            let Some(resampler) = LinearResampler::create(audio.sample_rate(), RATE) else {
                continue;
            };
            let mut sound = resampler.resample(audio.samples(), true);
            sound.extend(vec![0.0; 8_000]);
            let said = self.read(&sound);
            let words: Vec<String> = said.split_whitespace().map(bare).collect();
            // Only the word between "hey" and "hello", and never an everyday word.
            const COMMON: [&str; 8] =
                ["hey", "hello", "there", "the", "you", "and", "this", "that"];
            if let [first, name, last] = words.as_slice() {
                let fits = first.starts_with('h') && last == "hello" && name.len() > 2;
                if fits && !COMMON.contains(&name.as_str()) && !self.heard_as.contains(name) {
                    self.heard_as.push(name.clone());
                }
            }
        }
    }

    fn read(&self, sound: &[f32]) -> String {
        self.reader.read(sound.to_vec()).recv().unwrap_or_default()
    }

    /// The detector is set to be generous, so words like "jacket" set it off too. The
    /// careful reader checks the last moment of sound before anything appears on screen.
    fn really_said_it(&mut self) -> bool {
        let recent = std::mem::take(&mut self.recent);
        let said = without_name(&self.read(&recent), &self.name, &self.heard_as).is_some();
        self.recent = recent;
        said
    }

    fn heard_wake_word(&mut self, samples: &[f32]) -> bool {
        let (Some(spotter), Some(voice)) = (&self.wake, &self.voice_check) else {
            return false;
        };
        self.recent.extend_from_slice(samples);
        voice.accept_waveform(samples);
        while !voice.is_empty() {
            voice.pop(); // finished pieces of speech aren't needed here
        }
        if voice.detected() {
            self.quiet = 0;
            if self.phrase.is_none() {
                let phrase = spotter.create_stream();
                let start = self.recent.len().saturating_sub(RATE as usize * 7 / 10);
                phrase.accept_waveform(RATE, &self.recent[start..]);
                self.phrase = Some(phrase);
            } else if let Some(phrase) = &self.phrase {
                phrase.accept_waveform(RATE, samples);
            }
        } else if let Some(phrase) = &self.phrase {
            // Keep going for a moment: the phrase is recognised just after it ends.
            phrase.accept_waveform(RATE, samples);
            self.quiet += samples.len();
        }
        let extra = self.recent.len().saturating_sub(LOOK_BACK);
        self.recent.drain(..extra);
        let Some(phrase) = &self.phrase else {
            return false;
        };
        while spotter.is_ready(phrase) {
            spotter.decode(phrase);
            if spotter
                .get_result(phrase)
                .is_some_and(|r| !r.keyword.is_empty())
            {
                self.phrase = None;
                return true;
            }
        }
        if self.quiet > RATE as usize {
            self.phrase = None;
        }
        false
    }
}

fn loudness(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

/// Real words, not the "Mm-hmm" that the reader sometimes finds in plain noise.
fn has_words(text: &str) -> bool {
    const NOISE: [&str; 14] = [
        "", "yeah", "mm", "mhm", "mmhmm", "hmm", "hm", "uh", "um", "ah", "oh", "okay", "so", "you",
    ];
    let mut words = text.split_whitespace().map(bare);
    words.any(|w| !NOISE.contains(&w.as_str()))
}

/// A word without capitals and punctuation.
fn bare(word: &str) -> String {
    word.to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

/// Everything after "Hey Jack", or `None` if nobody said it. The name itself is often misheard, so near misses count too.
fn without_name(text: &str, name: &str, heard_as: &[String]) -> Option<String> {
    // The reader knows 25 languages, and sometimes writes a short call in another one.
    const HELLO: [&str; 15] = [
        "hell", "hei", "hey", "hi", "hay", "ok", "okay", "a", "he", "they", "hello", "hej", "хей",
        "гей", "эй",
    ];
    const NAME: [&str; 14] = [
        "jack", "jacks", "jag", "jacque", "jacques", "jake", "jac", "yack", "jax", "jacked",
        "jock", "jug", "chuck", "джак",
    ];
    let name = bare(name);
    // Jack's own near misses are known. For another name, a letter or two may be wrong.
    let slack = name.len().div_ceil(4).clamp(1, 2);
    let is_name = |w: &str| match name.as_str() {
        "jack" => NAME.contains(&w),
        _ => {
            w.len() > 1 && (spell::difference(w, &name) <= slack || heard_as.iter().any(|h| h == w))
        }
    };
    let in_one = |w: &str| {
        ["hijack", "hijacked", "гайджак", "хейджак"].contains(&w) && name == "jack"
            || spell::difference(w, &format!("hey{name}")) <= 1
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    // Sound from just before may come along, so look a few words in, and take the last one.
    let last = words.iter().take(7).enumerate().rev().find(|(i, w)| {
        let (w, before) = (bare(w), i.checked_sub(1).map(|b| bare(words[b])));
        in_one(&w) && *i == 0
            || is_name(&w) && (*i == 0 || before.is_some_and(|b| HELLO.contains(&b.as_str())))
    });
    last.map(|(i, _)| words[i + 1..].join(" "))
}

type Microphone = (cpal::Stream, mpsc::Receiver<Vec<f32>>, LinearResampler);

fn open_microphone() -> Option<Microphone> {
    let device = cpal::default_host().default_input_device()?;
    let config = device.default_input_config().ok()?;
    let (channels, rate) = (config.channels() as usize, config.sample_rate());
    let (send, receive) = mpsc::channel();
    let stream = device
        .build_input_stream(
            config.into(),
            move |data: &[f32], _: &_| {
                // Average the channels into one.
                let one = data
                    .chunks(channels)
                    .map(|c| c.iter().sum::<f32>() / channels as f32);
                let _ = send.send(one.collect::<Vec<f32>>());
            },
            |_| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((stream, receive, LinearResampler::create(rate as i32, RATE)?))
}

fn wake_detector(name: &str) -> Option<KeywordSpotter> {
    let folder = model("sherpa-onnx-kws")?;
    let pieces = spell::Pieces::read(&folder.join("bpe.model"))?;
    // Generous on purpose: the careful reader checks every alarm.
    let keywords = [
        format!("{} :4.0 #0.03 @HEY", pieces.spell(&format!("Hey {name}"))?),
        format!("{} :3.0 #0.05 @NAME", pieces.spell(name)?),
        format!("{} :3.0 #0.05 @HI", pieces.spell(&format!("Hi {name}"))?),
    ];
    let mut config = KeywordSpotterConfig::default();
    let part = |name: &str| {
        file(
            &folder,
            &format!("{name}-epoch-12-avg-2-chunk-16-left-64.onnx"),
        )
    };
    config.model_config.transducer.encoder = part("encoder");
    config.model_config.transducer.decoder = part("decoder");
    config.model_config.transducer.joiner = part("joiner");
    config.model_config.tokens = file(&folder, "tokens.txt");
    config.model_config.num_threads = 1;
    config.keywords_buf = Some(keywords.join("\n"));
    KeywordSpotter::create(&config)
}

fn voice_detector() -> Option<VoiceActivityDetector> {
    let mut config = VadModelConfig::default();
    config.silero_vad.model = file(&models()?, "silero_vad.onnx");
    config.silero_vad.threshold = 0.4;
    config.silero_vad.min_silence_duration = 0.3;
    config.silero_vad.min_speech_duration = 0.15;
    config.silero_vad.window_size = 512;
    config.silero_vad.max_speech_duration = 30.0;
    config.sample_rate = RATE;
    config.num_threads = 1;
    VoiceActivityDetector::create(&config, 30.0)
}

fn speech_reader() -> Option<OfflineRecognizer> {
    let folder = model("sherpa-onnx-nemo-parakeet")?;
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer.encoder = file(&folder, "encoder.int8.onnx");
    config.model_config.transducer.decoder = file(&folder, "decoder.int8.onnx");
    config.model_config.transducer.joiner = file(&folder, "joiner.int8.onnx");
    config.model_config.tokens = file(&folder, "tokens.txt");
    config.model_config.model_type = Some("nemo_transducer".into());
    config.model_config.num_threads = 4;
    OfflineRecognizer::create(&config)
}

fn read_speech(reader: &OfflineRecognizer, sound: &[f32]) -> String {
    let stream = reader.create_stream();
    stream.accept_waveform(RATE, sound);
    reader.decode(&stream);
    stream
        .get_result()
        .map(|r| r.text.trim().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    /// Run with: cargo test reader_loads -- --ignored --nocapture
    #[test]
    #[ignore]
    fn reader_loads_quickly() {
        for _ in 0..2 {
            let began = std::time::Instant::now();
            assert!(super::speech_reader().is_some());
            println!("reader ready in {} ms", began.elapsed().as_millis());
        }
    }

    use super::*;

    #[test]
    fn only_the_request_is_left() {
        for (said, want) in [
            (
                "Hey Jack, how do I add a title?",
                Some("how do I add a title?"),
            ),
            (
                "Hey, Jack. Blur the background.",
                Some("Blur the background."),
            ),
            ("so yeah hey Jack open effects", Some("open effects")),
            ("Hijack, open effects", Some("open effects")),
            ("Hey Jack", Some("")),
            ("Jack, stop", Some("stop")),
            ("Show me what Jack built", None),
            ("The hijack story was on the news", None),
            ("How do I check my audio?", None),
            ("Hey, check this out", None),
            ("Hey Jax, how do I zoom?", Some("how do I zoom?")),
            ("Хей, Джак.", Some("")),
            ("", None),
        ] {
            assert_eq!(without_name(said, "Jack", &[]).as_deref(), want, "{said}");
        }
        for (said, want) in [
            ("Hey Nova, open effects", Some("open effects")),
            ("Hey Novah. What is a mask?", Some("What is a mask?")),
            ("Hey overt, zoom in", Some("zoom in")),
            ("The nova exploded", None),
            ("Hey Jack, stop", None),
        ] {
            assert_eq!(
                without_name(said, "Nova", &["overt".into()]).as_deref(),
                want,
                "{said}"
            );
        }
    }

    /// Tests play sound faster than it is, so the reader gets time to catch up before the silence.
    fn fall_silent<F: Fn(News)>(ears: &mut Ears<F>) {
        for _ in 0..1_500 {
            if ears.turn.is_none() {
                break;
            }
            if ears.turn.as_ref().is_some_and(|t| !t.reading.is_empty()) {
                std::thread::sleep(Duration::from_millis(20));
            }
            ears.hear(&[0.0; 160], false);
        }
    }

    /// A computer voice says something, as 16,000 samples a second.
    fn spoken(voice: &crate::voice::Kokoro, speaker: i32, words: &str) -> Vec<f32> {
        let audio = voice.speak(words, speaker, 1.0).unwrap();
        let resampler = LinearResampler::create(audio.sample_rate(), RATE).unwrap();
        let mut sound = vec![0.0; 8_000];
        sound.extend(resampler.resample(audio.samples(), true));
        sound.extend(vec![0.0; 12_000]);
        sound
    }

    /// Every feeling and effect must stay easy to understand, so the speech reader listens.
    /// Run with: cargo test feelings_stay -- --ignored --nocapture
    #[test]
    #[ignore]
    fn feelings_stay_understandable() {
        use crate::voice::{
            effects_for_test, feeling::Feeling, feeling::NAMES, Kokoro, Talker, EFFECTS,
        };
        let reader = speech_reader().unwrap();
        let words = "Click the effects tab and drag the title onto your timeline.";
        let plain = |t: &str| {
            t.to_lowercase()
                .replace(|c: char| !c.is_alphanumeric() && c != ' ', "")
        };
        let check = |what: String, voice: &Talker, feeling: Feeling, effect: &str| {
            let (samples, rate) = effects_for_test(voice, words, feeling, effect);
            let seconds = samples.len() as f32 / rate as f32;
            let mut sound = LinearResampler::create(rate as i32, RATE)
                .unwrap()
                .resample(&samples, true);
            sound.extend(vec![0.0; 8_000]);
            let read = plain(&read_speech(&reader, &sound));
            let wrong = plain(words)
                .split(' ')
                .filter(|w| !read.contains(w))
                .count();
            println!("{what:<22} {seconds:.1} s, words missed: {wrong}");
        };
        let voice = Talker::Kokoro(Kokoro::load(3, None).unwrap());
        for name in NAMES {
            check(name.into(), &voice, Feeling::named(name).unwrap(), "none");
        }
        for effect in EFFECTS {
            check(format!("effect {effect}"), &voice, Feeling::Calm, effect);
        }
        let mixed = Talker::Kokoro(Kokoro::load(3, Some((2, 0.4))).unwrap());
        check(
            "Heart mixed with Bella".into(),
            &mixed,
            Feeling::Calm,
            "studio",
        );
    }

    /// The person's own voice against Kokoro: words the reader misses, and how long it takes.
    /// Set JACK_SOUNDS to a folder to keep what was said.
    /// Run with: cargo test own_voice_is_clear --release -- --ignored --nocapture
    #[test]
    #[ignore]
    fn own_voice_is_clear() {
        use crate::voice::{effects_for_test, feeling::Feeling, Copied, Kokoro, Talker};
        let reader = speech_reader().unwrap();
        let said = [
            "Hi, I'm Jack. What would you like to learn today?",
            "Click Add in the row at the top.",
            "Move the mouse until the size looks right, then click once.",
            "Press Ctrl+Z to undo that.",
            "Almost. Still to do: choose the front face of the cube.",
            "You did it! That looks great.",
            "Type 20 mm for the width.",
            "I heard you. Tell me more, or say start.",
            "Open the Modifiers menu, and choose Mirror.",
            "Nice work. You did it yourself.",
            "That made a square instead. Let's delete it first.",
            "Done.",
            "A keyframe marks a place in time where something has a fixed value.",
            "Choose Object Mode at the top left, then Edit Mode in the list.",
            "I couldn't find that button. Is the window in front?",
            "Drag the title onto the timeline, above your video.",
            "The hole is a little bigger than the shaft, so that it slides on.",
            "Almost. Still to do: pick a colour.",
            "Let's try it another way: with the menu at the top.",
            "Is that what you wanted?",
            "Press Shift+S to start a sketch.",
            "Jupiter is the biggest planet, and Mercury is the smallest one.",
            "Yes. Save it first, then close the window.",
            "Take your time. I'm watching, and go on when it's done.",
        ];
        let plain = |t: &str| -> Vec<String> {
            let t = t
                .to_lowercase()
                .replace("control", "ctrl")
                .replace("millimetres", "mm");
            let t = t
                .replace("millimeters", "mm")
                .replace("twenty", "20")
                .replace('+', " ");
            t.split_whitespace()
                .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect())
                .collect()
        };
        let voices = [
            ("own", Talker::Copied(Copied::load().unwrap())),
            ("kokoro", Talker::Kokoro(Kokoro::load(3, None).unwrap())),
        ];
        for (name, voice) in voices {
            let (mut missed, mut all, mut spent, mut length) = (0, 0, 0.0, 0.0);
            for (n, words) in said.iter().enumerate() {
                let began = Instant::now();
                let (samples, rate) = effects_for_test(&voice, words, Feeling::Calm, "studio");
                let took = began.elapsed().as_secs_f32();
                let seconds = samples.len() as f32 / rate as f32;
                (spent, length) = (spent + took, length + seconds);
                if let Ok(folder) = std::env::var("JACK_SOUNDS") {
                    let file = format!("{folder}/{name}-{n:02}.wav");
                    sherpa_onnx::write(&file, &samples, rate as i32);
                }
                let mut sound = LinearResampler::create(rate as i32, RATE)
                    .unwrap()
                    .resample(&samples, true);
                sound.extend(vec![0.0; 8_000]);
                let read = read_speech(&reader, &sound);
                let heard = plain(&read);
                let wanted = plain(words);
                let wrong = wanted.iter().filter(|w| !heard.contains(w)).count();
                (missed, all) = (missed + wrong, all + wanted.len());
                println!("{name} {n:>2}: {took:.2} s for {seconds:.1} s, missed {wrong}: {read}");
            }
            println!(
                "{name}: {missed} of {all} words missed, {:.2} of the time it lasts",
                spent / length
            );
        }
    }

    /// Which of the two listeners hears the name, over many voices and in the middle of nothing.
    /// Run with: cargo test who_hears -- --ignored --nocapture
    #[test]
    #[ignore]
    fn who_hears_the_name() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let mut ears = Ears::new(Arc::default(), |_| {});
        assert!(ears.load(true));
        let (mut detector, mut reader, mut both, mut either, mut all) = (0, 0, 0, 0, 0);
        for speaker in 0..28 {
            for words in ["Hey Jack.", "Hey Jack, how do I add a title?"] {
                let sound = spoken(&voice, speaker, words);
                (ears.recent, ears.phrase) = (Vec::new(), None);
                let d = sound.chunks(1_600).any(|c| ears.heard_wake_word(c));
                let said = ears.read(&sound);
                let r = without_name(&said, "Jack", &[]).is_some();
                if !r {
                    println!("the reader wrote: {said:?} (detector {d})");
                }
                all += 1;
                detector += d as i32;
                reader += r as i32;
                both += (d && r) as i32;
                either += (d || r) as i32;
            }
        }
        println!("of {all}: detector {detector}, reader {reader}, both, as Jack needs: {both}, either {either}");
    }

    /// Someone talks for over a minute, with pauses to think, and every part must arrive.
    #[test]
    fn waits_for_the_rest_of_a_sentence() {
        let after =
            |seconds: i32, words| super::patience((seconds * RATE) as usize, words).as_millis();
        assert_eq!(after(2, "Hey Jack, next."), 1500);
        assert_eq!(after(3, "Add a title."), 2500);
        assert_eq!(after(3, "Hey Jack, I have a question."), 8000);
        assert_eq!(after(3, "When I open Blender,"), 8000);
        assert_eq!(after(8, "The cube is too big for the box here."), 4000);
        assert_eq!(after(3, "I want to make a knob."), 4000);
        assert_eq!(after(3, "I want to make a knob with a"), 8000);
        assert_eq!(after(20, "It is 20 mm wide, um."), 8000);
        assert_eq!(after(20, "It is 20 mm wide."), 6000);
        assert_eq!(after(20, "It is 20 mm wide. That's all."), 900);
    }

    /// A quiet voice in a noisy room, which stops to think for three seconds between sentences.
    /// Everything has to arrive as one wish. Run with: cargo test hard_room -- --ignored --nocapture
    #[test]
    #[ignore]
    fn hard_room() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let parts = [
            "I have a question.",
            "When I open my project, the picture is completely black.",
            "I already tried to restart it.",
            "And the last word is pineapple.",
        ];
        for (loud, noise) in [(1.0, 0.0), (0.05, 0.001), (0.02, 0.0015), (0.01, 0.0015)] {
            for speaker in [3, 16, 26] {
                let heard = Arc::new(Mutex::new(Vec::new()));
                let to = heard.clone();
                let mut ears = Ears::new(Arc::default(), move |news| {
                    if let News::Heard(words) = news {
                        to.lock().unwrap().push(words);
                    }
                });
                assert!(ears.load(false));
                ears.read(&[0.0; 8_000]); // loads it
                ears.begin(false, Vec::new());
                let mut random = 1u32;
                let mut sound: Vec<f32> = Vec::new();
                for part in parts {
                    sound.extend(spoken(&voice, speaker, part));
                    sound.extend(vec![0.0; RATE as usize * 2]);
                }
                sound.extend(vec![0.0; RATE as usize * 9]);
                for chunk in sound.chunks(160) {
                    let mut chunk: Vec<f32> = chunk
                        .iter()
                        .map(|s| {
                            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            s * loud + (random as f32 / u32::MAX as f32 - 0.5) * 2.0 * noise
                        })
                        .collect();
                    ears.turn_up(&mut chunk);
                    if ears.turn.is_some() {
                        std::thread::sleep(Duration::from_millis(1)); // ten times as fast as real
                        ears.hear(&chunk, false);
                    }
                }
                let heard = heard.lock().unwrap();
                if loud > 0.04 {
                    assert!(
                        heard.len() == 1 && heard[0].contains("pineapple"),
                        "{heard:?}"
                    );
                }
                println!(
                    "loud {loud}, noise {noise}, voice {speaker}: {} text(s) {heard:?}",
                    heard.len()
                );
            }
        }
    }

    /// They call Jack and go on without its name. A television in the background doesn't count.
    /// Run with: cargo test knows_who_called -- --ignored --nocapture
    #[test]
    #[ignore]
    fn knows_who_called() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let to = heard.clone();
        let switches = Arc::new(Switches::default());
        let mut ears = Ears::new(switches.clone(), move |news| {
            if !matches!(news, News::Level(_)) {
                println!("    {news:?}");
            }
            if let News::Heard(words) = news {
                to.lock().unwrap().push(words);
            }
        });
        assert!(ears.load(true));
        ears.read(&[0.0; 8_000]);
        *switches.more_until.lock().unwrap() = Some(Instant::now() + Duration::from_secs(300));
        let mut say = |words: &str, speaker: i32, loud: f32| {
            let mut sound = spoken(&voice, speaker, words);
            sound.extend(vec![0.0; RATE as usize * 7]);
            for chunk in sound.chunks(160) {
                let mut chunk: Vec<f32> = chunk.iter().map(|s| s * loud).collect();
                std::thread::sleep(Duration::from_millis(1));
                ears.turn_up(&mut chunk);
                ears.hear(&chunk, true);
            }
            std::mem::take(&mut *heard.lock().unwrap())
        };
        let tv = "The weather tomorrow will be sunny in most places.";
        assert!(say(tv, 26, 0.3).is_empty(), "nobody has called yet");
        let call = say("Hey Jack, how do I add a title?", 16, 0.3);
        println!("called: {call:?}");
        assert!(call.len() == 1 && call[0].contains("title"));
        let other = say(tv, 26, 0.06);
        println!("television: {other:?}");
        assert!(other.is_empty());
        let more = say("And please make it blue.", 16, 0.25);
        println!("went on: {more:?}");
        assert!(more.len() == 1 && more[0].contains("blue"));
    }

    /// Four minutes without a single real pause. Run with: cargo test breathless -- --ignored --nocapture
    #[test]
    #[ignore]
    fn breathless() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let to = heard.clone();
        let mut ears = Ears::new(Arc::default(), move |news| {
            if let News::Heard(words) = news {
                to.lock().unwrap().push(words);
            }
        });
        assert!(ears.load(false));
        let numbers = [
            "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
        ];
        let mut sound: Vec<f32> = Vec::new();
        for n in numbers.iter().cycle().take(36) {
            let part = spoken(&voice, 16, &format!("and then I want a hole that is {n} millimetres wide and goes all the way through the plate"));
            // Without the silence that the voice adds at both ends.
            let loud = |s: &f32| s.abs() > 0.02;
            let (from, to) = (
                part.iter().position(loud).unwrap(),
                part.iter().rposition(loud).unwrap(),
            );
            sound.extend(&part[from..to]);
        }
        let seconds = sound.len() / RATE as usize;
        ears.begin(false, Vec::new());
        let mut slowest = Duration::ZERO;
        for chunk in sound.chunks(1_600) {
            let began = Instant::now();
            ears.hear(chunk, false);
            slowest = slowest.max(began.elapsed());
        }
        fall_silent(&mut ears);
        let heard = heard.lock().unwrap();
        let holes = heard.join(" ").to_lowercase().matches("hole").count();
        println!("{seconds} s without a pause: {} text(s), {holes} of 36 holes, never deaf for more than {slowest:?}", heard.len());
        assert!(heard.len() == 1 && holes >= 34 && slowest < Duration::from_millis(100));
    }

    /// Run with: cargo test long_talk -- --ignored --nocapture
    #[test]
    #[ignore]
    fn long_talk() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let to = heard.clone();
        let mut ears = Ears::new(Arc::default(), move |news| {
            if let News::Heard(words) = news {
                to.lock().unwrap().push(words);
            }
        });
        assert!(ears.load(false));
        let parts = [
            "I want to make a knob for a rotary encoder.",
            "It should be about twenty millimetres wide, and I want it to feel nice when I turn it.",
            "The encoder has a shaft with a flat side, so the hole has to match that.",
            "I will print it on my own printer, in black plastic, and glue nothing.",
            "On the top there should be a small line, so that I can see where it points.",
            "Then I need a plate below it, with four holes for small screws in the corners.",
            "The plate must fit into a box that I already have, which is sixty millimetres wide.",
            "I have never used this program before, so please explain every step slowly.",
            "If something goes wrong, tell me how to undo it, because I always forget.",
            "After that I want to export it, and the last word of all this is pineapple.",
        ];
        let mut seconds = 0.0;
        ears.begin(false, Vec::new());
        for part in parts {
            let mut sound = spoken(&voice, 16, part);
            sound.extend(vec![0.0; RATE as usize * 6 / 10]);
            seconds += sound.len() as f32 / RATE as f32;
            sound.chunks(1_600).for_each(|c| ears.hear(c, false));
        }
        fall_silent(&mut ears);
        let heard = heard.lock().unwrap();
        println!(
            "{seconds:.0} s of talking came out as {} text(s):\n{}",
            heard.len(),
            heard.join("\n---\n")
        );
        assert_eq!(heard.len(), 1);
        let all = heard[0].to_lowercase();
        for word in [
            "knob",
            "twenty|20",
            "flat",
            "glue",
            "line",
            "screws",
            "sixty|60",
            "slowly",
            "undo",
            "pineapple",
        ] {
            assert!(
                word.split('|').any(|w| all.contains(w)),
                "{word} is missing"
            );
        }
    }

    /// Needs the speech files, not a microphone.
    /// Run with: cargo test hearing -- --ignored --nocapture
    #[test]
    #[ignore]
    fn hearing() {
        let voice = crate::voice::Kokoro::load(0, None).unwrap();
        let mut ears = Ears::new(Arc::default(), |_| {});
        assert!(ears.load(true));
        let mut heard = 0;
        for speaker in [2, 3, 7, 11, 12, 14, 16, 21, 24, 26, 27] {
            let sound = spoken(&voice, speaker, "Hey Jack.");
            let woke = sound.chunks(1_600).any(|c| ears.heard_wake_word(c));
            heard += woke as i32;
            println!(
                "voice {speaker} says Hey Jack: {}",
                if woke { "heard" } else { "MISSED" }
            );
        }
        println!("heard {heard} of 11");
        let others = [
            "Hey Jake, can you pass the salt?",
            "I bought a new jacket yesterday.",
            "Hey, check this out.",
            "The hijack story was on the news.",
            "Hey Mac, what's the time?",
            "Jack went up the hill.",
            "Okay, back to the timeline.",
            "They unpacked the black bags.",
        ];
        for words in others {
            for speaker in [3, 16, 26] {
                let sound = spoken(&voice, speaker, words);
                if sound
                    .chunks(1_600)
                    .any(|c| ears.heard_wake_word(c) && ears.really_said_it())
                {
                    println!("FALSE ALARM voice {speaker}: {words}");
                }
            }
        }
        // Other names, each with their own detector.
        for name in ["Nova", "Friday", "Aurora", "Luna", "Zephyr"] {
            (ears.name, ears.wake, ears.phrase) = (name.into(), None, None);
            assert!(ears.load(true), "{name}");
            let mut woke = 0;
            for speaker in [2, 3, 16, 21, 26] {
                let sound = spoken(&voice, speaker, &format!("Hey {name}, open the effects."));
                woke += sound
                    .chunks(1_600)
                    .any(|c| ears.heard_wake_word(c) && ears.really_said_it())
                    as i32;
            }
            println!("name {name}: {woke} of 5, written as {:?}", ears.heard_as);
        }
        // The rest needs the speech reader.
        let Some(reader) = speech_reader() else {
            return println!("no speech reader yet");
        };
        for words in [
            "How do I add a cinematic title?",
            "Show me how to make a mask in Photoshop.",
            "I did it.",
            "That's not right.",
        ] {
            let sound = spoken(&voice, 16, words);
            let began = Instant::now();
            println!(
                "said: {words}\n read: {} ({} ms)",
                read_speech(&reader, &sound),
                began.elapsed().as_millis()
            );
        }
        // In real time: without a pause, with a pause, and with a very quiet microphone.
        let all = |parts: &[&str], volume: f32| {
            let mut sound: Vec<f32> = parts.iter().flat_map(|p| spoken(&voice, 26, p)).collect();
            sound.extend(vec![0.0; RATE as usize * 6]);
            sound.iter_mut().for_each(|s| *s *= volume);
            sound
        };
        for (what, sound) in [
            (
                "no pause",
                all(&["Hey Jack how do I blur the background of my video?"], 1.0),
            ),
            (
                "a pause",
                all(&["Hey Jack.", "Show me how to add a title."], 1.0),
            ),
            (
                "very quiet",
                all(&["Hey Jack how do I export my video?"], 0.03),
            ),
        ] {
            let news = Arc::new(Mutex::new(Vec::new()));
            let log = news.clone();
            let mut ears = Ears::new(Arc::default(), move |n| {
                if let News::Heard(_) = n {
                    log.lock().unwrap().push(n);
                }
            });
            ears.load(true);
            for chunk in sound.chunks(1_600) {
                let mut chunk = chunk.to_vec();
                ears.turn_up(&mut chunk);
                ears.hear(&chunk, true);
                std::thread::sleep(Duration::from_millis(100));
            }
            println!("{what}: {:?}", news.lock().unwrap());
            assert_eq!(news.lock().unwrap().len(), 1);
        }
    }
}
