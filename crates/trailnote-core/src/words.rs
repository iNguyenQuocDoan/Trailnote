//! How a word of a search query is looked for in a note.

use unicode_normalization::{UnicodeNormalization, is_nfc};

/// In lower case, with each letter and its marks stored as one character.
pub(crate) fn normalized(text: &str) -> String {
    let lower = text.to_lowercase();
    if is_nfc(&lower) { lower } else { lower.nfc().collect() }
}

/// Text prepared for searching: in lower case, with and without Vietnamese marks.
pub(crate) struct Text {
    lower: String,
    plain: String,
}

impl Text {
    pub fn new(text: &str) -> Self {
        let lower = normalized(text);
        let plain = without_marks(&lower);
        Self { lower, plain }
    }

    /// Whether it has a [`normalized`] word. One typed without marks also finds the words that have them: `bo nho` finds `bộ nhớ`.
    pub fn has(&self, word: &str) -> bool {
        let text = if without_marks(word) == word { &self.plain } else { &self.lower };
        // Up to three letters are in the middle of too many words: `ram` in `params`.
        let anywhere = word.chars().count() > 3 || !word.starts_with(is_latin);
        text.match_indices(word).any(|(at, _)| anywhere || !text[..at].ends_with(is_latin))
    }
}

/// Which of the words a text has.
pub(crate) fn found(text: &str, words: &[String]) -> Vec<bool> {
    let text = Text::new(text);
    words.iter().map(|w| text.has(w)).collect()
}

/// How many of the words a text has.
pub(crate) fn hits(text: &str, words: &[String]) -> usize {
    found(text, words).into_iter().filter(|found| *found).count()
}

/// Longest part of a line that a search shows, in characters. A line can be a whole log.
const SHOWN: usize = 300;

/// The line, or the part of a long one that has the most of the words.
pub(crate) fn excerpt(line: &str, words: &[String]) -> String {
    let chars: Vec<char> = line.chars().collect();
    let Some(last) = chars.len().checked_sub(SHOWN).filter(|last| *last > 0) else {
        return line.to_string();
    };
    let part = |at: usize| chars[at..at + SHOWN].iter().collect::<String>();
    // Each part shares half with the next, so a word cut in one is whole in the other.
    let at = (0..last)
        .step_by(SHOWN / 2)
        .chain([last])
        .min_by_key(|at| std::cmp::Reverse(hits(&part(*at), words)))
        .unwrap_or(0);
    let (before, after) = (if at > 0 { "…" } else { "" }, if at < last { "…" } else { "" });
    format!("{before}{}{after}", part(at))
}

/// A word of a query without the quotes, brackets and sentence marks around it. `.env` and `#12` stay.
pub(crate) fn bare_word(word: &str) -> &str {
    const AROUND: &str = "\"'`“”‘’«»()[]{}<>";
    let bare = word
        .trim_start_matches(|c| AROUND.contains(c))
        .trim_end_matches(|c| AROUND.contains(c) || ".,;:!?…".contains(c));
    if bare.is_empty() { word } else { bare }
}

/// Letters and digits of scripts that put spaces between words.
fn is_latin(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
}

fn without_marks(lower: &str) -> String {
    const LETTERS: &[(char, &str)] = &[
        ('a', "àáảãạăằắẳẵặâầấẩẫậ"),
        ('d', "đ"),
        ('e', "èéẻẽẹêềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọôồốổỗộơờớởỡợ"),
        ('u', "ùúủũụưừứửữự"),
        ('y', "ỳýỷỹỵ"),
    ];
    let base = |c: char| match c {
        _ if c.is_ascii() => c,
        _ => LETTERS.iter().find(|(_, marked)| marked.contains(c)).map_or(c, |(letter, _)| *letter),
    };
    // Marks can also be characters of their own, as in file names on macOS.
    lower.chars().filter(|c| !matches!(c, '\u{300}'..='\u{36f}')).map(base).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_can_be_left_out_but_are_respected_when_typed() {
        let text = Text::new("Hết BỘ NHỚ, đã đổi ổ đĩa");
        for word in ["bo", "nho", "bộ", "da", "đĩa", "o"] {
            assert!(text.has(word), "{word}");
        }
        for word in ["bố", "nhỏ", "dĩa"] {
            assert!(!text.has(word), "{word}");
        }
        assert!(Text::new("bo\u{323}\u{302} nho\u{31b}\u{301}").has("nho"));
    }

    #[test]
    fn marks_match_however_they_are_stored() {
        // One character, letter and marks apart, and the mix some Vietnamese keyboards type.
        let forms = ["bộ", "bo\u{323}\u{302}", "bô\u{323}"];
        for text in forms {
            for word in forms {
                assert!(Text::new(text).has(&normalized(word)), "{word:?} in {text:?}");
            }
            assert!(!Text::new(text).has("bố"), "{text:?}");
        }
    }

    #[test]
    fn short_words_must_start_a_word() {
        let text = Text::new("Set params in the catalog, #403 and out-of-memory");
        for word in ["ram", "log", "ata", "03"] {
            assert!(!text.has(word), "{word}");
        }
        for word in ["par", "cat", "403", "#40", "of", "aram", "memo"] {
            assert!(text.has(word), "{word}");
        }
        assert!(Text::new("最新の歌詞とAPI").has("歌詞"));
        assert!(Text::new("最新の歌詞とAPI").has("api"));
    }
}
