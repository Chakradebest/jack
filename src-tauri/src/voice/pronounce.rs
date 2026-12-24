//! Turns written words into sounds for Kokoro. The voice library drops any word that
//! isn't in its list, without telling anyone, so Jack works out the missing ones here.

use std::collections::HashMap;

pub struct Pronouncer(HashMap<String, String>);

const LETTERS: [&str; 26] = [
    "ˈA",
    "bˈi",
    "sˈi",
    "dˈi",
    "ˈi",
    "ˈɛf",
    "ʤˈi",
    "ˈAʧ",
    "ˈI",
    "ʤˈA",
    "kˈA",
    "ˈɛl",
    "ˈɛm",
    "ˈɛn",
    "ˈO",
    "pˈi",
    "kjˈu",
    "ˈɑɹ",
    "ˈɛs",
    "tˈi",
    "jˈu",
    "vˈi",
    "dˈʌbᵊlju",
    "ˈɛks",
    "wˈI",
    "zˈi",
];
const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

impl Pronouncer {
    /// Each line of the list is a word followed by its sounds.
    pub fn new(list: &str) -> Self {
        let mut words = HashMap::new();
        for line in list.lines() {
            if let Some((word, sounds)) = line.split_once(' ') {
                words
                    .entry(word.to_lowercase())
                    .or_insert_with(|| sounds.replace(' ', ""));
            }
        }
        Self(words)
    }

    /// The sounds of a whole sentence, as the numbers Kokoro expects.
    pub fn sentence(&self, text: &str) -> Vec<i32> {
        let text = text
            .replace('’', "'")
            .replace('+', " ")
            .replace('&', " and ")
            .replace('%', " percent");
        let mut out = String::new();
        let mut word = String::new();
        for c in text.chars().chain([' ']) {
            // An apostrophe belongs to a word only between letters: "that's", not 'Media'.
            if c.is_alphanumeric() || c == '\'' && !word.is_empty() {
                word.push(c);
                continue;
            }
            let said = word.trim_matches('\'');
            if !said.is_empty() {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out += &self.word(said);
            }
            word.clear();
            if ",.!?;:".contains(c) && out.chars().last().is_some_and(char::is_alphabetic) {
                out.push(c);
            }
        }
        out.trim().chars().map(|c| c as i32).collect()
    }

    fn word(&self, word: &str) -> String {
        if let Ok(n) = word.parse::<u32>() {
            return self.number(n, word);
        }
        // "TimelineFX" and "B2": take the parts one by one.
        let parts = split_parts(word);
        if parts.len() > 1 && !self.0.contains_key(&word.to_lowercase()) {
            return parts
                .iter()
                .map(|p| self.word(p))
                .collect::<Vec<_>>()
                .join(" ");
        }
        let lower = word.to_lowercase();
        let short =
            word.len() <= 4 && word.len() > 1 && word.chars().all(|c| c.is_ascii_uppercase());
        if short && !self.0.contains_key(&lower) {
            return spell(&lower);
        }
        self.known(&lower, 0).unwrap_or_else(|| spell(&lower))
    }

    /// The list, then contractions, endings, beginnings and joined words.
    fn known(&self, word: &str, depth: u8) -> Option<String> {
        if let Some(sounds) = self.0.get(word) {
            return Some(sounds.clone());
        }
        if depth > 2 || word.chars().count() < 3 {
            return None;
        }
        if word == "ctrl" {
            return self.known("control", depth + 1);
        }
        let with = |stem: &str, end: &str| self.known(stem, depth + 1).map(|s| s + end);
        for (end, sound) in [
            ("n't", "ᵊnt"),
            ("'re", "əɹ"),
            ("'ve", "v"),
            ("'ll", "ᵊl"),
            ("'d", "d"),
        ] {
            if let Some(found) = word.strip_suffix(end).and_then(|stem| with(stem, sound)) {
                return Some(found);
            }
        }
        let stems = |end: &str| {
            let stem = word.strip_suffix(end)?;
            let doubled = stem.chars().rev().take(2).collect::<Vec<_>>();
            let single = (doubled.len() == 2 && doubled[0] == doubled[1])
                .then(|| stem[..stem.len() - doubled[0].len_utf8()].to_string());
            // "saving" comes from "save", "planned" from "plan".
            [Some(stem.to_string()), Some(format!("{stem}e")), single]
                .into_iter()
                .flatten()
                .find_map(|s| self.known(&s, depth + 1))
        };
        if let Some(s) = stems("ed") {
            let last = s.chars().last()?;
            let end = if "td".contains(last) {
                "ᵻd"
            } else if quiet(last) {
                "t"
            } else {
                "d"
            };
            return Some(s + end);
        }
        for (end, sound) in [("ing", "ɪŋ"), ("er", "əɹ"), ("est", "ᵻst"), ("ly", "li")] {
            if let Some(s) = stems(end) {
                return Some(s + sound);
            }
        }
        for end in ["'s", "es", "s"] {
            if let Some(s) = word
                .strip_suffix(end)
                .and_then(|stem| self.known(stem, depth + 1))
            {
                let last = s.chars().last()?;
                let sound = if "szʃʒʧʤ".contains(last) {
                    "ᵻz"
                } else if quiet(last) {
                    "s"
                } else {
                    "z"
                };
                return Some(s + sound);
            }
        }
        for (start, sound) in [
            ("un", "ˌʌn"),
            ("re", "ɹˌi"),
            ("pre", "pɹˌi"),
            ("sub", "sˌʌb"),
            ("multi", "mˌʌlti"),
        ] {
            if let Some(s) = word.strip_prefix(start).and_then(|rest| self.0.get(rest)) {
                return Some(sound.to_string() + s);
            }
        }
        // "keyframe" is "key" and "frame". Longest first part wins.
        (3..word.len().saturating_sub(2))
            .rev()
            .filter(|i| word.is_char_boundary(*i))
            .find_map(|i| Some(self.0.get(&word[..i])?.clone() + self.0.get(&word[i..])?))
    }

