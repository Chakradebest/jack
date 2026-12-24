//! The wake word detector knows only pieces of words, such as "▁JA" and "CK". This finds the
//! right pieces for any name, with the detector's own list of pieces and how common they are.

use std::collections::HashMap;
use std::path::Path;

pub struct Pieces(HashMap<String, f32>);

impl Pieces {
    /// Reads `bpe.model`. Each entry holds the piece as text and its score as a number.
    pub fn read(file: &Path) -> Option<Self> {
        let bytes = std::fs::read(file).ok()?;
        let mut pieces = HashMap::new();
        let mut rest = bytes.as_slice();
        while let Some((1, entry, after)) = field(rest) {
            rest = after;
            if let Some((1, text, more)) = field(entry) {
                let score = more
                    .strip_prefix(&[0x15])
                    .and_then(|n| n.first_chunk::<4>());
                if let (Ok(text), Some(score)) = (std::str::from_utf8(text), score) {
                    pieces.insert(text.to_string(), f32::from_le_bytes(*score));
                }
            }
        }
        (!pieces.is_empty()).then_some(Self(pieces))
    }

    /// "HEY JACK" becomes "▁HE Y ▁JA CK": the split with the best total score.
    pub fn spell(&self, words: &str) -> Option<String> {
        let letters: Vec<char> = format!(" {}", words.to_uppercase())
            .replace(' ', "▁")
            .chars()
            .collect();
        // For every length: the best score so far, and where its last piece began.
        let mut best: Vec<Option<(f32, usize)>> = vec![None; letters.len() + 1];
        best[0] = Some((0.0, 0));
        for end in 1..=letters.len() {
            for start in end.saturating_sub(12)..end {
                let piece: String = letters[start..end].iter().collect();
                if let (Some((before, _)), Some(score)) = (best[start], self.0.get(&piece)) {
                    if best[end].is_none_or(|(b, _)| before + score > b) {
                        best[end] = Some((before + score, start));
                    }
                }
            }
        }
        let mut pieces = Vec::new();
        let mut end = letters.len();
        while end > 0 {
            let start = best[end]?.1;
            pieces.push(letters[start..end].iter().collect::<String>());
            end = start;
        }
        pieces.reverse();
        Some(pieces.join(" "))
    }
}

/// One length-marked field of the file: its number, its content, and what follows.
fn field(bytes: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (tag, mut rest) = bytes.split_first()?;
    if tag & 7 != 2 {
        return None;
    }
    let (mut length, mut shift) = (0usize, 0);
    loop {
        let (byte, more) = rest.split_first()?;
        rest = more;
        length |= ((byte & 127) as usize) << shift;
        shift += 7;
        if byte & 128 == 0 {
            break;
        }
    }
    (length <= rest.len()).then(|| (tag >> 3, &rest[..length], &rest[length..]))
}

/// How many letters must change to turn one word into the other.
pub fn difference(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = changed.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_spelled_as_the_detector_expects() {
        let Some(folder) = crate::voice::model("sherpa-onnx-kws") else {
            return;
        };
        let pieces = Pieces::read(&folder.join("bpe.model")).unwrap();
        assert_eq!(pieces.spell("Hey Jack").as_deref(), Some("▁HE Y ▁JA CK"));
        for name in ["Nova", "Zephyr", "Computer", "Friday", "Aurora"] {
            let spelled = pieces.spell(name).unwrap();
            assert_eq!(
                spelled.replace(' ', "").trim_start_matches('▁'),
                name.to_uppercase()
            );
        }
        assert_eq!(pieces.spell("日本"), None);
    }

    #[test]
    fn near_misses_are_measured() {
        assert_eq!(
            (
                difference("nova", "nova"),
                difference("nover", "nova"),
                difference("jack", "stop")
            ),
            (0, 2, 4)
        );
    }
}
