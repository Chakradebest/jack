//! Changes how a voice sounds after it is made: fuller, clearer, in a hall, or as a robot.

use std::f32::consts::TAU;

pub const NAMES: &[&str] = &[
    "none", "studio", "warm", "room", "hall", "dream", "radio", "robot",
];

/// Changes the sound, and leaves it equally loud whichever effect is chosen.
pub fn apply(effect: &str, sound: &mut Vec<f32>, rate: u32) {
    let rate = rate as f32;
    match effect {
        "studio" => {
            filter(sound, Shape::LowCut(75.0), rate);
            filter(sound, Shape::Bell(230.0, 1.5), rate);
            filter(sound, Shape::Bell(3400.0, 3.0), rate);
            filter(sound, Shape::HighShelf(8000.0, 3.0), rate);
            even_out(sound, rate);
        }
        "warm" => {
            filter(sound, Shape::Bell(190.0, 4.0), rate);
            filter(sound, Shape::HighShelf(6000.0, -3.0), rate);
            sound.iter_mut().for_each(|s| *s = (*s * 1.6).tanh());
        }
        "room" => echo(sound, rate, 0.35, 0.16),
        "hall" => echo(sound, rate, 0.8, 0.3),
        "dream" => {
            double(sound, rate);
            echo(sound, rate, 0.75, 0.32);
        }
        "radio" => {
            filter(sound, Shape::LowCut(420.0), rate);
            filter(sound, Shape::LowCut(420.0), rate);
            filter(sound, Shape::HighCut(2900.0), rate);
            sound.iter_mut().for_each(|s| *s = (*s * 3.5).tanh());
        }
        "robot" => {
            let wave = |i: usize| (TAU * 58.0 * i as f32 / rate).sin();
            sound
                .iter_mut()
                .enumerate()
                .for_each(|(i, s)| *s = *s * 0.45 + *s * wave(i) * 0.9);
            double(sound, rate);
        }
        _ => {}
    }
    let peak = sound.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.01 {
        let gain = 0.92 / peak;
        sound.iter_mut().for_each(|s| *s *= gain);
    }
}

enum Shape {
    LowCut(f32),
    HighCut(f32),
    /// Louder or quieter around one tone, in decibels.
    Bell(f32, f32),
    HighShelf(f32, f32),
}

/// The usual two-step filter, after Robert Bristow-Johnson's well-known recipes.
fn filter(sound: &mut [f32], shape: Shape, rate: f32) {
    let (tone, gain) = match shape {
        Shape::LowCut(f) | Shape::HighCut(f) => (f, 0.0),
        Shape::Bell(f, g) | Shape::HighShelf(f, g) => (f, g),
    };
    let w = TAU * tone.min(rate * 0.45) / rate;
    let (sin, cos) = w.sin_cos();
    let a = 10f32.powf(gain / 40.0);
    let q = if matches!(shape, Shape::Bell(..)) {
        0.9
    } else {
        0.707
    };
    let alpha = sin / (2.0 * q);
    let (b, d) = match shape {
        Shape::LowCut(_) => (
            [(1.0 + cos) / 2.0, -1.0 - cos, (1.0 + cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        ),
        Shape::HighCut(_) => (
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        ),
        Shape::Bell(..) => (
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        ),
        Shape::HighShelf(..) => {
            let root = 2.0 * a.sqrt() * alpha;
            (
                [
                    a * ((a + 1.0) + (a - 1.0) * cos + root),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                    a * ((a + 1.0) + (a - 1.0) * cos - root),
                ],
                [
                    (a + 1.0) - (a - 1.0) * cos + root,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos),
                    (a + 1.0) - (a - 1.0) * cos - root,
                ],
            )
        }
    };
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for s in sound {
        let x = *s;
        let y = (b[0] * x + b[1] * x1 + b[2] * x2 - d[1] * y1 - d[2] * y2) / d[0];
        (x2, x1, y2, y1) = (x1, x, y1, y);
        *s = y;
    }
}

/// Makes quiet words a little louder and loud ones a little quieter, as in a studio.
fn even_out(sound: &mut [f32], rate: f32) {
    let (rise, fall) = ((-1.0 / (0.005 * rate)).exp(), (-1.0 / (0.12 * rate)).exp());
    let mut level = 0.0f32;
    for s in sound {
        let now = s.abs();
        let speed = if now > level { rise } else { fall };
        level = speed * level + (1.0 - speed) * now;
        *s *= (0.18 / level.max(0.03)).powf(0.35);
    }
}

/// The voice a second time, slightly late and drifting, like two people speaking as one.
fn double(sound: &mut [f32], rate: f32) {
    let dry = sound.to_vec();
    for (i, s) in sound.iter_mut().enumerate() {
        let late = rate * (0.017 + 0.004 * (TAU * 0.7 * i as f32 / rate).sin());
        let at = i as f32 - late;
        if at >= 0.0 {
            *s = 0.7 * dry[i] + 0.5 * dry[at as usize];
        }
    }
}

/// A space around the voice: many soft echoes that fade, after Schroeder's classic design.
fn echo(sound: &mut Vec<f32>, rate: f32, size: f32, share: f32) {
    let dry = sound.clone();
    sound.resize(dry.len() + (rate * (0.25 + size)) as usize, 0.0);
    let at = |v: &[f32], i: usize| v.get(i).copied().unwrap_or(0.0);
    let mut wet = vec![0.0f32; sound.len()];
    for seconds in [0.0297, 0.0371, 0.0411, 0.0437] {
        let delay = (seconds * (0.7 + size * 0.6) * rate) as usize;
        let (keep, mut line, mut soft) = (0.6 + size * 0.27, vec![0.0f32; delay], 0.0);
        for (i, w) in wet.iter_mut().enumerate() {
            let old = line[i % delay];
            soft = old * 0.65 + soft * 0.35; // walls swallow high tones
            line[i % delay] = at(&dry, i) + soft * keep;
            *w += old * 0.25;
        }
    }
    for seconds in [0.005, 0.0017] {
        let delay = (seconds * rate) as usize;
        let mut line = vec![0.0f32; delay];
        for (i, w) in wet.iter_mut().enumerate() {
            let old = line[i % delay];
            let new = *w + old * 0.6;
            line[i % delay] = new;
            *w = old - new * 0.6;
        }
    }
    for (i, s) in sound.iter_mut().enumerate() {
        *s = at(&dry, i) * (1.0 - share * 0.4) + wet[i] * share * 1.6;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hertz: f32) -> Vec<f32> {
        (0..24_000)
            .map(|i| 0.3 * (TAU * hertz * i as f32 / 24_000.0).sin())
            .collect()
    }
    fn power(s: &[f32]) -> f32 {
        s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32
    }

    #[test]
    fn every_effect_is_safe_and_equally_loud() {
        for effect in NAMES {
            let mut sound = tone(220.0);
            apply(effect, &mut sound, 24_000);
            let peak = sound.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(
                (peak - 0.92).abs() < 0.01 && sound.iter().all(|s| s.is_finite()),
                "{effect}: {peak}"
            );
        }
        let mut silence = vec![0.0; 1000];
        apply("hall", &mut silence, 24_000);
        assert!(silence.iter().all(|s| *s == 0.0));
    }

    #[test]
    fn the_radio_has_no_deep_tones() {
        let (mut deep, mut middle) = (tone(90.0), tone(1200.0));
        for s in [&mut deep, &mut middle] {
            filter(s, Shape::LowCut(420.0), 24_000.0);
        }
        assert!(power(&middle) > 100.0 * power(&deep));
    }
}