    fn number(&self, n: u32, written: &str) -> String {
        let say = |w: &str| self.0.get(w).cloned().unwrap_or_default();
        match n {
            0..=19 if written.len() <= 2 => say(ONES[n as usize]),
            20..=99 if n % 10 == 0 => say(TENS[n as usize / 10]),
            20..=99 => say(TENS[n as usize / 10]) + " " + &say(ONES[n as usize % 10]),
            // "1080" is easier to follow one figure at a time.
            _ => {
                let figures = written.bytes().map(|b| say(ONES[(b - b'0') as usize]));
                figures.collect::<Vec<_>>().join(" ")
            }
        }
    }
}

/// Sounds made without the voice, which decide between "-s" and "-z", "-t" and "-d".
fn quiet(sound: char) -> bool {
    "ptkfθsʃʧ".contains(sound)
}

fn spell(word: &str) -> String {
    let names = word
        .bytes()
        .filter(u8::is_ascii_lowercase)
        .map(|b| LETTERS[(b - b'a') as usize]);
    names.collect::<Vec<_>>().join(" ")
}

/// Splits where a small letter meets a capital, and where letters meet figures.
fn split_parts(word: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut before) = (0, None::<char>);
    for (i, c) in word.char_indices() {
        let breaks = before.is_some_and(|b| {
            b.is_lowercase() && c.is_uppercase()
                || b != '\'' && c != '\'' && b.is_numeric() != c.is_numeric()
        });
        if breaks {
            parts.push(&word[start..i]);
            start = i;
        }
        before = Some(c);
    }
    parts.push(&word[start..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(text: &str) -> String {
        let list = "that ðˈæt\nunpack ˌʌnpˈæk\nkey kˈi\nframe fɹˈAm\ntwo tˈu\none wˈʌn\nzero zˈɪɹO\neight ˈAt\n\
                    save sˈAv\nplan plˈæn\ntitle tˈItᵊl\nmute mjˈut\ncontrol kəntɹˈOl\nclick klˈɪk\nadd ˈæd\ntwenty twˈɛnti";
        Pronouncer::new(list)
            .sentence(text)
            .iter()
            .map(|c| char::from_u32(*c as u32).unwrap())
            .collect()
    }

    #[test]
    fn missing_words_are_worked_out() {
        assert_eq!(say("That's"), "ðˈæts");
        assert_eq!(say("unpacked"), "ˌʌnpˈækt");
        assert_eq!(say("added"), "ˈædᵻd");
        assert_eq!(say("keyframes"), "kˈifɹˈAmz");
        assert_eq!(say("Saving, planned."), "sˈAvɪŋ, plˈænd.");
        assert_eq!(say("unmute"), "ˌʌnmjˈut");
    }

    #[test]
    fn names_numbers_and_quotes_are_spoken() {
        assert_eq!(say("Click 'Title'!"), "klˈɪk tˈItᵊl!");
        assert_eq!(say("PNG"), "pˈi ˈɛn ʤˈi");
        assert_eq!(say("22"), "twˈɛnti tˈu");
        assert_eq!(say("1080"), "wˈʌn zˈɪɹO ˈAt zˈɪɹO");
        assert_eq!(say("Ctrl+B"), "kəntɹˈOl bˈi");
    }

    #[test]
    fn nothing_is_ever_left_out() {
        for word in ["Xqzv", "LUT", "zzyzx", "b2B"] {
            assert!(!say(word).is_empty(), "{word}");
        }
        assert_eq!(say(""), "");
        assert_eq!(say("..."), "");
        say("naïve 日本 '' ''' 99999999999999999999");
    }
}
