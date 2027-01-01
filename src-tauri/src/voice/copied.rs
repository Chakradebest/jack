//! The person's own voice: Pocket TTS speaks like a short recording they put in
//! `models/voice/my-voice.wav`. It runs offline on the processor, so the graphics card stays free.

use std::collections::HashMap;

use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig, Wave};

use super::{file, model, models};

/// Its place in the list of voices, after Kokoro's 28.
pub const OWN: i32 = 28;

/// Are the recording and the speaking files there?
pub fn is_there() -> bool {
    model("sherpa-onnx-pocket-tts").is_some()
        && models().is_some_and(|m| m.join("my-voice.wav").is_file())
}

pub struct Copied {
    speaks: OfflineTts,
    like: Vec<f32>,
    rate: i32,
}

impl Copied {
    /// `None` if the recording or the speaking files aren't there.
    pub fn load() -> Option<Self> {
        let like = Wave::read(&file(&models()?, "my-voice.wav")?)?;
        let folder = model("sherpa-onnx-pocket-tts")?;
        let mut config = OfflineTtsConfig::default();
        let pocket = &mut config.model.pocket;
        pocket.lm_flow = file(&folder, "lm_flow.int8.onnx");
        pocket.lm_main = file(&folder, "lm_main.int8.onnx");
        pocket.encoder = file(&folder, "encoder.onnx");
        pocket.decoder = file(&folder, "decoder.int8.onnx");
        pocket.text_conditioner = file(&folder, "text_conditioner.onnx");
        pocket.vocab_json = file(&folder, "vocab.json");
        pocket.token_scores_json = file(&folder, "token_scores.json");
        pocket.voice_embedding_cache_capacity = 2;
        config.model.num_threads = 4;
        Some(Self {
            speaks: OfflineTts::create(&config)?,
            // Silence at the end tells it that the recording is over. Without it, the first
            // word it says comes out as the rest of the recording's last one.
            like: [like.samples(), &vec![0.0; like.sample_rate() as usize / 2]].concat(),
            rate: like.sample_rate(),
        })
    }

    /// Now and then a take is far too short or runs on and on. Then it is said again.
    pub fn speak(&self, text: &str, speed: f32) -> Option<(Vec<f32>, u32)> {
        let text = spoken(text);
        let letters = text.chars().filter(|c| c.is_alphanumeric()).count() as f32;
        if letters < 1.0 {
            return None;
        }
        let mut best: Option<(f32, Vec<f32>, u32)> = None;
        for take in 0..5 {
            let Some((mut samples, rate)) = self.take(&text, take) else {
                continue;
            };
            trim(&mut samples, rate);
            let seconds = samples.len() as f32 / rate as f32;
            let pauses = text.matches([',', '.', '!', '?', ':']).count() as f32;
            let usual = letters / 12.0 + pauses * 0.3;
            // Too long is the worse sign: then it says something twice, or never comes to an end.
            let off = (seconds / usual).ln();
            let off = if off > 0.0 { off * 1.8 } else { -off };
            if best.as_ref().is_none_or(|b| off < b.0) {
                best = Some((off, samples, rate));
            }
            if off < 0.75 {
                break;
            }
        }
        let (_, samples, rate) = best?;
        Some((stretch(samples, rate, speed), rate))
    }

    fn take(&self, text: &str, take: i32) -> Option<(Vec<f32>, u32)> {
        let options = GenerationConfig {
            reference_audio: Some(self.like.clone()),
            reference_sample_rate: self.rate,
            num_steps: 5,
            silence_scale: 1.0,
            extra: Some(HashMap::from([
                ("temperature".into(), 0.5.into()),
                // The same sentence always sounds the same.
                ("seed".into(), (7 + take).into()),
                ("max_reference_audio_len".into(), 15.into()),
                // 12.5 a second. A single word sometimes never ends.
                (
                    "max_frames".into(),
                    ((text.len() as i32 * 2).clamp(40, 400) + 25).into(),
                ),
            ])),
            ..Default::default()
        };
        let made =
            self.speaks
                .generate_with_config(text, &options, None::<fn(&[f32], f32) -> bool>)?;
        let samples = made.samples().to_vec();
        (!samples.is_empty()).then(|| (samples, made.sample_rate() as u32))
    }
}

/// A voice that copies needs a few words to find its feet, so "Done." goes with what follows.
pub fn with_short_ones_joined(sentences: &[&str]) -> Vec<String> {
    let mut joined: Vec<String> = Vec::new();
    for sentence in sentences {
        let short = |s: &str| s.split_whitespace().count() < 4;
        match joined
            .last_mut()
            .filter(|last| short(last) || short(sentence))
        {
            Some(last) => *last = format!("{last} {sentence}"),
            None => joined.push(sentence.to_string()),
        }
    }
    joined
}

