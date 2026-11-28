//! Splits text into tokens that exactly tile the input (byte offsets), so
//! anything not converted can be copied back verbatim.

use crate::protected::is_protected;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Run of letters/digits (any script), possibly with inner apostrophes.
    Word,
    /// Run of whitespace.
    Space,
    /// Run of anything else: punctuation, symbols, emoji.
    Punct,
    /// URL, email, handle, number, code-like span. Never converted.
    Protected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

pub fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chunk_start: Option<usize> = None;
    let mut space_start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if let Some(s) = chunk_start.take() {
                tokenize_chunk(text, s, i, &mut tokens);
            }
            space_start.get_or_insert(i);
        } else {
            if let Some(s) = space_start.take() {
                tokens.push(Token {
                    kind: TokenKind::Space,
                    start: s,
                    end: i,
                });
            }
            chunk_start.get_or_insert(i);
        }
    }
    if let Some(s) = chunk_start {
        tokenize_chunk(text, s, text.len(), &mut tokens);
    }
    if let Some(s) = space_start {
        tokens.push(Token {
            kind: TokenKind::Space,
            start: s,
            end: text.len(),
        });
    }
    tokens
}

fn is_lead_punct(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '"' | '\'' | '«' | '“')
}

fn is_trail_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ','
            | '!'
            | '?'
            | ';'
            | ':'
            | ')'
            | ']'
            | '}'
            | '"'
            | '\''
            | '»'
            | '”'
            | '،'
            | '؟'
            | '…'
    )
}

/// Loose edges: anything that is not alphanumeric (emoji, `-`, `’`, `*`,
/// Arabic punctuation...), except a leading `@`/`#` sigil.
fn is_loose_lead(c: char) -> bool {
    !c.is_alphanumeric() && c != '@' && c != '#'
}

fn is_loose_trail(c: char) -> bool {
    !c.is_alphanumeric()
}

type EdgeFn = fn(char) -> bool;

/// Tokenizes one whitespace-free chunk. If the chunk's core is protected,
/// it becomes a single Protected token. The core is found first by trimming
/// ordinary sentence punctuation (`(x.com).`), then by trimming any
/// non-alphanumeric edge (`#tag😂`, `😂x.com`).
fn tokenize_chunk(text: &str, start: usize, end: usize, tokens: &mut Vec<Token>) {
    let chunk = &text[start..end];
    let edges: [(EdgeFn, EdgeFn); 2] = [
        (is_lead_punct, is_trail_punct),
        (is_loose_lead, is_loose_trail),
    ];
    for (lead_fn, trail_fn) in edges {
        let lead = chunk.len() - chunk.trim_start_matches(lead_fn).len();
        let trail = chunk.len() - chunk.trim_end_matches(trail_fn).len();
        if lead + trail < chunk.len() && is_protected(&chunk[lead..chunk.len() - trail]) {
            split_words(text, start, start + lead, tokens);
            tokens.push(Token {
                kind: TokenKind::Protected,
                start: start + lead,
                end: end - trail,
            });
            split_words(text, end - trail, end, tokens);
            return;
        }
    }
    split_words(text, start, end, tokens);
}

fn is_word_char(c: char) -> bool {
    // Arabic diacritics are combining marks, not alphanumeric; keep them
    // attached to their word.
    c.is_alphanumeric() || matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}')
}

fn split_words(text: &str, start: usize, end: usize, tokens: &mut Vec<Token>) {
    let s = &text[start..end];
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut cur: Option<(TokenKind, usize)> = None;
    for (idx, &(off, c)) in chars.iter().enumerate() {
        let inner_apostrophe = c == '\''
            && matches!(cur, Some((TokenKind::Word, _)))
            && chars.get(idx + 1).is_some_and(|&(_, n)| is_word_char(n));
        let kind = if is_word_char(c) || inner_apostrophe {
            TokenKind::Word
        } else {
            TokenKind::Punct
        };
        match cur {
            Some((k, _)) if k == kind => {}
            Some((k, s0)) => {
                tokens.push(Token {
                    kind: k,
                    start: start + s0,
                    end: start + off,
                });
                cur = Some((kind, off));
            }
            None => cur = Some((kind, off)),
        }
    }
    if let Some((k, s0)) = cur {
        tokens.push(Token {
            kind: k,
            start: start + s0,
            end,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn kinds(text: &str) -> Vec<(TokenKind, &str)> {
        tokenize(text)
            .into_iter()
            .map(|t| (t.kind, &text[t.start..t.end]))
            .collect()
    }

    fn assert_tiles(text: &str) {
        let toks = tokenize(text);
        let mut pos = 0;
        for t in &toks {
            assert_eq!(t.start, pos);
            assert!(t.end > t.start);
            pos = t.end;
        }
        assert_eq!(pos, text.len());
    }

    #[test]
    fn words_spaces_punct() {
        assert_eq!(
            kinds("ana  3ayz, aroo7!"),
            vec![
                (Word, "ana"),
                (Space, "  "),
                (Word, "3ayz"),
                (Punct, ","),
                (Space, " "),
                (Word, "aroo7"),
                (Punct, "!"),
            ]
        );
    }

    #[test]
    fn protected_with_trailing_punct() {
        assert_eq!(
            kinds("bas www.example.com."),
            vec![
                (Word, "bas"),
                (Space, " "),
                (Protected, "www.example.com"),
                (Punct, ".")
            ]
        );
        assert_eq!(
            kinds("(sara@example.com)"),
            vec![(Punct, "("), (Protected, "sara@example.com"), (Punct, ")")]
        );
    }

    #[test]
    fn emoji_and_arabic() {
        assert_eq!(
            kinds("أنا 😂!!"),
            vec![(Word, "أنا"), (Space, " "), (Punct, "😂!!")]
        );
        assert_eq!(kinds("مَعَ"), vec![(Word, "مَعَ")]);
    }

    #[test]
    fn inner_apostrophe_stays_in_word() {
        assert_eq!(kinds("a'mel'"), vec![(Word, "a'mel"), (Punct, "'")]);
    }

    #[test]
    fn tokens_tile_input() {
        for t in [
            "",
            " ",
            "ana 3ayz aroo7 el gam3a",
            "  hab3atlak https://example.com/a?b=1 bokra 😂  ",
            "👨‍👩‍👧 ok... 5:30 #tag @user",
            "أنا 3ayz",
        ] {
            assert_tiles(t);
        }
    }
}
