//! Windows' own player and its built-in voice.

use std::time::Duration;

use windows::core::{Interface, Result, HSTRING};
use windows::Media::Core::MediaSource;
use windows::Media::Playback::MediaPlayer;
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::{
    DataReader, DataWriter, IRandomAccessStream, InMemoryRandomAccessStream,
};

use crate::voice::Sound;

pub struct Player(MediaPlayer);

impl Player {
    /// Starts playing and returns at once.
    pub fn play(sound: &Sound, volume: f64) -> Option<Self> {
        let started = match sound {
            Sound::Samples(samples, rate) => start(&wav(samples, *rate), "audio/wav", volume),
            Sound::File(bytes, kind) => start(bytes, kind, volume),
        };
        started.ok().map(Self)
    }

    pub fn stop(self) {
        let _ = self.0.Close();
    }
}

fn start(bytes: &[u8], kind: &str, volume: f64) -> Result<MediaPlayer> {
    let player = MediaPlayer::new()?;
    player.SetVolume(volume)?;
    player.SetSource(&MediaSource::CreateFromStream(
        &in_memory(bytes)?,
        &HSTRING::from(kind),
    )?)?;
    player.Play()?;
    Ok(player)
}

/// The plain voice built into Windows, for when Jack's own voice files are missing.
pub fn system_voice(text: &str) -> Option<(Sound, Duration)> {
    let speak = || -> Result<Vec<u8>> {
        let stream = SpeechSynthesizer::new()?
            .SynthesizeTextToStreamAsync(&text.into())?
            .join()?;
        let size = stream.Size()? as u32;
        let reader = DataReader::CreateDataReader(&stream)?;
        reader.LoadAsync(size)?.join()?;
        let mut bytes = vec![0; size as usize];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    };
    let bytes = speak().ok()?;
    // About 22,050 samples a second of 2 bytes each.
    let length = Duration::from_secs_f32(bytes.len() as f32 / 44_100.0);
    Some((Sound::File(bytes, "audio/wav"), length))
}

fn in_memory(bytes: &[u8]) -> Result<IRandomAccessStream> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    stream.cast()
}

/// Wraps raw sound in a WAV header, which every player understands.
fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(b"\x02\0\x10\0data");
    out.extend(size.to_le_bytes());
    out.extend(
        samples
            .iter()
            .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()),
    );
    out
}
