//! Splits tokenized text into segments: spans to keep verbatim and spans
//! the lexicon can convert (with their ranked options).

use crate::lexicon::{Entry, Lexicon, MAX_KEY_WORDS};
use crate::rules::Rules;
use crate::tokenize::{Token, TokenKind};

/// A byte range of the input. Empty `options` means "copy verbatim".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub start: usize,
    pub end: usize,
    pub options: Vec<(String, u64)>,
}

/// Only pure Latin/digit words with at least one letter are Franco
/// candidates. Arabic, mixed-script and digit-only words are kept.
fn is_latin_word(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_alphabetic())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '\'')
}

fn options(entry: &Entry, prefix: &str) -> Vec<(String, u64)> {
    let base = u64::from(entry.frequency) * 1000;
    std::iter::once(&entry.arabic)
        .chain(entry.alternatives.iter())
        .enumerate()
        .map(|(i, a)| (format!("{prefix}{a}"), base / (i as u64 + 1)))
        .collect()
}

pub struct Decoder<'a> {
    pub lexicon: &'a Lexicon,
    pub rules: &'a Rules,
}

impl Decoder<'_> {
    /// Word scope: exactly one Latin word of at least two characters,
    /// optionally surrounded by punctuation. The keyboard must strip
    /// surrounding spaces before sending.
    pub fn decode_word(&self, text: &str, tokens: &[Token]) -> Vec<Segment> {
        let mut words = tokens.iter().filter(|t| t.kind != TokenKind::Punct);
        match (words.next(), words.next()) {
            (Some(t), None)
                if t.kind == TokenKind::Word && text[t.start..t.end].chars().count() >= 2 =>
            {
                self.decode(text, tokens, 1)
            }
            _ => keep_all(text),
        }
    }

    /// Phrase scope: greedy longest match over consecutive words.
    pub fn decode_phrase(&self, text: &str, tokens: &[Token]) -> Vec<Segment> {
        self.decode(text, tokens, MAX_KEY_WORDS + 1)
    }

    fn decode(&self, text: &str, tokens: &[Token], max_words: usize) -> Vec<Segment> {
        let mut segments = Vec::new();
        let mut keep_start = 0;
        let mut i = 0;
        while i < tokens.len() {
            if let Some((last, opts)) = self.match_at(text, tokens, i, max_words) {
                let (start, end) = (tokens[i].start, tokens[last].end);
                if keep_start < start {
                    segments.push(Segment {
                        start: keep_start,
                        end: start,
                        options: vec![],
                    });
                }
                segments.push(Segment {
                    start,
                    end,
                    options: opts,
                });
                keep_start = end;
                i = last + 1;
            } else {
                i += 1;
            }
        }
        if keep_start < text.len() {
            segments.push(Segment {
                start: keep_start,
                end: text.len(),
                options: vec![],
            });
        }
        segments
    }

    /// Tries to match a lexicon entry starting at token `i`. Returns the
    /// index of the last token consumed and the options.
    fn match_at(
        &self,
        text: &str,
        tokens: &[Token],
        i: usize,
        max_words: usize,
    ) -> Option<(usize, Vec<(String, u64)>)> {
        if !is_convertible(text, tokens, i) {
            return None;
        }

        // Consecutive convertible words separated only by horizontal
        // whitespace (a line break is never merged away).
        let mut idx = vec![i];
        let mut j = i + 1;
        while idx.len() < max_words
            && j + 1 < tokens.len()
            && tokens[j].kind == TokenKind::Space
            && !text[tokens[j].start..tokens[j].end].contains(['\n', '\r'])
            && is_convertible(text, tokens, j + 1)
        {
            idx.push(j + 1);
            j += 2;
        }
        let words: Vec<&str> = idx
            .iter()
            .map(|&k| &text[tokens[k].start..tokens[k].end])
            .collect();
        let run = self.rules.elongation_min_run;
        let article = self.rules.article_arabic.as_str();
        let starts_with_article = self.rules.is_article(&words[0].to_ascii_lowercase());

        for span in (1..=words.len()).rev() {
            if span <= MAX_KEY_WORDS {
                if let Some(e) = self.lexicon.lookup(&words[..span], run) {
                    return Some((idx[span - 1], options(e, "")));
                }
            }
            // `el gam3a` -> الجامعة. An entry that is already definite
            // (`el naharda` -> النهارده) absorbs the article. Pronouns and
            // particles (`el ana`) never take it.
            if span >= 2 && starts_with_article {
                if let Some(e) = self.lexicon.lookup(&words[1..span], run) {
                    if e.arabic.starts_with(article) {
                        return Some((idx[span - 1], options(e, "")));
                    }
                    if e.article {
                        return Some((idx[span - 1], options(e, article)));
                    }
                }
            }
        }

        // Attached article: `elgam3a` -> الجامعة
        let lower = words[0].to_ascii_lowercase();
        for prefix in &self.rules.article_attached {
            if let Some(rest) = lower.strip_prefix(prefix.as_str()) {
                if rest.chars().count() >= 2 {
                    if let Some(e) = self.lexicon.lookup(&[rest], run) {
                        if e.article && !e.arabic.starts_with(article) {
                            return Some((i, options(e, article)));
                        }
                    }
                }
            }
        }
        None
    }
}

/// Combining marks, joiners and variation selectors. A Latin word followed
/// by one (`fe\u{301}`, `la2\u{FE0F}\u{20E3}` keycap) is part of a larger
/// grapheme and must not be converted.
fn is_attaching_mark(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}'
        | '\u{200C}'..='\u{200D}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FE00}'..='\u{FE0F}')
}

/// Whether token `k` is a word that may be converted.
fn is_convertible(text: &str, tokens: &[Token], k: usize) -> bool {
    let t = tokens[k];
    let s = &text[t.start..t.end];
    if t.kind != TokenKind::Word || !is_latin_word(s) {
        return false;
    }
    // Short all-caps words without digits are acronyms or shouting English
    // (`LA`, `MESH`), not Franco. `3AYZ` and long words still convert.
    let letters = s.chars().filter(|c| c.is_ascii_alphabetic()).count();
    if (2..=4).contains(&letters)
        && !s.chars().any(|c| c.is_ascii_digit())
        && !s.chars().any(|c| c.is_ascii_lowercase())
    {
        return false;
    }
    let punct = |n: Option<usize>| {
        n.and_then(|n| tokens.get(n))
            .filter(|t| t.kind == TokenKind::Punct)
            .map(|t| &text[t.start..t.end])
    };
    let word_at = |n: Option<usize>| {
        n.and_then(|n| tokens.get(n))
            .is_some_and(|t| t.kind == TokenKind::Word)
    };
    let next = punct(Some(k + 1));
    if next.is_some_and(|p| p.starts_with(is_attaching_mark)) {
        return false;
    }
    // Hyphenated compounds (`Wi-Fi`, `sci-fi`) are English, not Franco.
    let prev = punct(k.checked_sub(1));
    let glued_before = prev == Some("-") && word_at(k.checked_sub(2));
    let glued_after = next == Some("-") && word_at(Some(k + 2));
    !(glued_before || glued_after)
}

fn keep_all(text: &str) -> Vec<Segment> {
    if text.is_empty() {
        vec![]
    } else {
        vec![Segment {
            start: 0,
            end: text.len(),
            options: vec![],
        }]
    }
}