/// Written for the eye, such as "Ctrl+Z" and "20 mm", into words to say.
fn spoken(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    let text = text
        .replace('’', "'")
        .replace(['“', '”', '"', '(', ')', '*', '`'], "")
        .replace('+', " ")
        .replace('&', " and ")
        .replace('%', " percent")
        .replace(" > ", ", ");
    for word in text.split_whitespace() {
        let bare = word.trim_end_matches(|c: char| !c.is_alphanumeric());
        let end = &word[bare.len()..];
        let after_number = words
            .last()
            .is_some_and(|w| w.ends_with(|c: char| c.is_ascii_digit()));
        let said = match bare {
            "Ctrl" => "control",
            "Esc" => "escape",
            "Del" => "delete",
            "mm" if after_number => "millimetres",
            "cm" if after_number => "centimetres",
            _ => bare,
        };
        words.push(format!("{said}{end}"));
    }
    let mut said = words.join(" ");
    // A very short first sentence makes it stumble. With a comma it is one flowing sentence.
    if let Some((first, _)) = said.split_once(". ") {
        if first.split(' ').count() < 4 {
            said.replace_range(first.len()..first.len() + 1, ",");
        }
    }
    // Without an end, the voice doesn't know that the sentence is over.
    if said.ends_with(|c: char| c.is_alphanumeric()) {
        said.push('.');
    }
    said
}

/// Cuts the silence at both ends, and fades so that nothing clicks.
fn trim(samples: &mut Vec<f32>, rate: u32) {
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let loud = |s: &f32| s.abs() > peak * 0.015;
    let (Some(from), Some(to)) = (
        samples.iter().position(loud),
        samples.iter().rposition(loud),
    ) else {
        return;
    };
    let room = rate as usize / 25;
    samples.truncate((to + room * 2).min(samples.len()));
    samples.drain(..from.saturating_sub(room));
    let fade = (rate as usize / 100).min(samples.len() / 2);
    let end = samples.len();
    for i in 0..fade {
        let share = i as f32 / fade as f32;
        samples[i] *= share;
        samples[end - 1 - i] *= share;
    }
}

/// Faster or slower without changing the height: overlapping pieces, each placed where it
/// continues the one before it best.
fn stretch(samples: Vec<f32>, rate: u32, speed: f32) -> Vec<f32> {
    let (half, reach) = (rate as usize / 80, rate as usize / 100);
    if (speed - 1.0).abs() < 0.02 || samples.len() < half * 6 {
        return samples;
    }
    let mut out: Vec<f32> = samples[..half].to_vec();
    // Where the piece that is fading out goes on.
    let mut tail = half;
    let mut step = 1;
    loop {
        let wanted = (step as f32 * half as f32 * speed) as usize;
        if wanted + reach + half * 2 > samples.len() || tail + half > samples.len() {
            break;
        }
        let from = wanted.saturating_sub(reach);
        let fits = |at: &usize| -> f32 {
            let pairs = samples[*at..*at + half]
                .iter()
                .zip(&samples[tail..tail + half]);
            pairs.step_by(3).map(|(a, b)| a * b).sum()
        };
        let at = (from..wanted + reach)
            .step_by(2)
            .max_by(|a, b| fits(a).total_cmp(&fits(b)))
            .unwrap_or(wanted);
        out.extend((0..half).map(|i| {
            let share = i as f32 / half as f32;
            samples[tail + i] * (1.0 - share) + samples[at + i] * share
        }));
        tail = at + half;
        step += 1;
    }
    out.extend_from_slice(&samples[tail..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_is_written_for_the_eye() {
        assert_eq!(spoken("Press Ctrl+Z."), "Press control Z.");
        assert_eq!(spoken("Click “Add”"), "Click Add.");
        assert_eq!(spoken("Make it 20 mm wide"), "Make it 20 millimetres wide.");
        assert_eq!(spoken("Almost. Pick a colour."), "Almost, Pick a colour.");
        assert_eq!(spoken("Add > Mesh > Cube"), "Add, Mesh, Cube.");
    }

    #[test]
    fn short_sentences_are_said_together() {
        let said = with_short_ones_joined(&[
            "Done.",
            "That looks really great now.",
            "Click Add in the top row.",
            "Wow!",
        ]);
        assert_eq!(
            said,
            [
                "Done. That looks really great now.",
                "Click Add in the top row. Wow!"
            ]
        );
    }

    #[test]
    fn speed_changes_the_length_and_not_the_height() {
        let rate = 24_000;
        let tone = |i: usize| (i as f32 * 200.0 * std::f32::consts::TAU / rate as f32).sin();
        let sound: Vec<f32> = (0..rate as usize * 2).map(tone).collect();
        let crossings = |s: &[f32]| {
            let all = s.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
            all as f32 / (s.len() as f32 / rate as f32)
        };
        for speed in [0.7, 1.3] {
            let changed = stretch(sound.clone(), rate, speed);
            let length = changed.len() as f32 / sound.len() as f32;
            assert!((length * speed - 1.0).abs() < 0.06, "{speed}: {length}");
            assert!(
                (crossings(&changed) - 200.0).abs() < 6.0,
                "{}",
                crossings(&changed)
            );
        }
    }
}
