//! How a word of a search query is looked for in a note.

/// Text prepared for searching: in lower case, with and without Vietnamese marks.
pub(crate) struct Text {
    lower: String,
    plain: String,
}

impl Text {
    pub fn new(text: &str) -> Self {
        let lower = text.to_lowercase();
        let plain = without_marks(&lower);
        Self { lower, plain }
    }

    /// A word typed without marks also finds the words that have them: `bo nho` finds `bộ nhớ`.
    pub fn has(&self, word: &str) -> bool {
        let text = if without_marks(word) == word { &self.plain } else { &self.lower };
        // Up to three letters are in the middle of too many words: `ram` in `params`.
        let anywhere = word.chars().count() > 3 || !word.starts_with(is_latin);
        text.match_indices(word).any(|(at, _)| anywhere || !text[..at].ends_with(is_latin))
    }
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
