//! Detection of spans that must pass through conversion byte-for-byte:
//! URLs, emails, handles/hashtags, numbers/dates/times/currency and
//! code-like text. Emoji and punctuation are preserved by the tokenizer
//! (they never form word tokens).

/// Units allowed directly after a number, e.g. `10am`, `2nd`, `5k`, `50egp`.
/// Single letters other than `k` are excluded because Franco words such as
/// `3m` (عم) would otherwise be swallowed.
const NUMBER_UNITS: &[&str] = &[
    "am", "pm", "st", "nd", "rd", "th", "k", "hr", "hrs", "min", "mins", "sec", "kb", "mb", "gb",
    "tb", "kg", "km", "cm", "mm", "egp", "le", "usd", "eur",
];

const CODE_CHARS: &[char] = &['_', '/', '\\', '=', '{', '}', '<', '>', '|', '`', '~', '^'];

pub fn is_protected(s: &str) -> bool {
    !s.is_empty()
        && (is_url(s)
            || is_email(s)
            || is_handle(s)
            || is_numeric(s)
            || is_number_with_unit(s)
            || is_code_like(s))
}

fn is_url(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || lower.contains("://")
        || is_domain(s)
}

/// `host.tld` optionally followed by a path, query, fragment or port.
fn is_domain(s: &str) -> bool {
    let host = s.split(['/', '?', '#', ':']).next().unwrap_or("");
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    let labels_ok = labels
        .iter()
        .all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    let tld = labels[labels.len() - 1];
    labels_ok && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

/// Any `@` directly after a word character, so emails stay protected even
/// with odd suffixes (`x@mail.com😂`, `x@mail.comأنا`). Franco never uses
/// an inner `@`.
fn is_email(s: &str) -> bool {
    s.char_indices().any(|(i, c)| {
        c == '@'
            && s[..i]
                .chars()
                .next_back()
                .is_some_and(|p| p.is_alphanumeric())
    })
}

/// `@user` / `#tag`, including whatever follows in the same chunk
/// (`#ana-bas`, `@ana’s`).
fn is_handle(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('@') | Some('#'))
        && chars
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Numbers, phone numbers, dates, times and currency amounts: anything
/// with a digit and no Latin letter (`5:30`, `28/11/2026`, `+20100…`, `50$`).
fn is_numeric(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit()) && !s.chars().any(|c| c.is_ascii_alphabetic())
}

fn is_number_with_unit(s: &str) -> bool {
    let Some(split) = s.find(|c: char| c.is_ascii_alphabetic()) else {
        return false;
    };
    let (num, unit) = s.split_at(split);
    num.starts_with(|c: char| c.is_ascii_digit())
        && num.chars().all(|c| c.is_ascii_digit() || ".,:".contains(c))
        && NUMBER_UNITS.contains(&unit.to_ascii_lowercase().as_str())
}

fn is_code_like(s: &str) -> bool {
    if s.contains(CODE_CHARS) {
        return true;
    }
    let chars: Vec<char> = s.chars().collect();
    // Call syntax: `foo()`, `print(ana`.
    if chars
        .windows(2)
        .any(|w| w[0].is_ascii_alphanumeric() && w[1] == '(')
    {
        return true;
    }
    // camelCase / PascalCase-with-hump identifiers, e.g. getUser, iPhone.
    chars.iter().all(|c| c.is_ascii_alphanumeric())
        && chars
            .windows(2)
            .any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::is_protected;

    #[test]
    fn protects_urls_and_emails() {
        for s in [
            "https://example.com/a?b=1",
            "http://x.y",
            "www.example.com",
            "example.com",
            "ftp://files.example.org",
            "sara@example.com",
        ] {
            assert!(is_protected(s), "{s}");
        }
    }

    #[test]
    fn protects_handles_numbers_and_code() {
        for s in [
            "@sara",
            "#francox",
            "2026",
            "5:30",
            "28/11/2026",
            "+201001234567",
            "50$",
            "5.50",
            "10am",
            "2nd",
            "5k",
            "100egp",
            "git_push",
            "getUser",
            "a=b",
            "foo()",
            "print(ana",
            "#ana-bas",
            "@ana\u{2019}s",
            "ana@gmail.comأنا",
        ] {
            assert!(is_protected(s), "{s}");
        }
    }

    #[test]
    fn does_not_protect_franco_or_english_words() {
        for s in [
            "3ayz",
            "ana",
            "aroo7",
            "el7amdulillah",
            "deployment",
            "3m",
            "2ana",
            "5alas",
            "Ana",
            "e.g",
            "keda",
            "@",
            "#",
        ] {
            assert!(!is_protected(s), "{s}");
        }
    }
}
