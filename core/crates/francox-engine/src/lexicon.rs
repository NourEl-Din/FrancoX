//! Versioned Egyptian lexicon (data/lexicon/ar-EG.json).

use std::collections::HashMap;

use serde::Deserialize;

use crate::types::{DataError, TARGET_LOCALE};

/// Longest Franco key, in words. Also bounds phrase matching.
pub const MAX_KEY_WORDS: usize = 4;
const MAX_ALTERNATIVES: usize = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LexiconFile {
    version: String,
    locale: String,
    entries: Vec<EntryFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryFile {
    canonical_franco: String,
    #[serde(default)]
    variants: Vec<String>,
    canonical_arabic: String,
    #[serde(default)]
    alternatives: Vec<String>,
    frequency: u32,
    /// Whether the definite article may attach (`el gam3a` -> الجامعة).
    /// Only nouns/adjectives; pronouns and particles must stay false.
    #[serde(default)]
    article: bool,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub arabic: String,
    pub alternatives: Vec<String>,
    pub frequency: u32,
    pub article: bool,
}

#[derive(Debug, Clone)]
pub struct Lexicon {
    pub version: String,
    entries: Vec<Entry>,
    /// Lowercase Franco key (words joined by one space) -> entry index.
    index: HashMap<String, usize>,
}

fn is_arabic_letter(c: char) -> bool {
    matches!(c, '\u{0621}'..='\u{064A}' | '\u{0671}'..='\u{06D3}')
}

fn valid_franco_key(key: &str) -> bool {
    let words: Vec<&str> = key.split(' ').collect();
    words.len() <= MAX_KEY_WORDS
        && words.iter().all(|w| {
            !w.is_empty()
                && w.chars().any(|c| c.is_ascii_lowercase())
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '\'')
        })
}

fn valid_arabic(s: &str) -> bool {
    s.trim() == s
        && s.chars().any(is_arabic_letter)
        && !s.chars().any(|c| c.is_ascii_alphanumeric())
}

impl Lexicon {
    pub fn from_json(json: &str) -> Result<Self, DataError> {
        let f: LexiconFile =
            serde_json::from_str(json).map_err(|e| DataError(format!("lexicon: {e}")))?;
        if f.version.trim().is_empty() {
            return Err(DataError("lexicon: empty version".into()));
        }
        if f.locale != TARGET_LOCALE {
            return Err(DataError(format!(
                "lexicon: unsupported locale {}",
                f.locale
            )));
        }
        let mut entries = Vec::with_capacity(f.entries.len());
        let mut index = HashMap::new();
        for e in f.entries {
            let id = &e.canonical_franco;
            if e.frequency == 0 {
                return Err(DataError(format!("lexicon: {id}: frequency must be > 0")));
            }
            if !valid_arabic(&e.canonical_arabic) || !e.alternatives.iter().all(|a| valid_arabic(a))
            {
                return Err(DataError(format!("lexicon: {id}: invalid Arabic output")));
            }
            if e.alternatives.len() > MAX_ALTERNATIVES {
                return Err(DataError(format!("lexicon: {id}: too many alternatives")));
            }
            for (i, a) in e.alternatives.iter().enumerate() {
                if *a == e.canonical_arabic || e.alternatives[..i].contains(a) {
                    return Err(DataError(format!("lexicon: {id}: duplicate alternative")));
                }
            }
            let idx = entries.len();
            for key in std::iter::once(&e.canonical_franco).chain(e.variants.iter()) {
                if !valid_franco_key(key) {
                    return Err(DataError(format!("lexicon: invalid Franco key {key:?}")));
                }
                if index.insert(key.clone(), idx).is_some() {
                    return Err(DataError(format!("lexicon: duplicate Franco key {key:?}")));
                }
            }
            entries.push(Entry {
                arabic: e.canonical_arabic,
                alternatives: e.alternatives,
                frequency: e.frequency,
                article: e.article,
            });
        }
        Ok(Self {
            version: f.version,
            entries,
            index,
        })
    }

    /// Looks up a sequence of Latin words, case-insensitively. Falls back to
    /// collapsing elongated letters (`3ayzzz`) if the exact form is absent.
    /// Collapsing never reduces a word to one character (`www` is not `w`).
    pub fn lookup(&self, words: &[&str], elongation_min_run: usize) -> Option<&Entry> {
        let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
        let exact = lower.join(" ");
        if let Some(&i) = self.index.get(&exact) {
            return Some(&self.entries[i]);
        }
        for keep in [2, 1] {
            let collapsed: Vec<String> = lower
                .iter()
                .map(|w| collapse_runs(w, elongation_min_run, keep))
                .collect();
            if collapsed
                .iter()
                .zip(&lower)
                .any(|(c, orig)| c != orig && c.chars().count() < 2)
            {
                continue;
            }
            let key = collapsed.join(" ");
            if key != exact {
                if let Some(&i) = self.index.get(&key) {
                    return Some(&self.entries[i]);
                }
            }
        }
        None
    }
}

/// Replaces every run of at least `min_run` identical chars with `keep` copies.
fn collapse_runs(s: &str, min_run: usize, keep: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        let mut j = i;
        while j < chars.len() && chars[j] == chars[i] {
            j += 1;
        }
        let n = if j - i >= min_run { keep } else { j - i };
        out.extend(std::iter::repeat_n(chars[i], n));
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(entries: &str) -> Result<Lexicon, DataError> {
        Lexicon::from_json(&format!(
            r#"{{"version":"t","locale":"ar-EG","entries":[{entries}]}}"#
        ))
    }

    #[test]
    fn lookup_is_case_insensitive_with_variants_and_elongation() {
        let l = lex(r#"{"canonical_franco":"3ayz","variants":["3aiz"],"canonical_arabic":"عايز","frequency":10},
                       {"canonical_franco":"3amel eh","canonical_arabic":"عامل إيه","frequency":5}"#)
        .unwrap();
        for w in ["3ayz", "3AYZ", "3aiz", "3ayzzzz"] {
            assert_eq!(l.lookup(&[w], 3).unwrap().arabic, "عايز", "{w}");
        }
        assert_eq!(l.lookup(&["3amel", "Eh"], 3).unwrap().arabic, "عامل إيه");
        assert!(l.lookup(&["3agl"], 3).is_none());
    }

    #[test]
    fn rejects_invalid_data() {
        let dup = r#"{"canonical_franco":"ana","canonical_arabic":"أنا","frequency":1},
                     {"canonical_franco":"x2","variants":["ana"],"canonical_arabic":"أنا","frequency":1}"#;
        assert!(lex(dup).is_err());
        assert!(
            lex(r#"{"canonical_franco":"Ana","canonical_arabic":"أنا","frequency":1}"#).is_err()
        );
        assert!(
            lex(r#"{"canonical_franco":"ana","canonical_arabic":"ana","frequency":1}"#).is_err()
        );
        assert!(
            lex(r#"{"canonical_franco":"ana","canonical_arabic":"أنا","frequency":0}"#).is_err()
        );
        assert!(lex(r#"{"canonical_franco":"ana","canonical_arabic":"أنا","alternatives":["أنا"],"frequency":1}"#).is_err());
        assert!(
            lex(r#"{"canonical_franco":"a b c d e","canonical_arabic":"أنا","frequency":1}"#)
                .is_err()
        );
    }

    #[test]
    fn collapse() {
        assert_eq!(collapse_runs("3ayzzzz", 3, 1), "3ayz");
        assert_eq!(collapse_runs("kwayyyyes", 3, 2), "kwayyes");
        assert_eq!(collapse_runs("aroo7", 3, 1), "aroo7");
    }
}
