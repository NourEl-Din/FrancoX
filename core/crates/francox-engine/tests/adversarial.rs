//! Adversarial and edge-case probes for the FrancoX engine.
//!
//! Tests that check a genuine invariant assert. Questionable behaviour is
//! printed as a report (run with `-- --nocapture` to see it).

use std::time::{Duration, Instant};

use francox_engine::{
    Candidate, Engine, EngineError, Request, Response, Scope, Status, MAX_CANDIDATES,
};

// ---------------------------------------------------------------------------
// helpers

fn engine() -> Engine {
    Engine::new().expect("shipped data must load")
}

fn conv(e: &Engine, text: &str, scope: Scope) -> Response {
    e.convert(&Request::new(1, text, scope))
}

fn texts(r: &Response) -> Vec<String> {
    r.candidates.iter().map(|c| c.text.clone()).collect()
}

fn top(e: &Engine, text: &str, scope: Scope) -> Option<String> {
    conv(e, text, scope)
        .candidates
        .first()
        .map(|c| c.text.clone())
}

fn is_arabic_block(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}')
}

/// Everything that is not a Latin word char, whitespace or Arabic. The
/// engine converts Latin words into Arabic and may normalise whitespace
/// inside a converted span, but must never add or drop anything else
/// (punctuation, emoji, symbols, marks, controls).
fn skeleton(s: &str) -> String {
    s.chars()
        .filter(|&c| {
            !(c.is_ascii_alphanumeric() || c == '\'' || c.is_whitespace() || is_arabic_block(c))
        })
        .collect()
}

/// Structural invariants that must hold for every response.
fn check_structure(input: &str, scope: Scope, r: &Response) -> Result<(), String> {
    let t = texts(r);
    if r.candidates.len() > MAX_CANDIDATES {
        return Err(format!("more than {MAX_CANDIDATES} candidates: {t:?}"));
    }
    for (i, c) in r.candidates.iter().enumerate() {
        if c.rank != i + 1 {
            return Err(format!("ranks not 1..n: {:?}", r.candidates));
        }
    }
    for i in 0..t.len() {
        if t[..i].contains(&t[i]) {
            return Err(format!("duplicate candidate {:?}", t[i]));
        }
        if t[i] == input {
            return Err("candidate equals input".into());
        }
    }
    match r.status {
        Status::Ok if t.is_empty() => return Err("Ok without candidates".into()),
        Status::NoConversion | Status::Error(_) if !t.is_empty() => {
            return Err(format!("{:?} with candidates", r.status))
        }
        _ => {}
    }
    for w in r.candidates.windows(2) {
        if w[0].score < w[1].score {
            return Err(format!(
                "candidates not ordered by score: {:?}",
                r.candidates
            ));
        }
    }
    let sk = skeleton(input);
    for c in &t {
        if skeleton(c) != sk {
            return Err(format!(
                "{scope:?}: non-word chars changed: input skeleton {:?}, candidate skeleton {:?}",
                sk,
                skeleton(c)
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// deterministic generator (LCG, no deps)

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

const LEXICON_WORDS: &[&str] = &[
    "ana",
    "3ayz",
    "3aiz",
    "enta",
    "mesh",
    "msh",
    "fein",
    "eh",
    "bokra",
    "aroo7",
    "el",
    "gam3a",
    "elgam3a",
    "in",
    "sha2",
    "allah",
    "w",
    "la2",
    "la",
    "yalla",
    "keda",
    "bas",
    "7abibi",
    "3ayzzzz",
    "aywaaaa",
    "ANA",
    "Mesh",
    "hab3atlak",
    "el7amdulillah",
    "fe",
    "gay",
    "mama",
];
const URLS: &[&str] = &[
    "https://ana.com/3ayz?bas=1",
    "www.mesh.org/keda",
    "http://x.co/ana_bas",
    "bas.com",
    "ftp://keda.net/a",
    "https://example.com/(ana)",
    "https://ar.wikipedia.org/wiki/مصر",
];
const EMAILS: &[&str] = &["ana@mail.co", "mesh.keda@gmail.com", "3ayz+bas@yahoo.com"];
const HANDLES: &[&str] = &["@ana", "#yalla", "@mesh_fahm", "#bas2026", "@keda.bas"];
const OTHER_PROTECTED: &[&str] = &[
    "+20",
    "100",
    "28/11",
    "5:30pm",
    "50.5$",
    "2026",
    "getAna",
    "snake_case",
    "notes.txt",
];
const EMOJI: &[&str] = &["😂", "👍🏽", "👨‍👩‍👧", "🏳️‍🌈", "❤️", "🇪🇬", "👩🏾‍💻", "#️⃣", "🙏🏻"];
const ARABIC: &[&str] = &["أنا", "عايز", "مَعَ", "الجامعة", "إن شاء الله", "؟", "،"];
const CHAR_POOL: &[char] = &[
    'a',
    'b',
    'e',
    'h',
    'k',
    'l',
    'm',
    's',
    'w',
    'y',
    'z',
    'A',
    'E',
    'M',
    'Z',
    '2',
    '3',
    '5',
    '6',
    '7',
    '8',
    '9',
    'ع',
    'ا',
    'ي',
    ' ',
    ' ',
    '.',
    ',',
    '!',
    '?',
    '\'',
    '"',
    '(',
    ')',
    '-',
    ':',
    '/',
    '\u{0301}',
    '\u{064E}',
    '\u{200F}',
    '\u{200E}',
    '\u{00A0}',
    '\t',
    '\n',
    '\u{200D}',
    '😂',
    '\u{FE0F}',
    '\u{1F3FD}',
];
const SEPS: &[&str] = &[" ", " ", " ", "", "", "\n", "\t", "\u{a0}", ", ", "  "];
const WS: &[&str] = &[" ", "\n", "\t", "\u{a0}", "  "];

struct Generated {
    text: String,
    must_survive: Vec<&'static str>,
}

fn generate(rng: &mut Lcg) -> Generated {
    let mut text = String::new();
    let mut must = Vec::new();
    let pieces = 1 + rng.below(8);
    for p in 0..pieces {
        let kind = rng.below(10);
        let protected = matches!(kind, 4..=6);
        // Protected spans always get whitespace around them; adjacency is
        // probed separately in `protected_spans_adjacent_to_non_space`.
        if p > 0 {
            text.push_str(if protected {
                rng.pick(WS)
            } else {
                rng.pick(SEPS)
            });
        }
        match kind {
            0..=2 => text.push_str(rng.pick(LEXICON_WORDS)),
            3 => {
                for _ in 0..1 + rng.below(6) {
                    text.push(*rng.pick(CHAR_POOL));
                }
            }
            4 => {
                let u = *rng.pick(URLS);
                text.push_str(u);
                must.push(u);
            }
            5 => {
                let pool = if rng.below(2) == 0 { EMAILS } else { HANDLES };
                let u = *rng.pick(pool);
                text.push_str(u);
                must.push(u);
            }
            6 => {
                let u = *rng.pick(OTHER_PROTECTED);
                text.push_str(u);
                must.push(u);
            }
            7 => {
                let u = *rng.pick(EMOJI);
                text.push_str(u);
                must.push(u);
            }
            _ => {
                let u = *rng.pick(ARABIC);
                text.push_str(u);
                must.push(u);
            }
        }
        if protected {
            text.push_str(rng.pick(WS));
        }
    }
    Generated {
        text,
        must_survive: must,
    }
}

// ---------------------------------------------------------------------------
// 1. invariants over many inputs

#[test]
fn random_inputs_hold_invariants() {
    let e = engine();
    let e2 = engine();
    let mut rng = Lcg(0x5EED_F2A9_C0DE);
    let mut failures = Vec::new();
    let mut ok_count = 0;
    for _ in 0..6000 {
        let g = generate(&mut rng);
        for scope in [Scope::Word, Scope::Phrase] {
            let r = conv(&e, &g.text, scope);
            if r.status == Status::Ok {
                ok_count += 1;
            }
            if let Err(m) = check_structure(&g.text, scope, &r) {
                failures.push(format!("{:?} {scope:?}: {m}", g.text));
            }
            if r != conv(&e, &g.text, scope) || r != conv(&e2, &g.text, scope) {
                failures.push(format!("{:?} {scope:?}: nondeterministic", g.text));
            }
            for c in &r.candidates {
                for m in &g.must_survive {
                    if !c.text.contains(m) {
                        failures.push(format!(
                            "{:?} {scope:?}: {m:?} not preserved in {:?}",
                            g.text, c.text
                        ));
                    }
                }
            }
        }
    }
    println!(
        "random: {ok_count} Ok responses, {} failures",
        failures.len()
    );
    failures.sort();
    failures.dedup();
    assert!(
        failures.is_empty(),
        "{} invariant failures, first 25:\n{}",
        failures.len(),
        failures
            .iter()
            .take(25)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn random_char_soup_never_panics_and_holds_structure() {
    // Pure character soup, including all separators; no survival checks.
    let e = engine();
    let mut rng = Lcg(42);
    let mut failures = Vec::new();
    for _ in 0..4000 {
        let len = rng.below(40);
        let s: String = (0..len).map(|_| *rng.pick(CHAR_POOL)).collect();
        for scope in [Scope::Word, Scope::Phrase] {
            let r = conv(&e, &s, scope);
            if let Err(m) = check_structure(&s, scope, &r) {
                failures.push(format!("{s:?} {scope:?}: {m}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures, first 20:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn max_candidates_one_to_three_respected() {
    let e = engine();
    for text in ["enta", "ana w enta", "ana enta enti eh la2 akl"] {
        for k in 1..=3 {
            let mut req = Request::new(9, text, Scope::Phrase);
            req.max_candidates = k;
            let r = e.convert(&req);
            assert!(r.candidates.len() <= k, "{text} k={k}: {:?}", r.candidates);
            assert_eq!(r.request_id, 9);
        }
    }
}

// ---------------------------------------------------------------------------
// 2. boundaries

#[test]
fn length_boundaries() {
    let e = engine();
    for scope in [Scope::Word, Scope::Phrase] {
        // ASCII, 2-byte Arabic, 4-byte emoji, multi-scalar ZWJ family (5 scalars).
        let ascii512 = "ana ".repeat(128);
        assert_eq!(ascii512.chars().count(), 512);
        let r = conv(&e, &ascii512, scope);
        assert!(!matches!(r.status, Status::Error(_)), "512 ascii {scope:?}");
        if scope == Scope::Phrase {
            assert_eq!(r.status, Status::Ok, "512-scalar phrase should convert");
        }
        let ascii513 = format!("{ascii512}a");
        assert_eq!(
            conv(&e, &ascii513, scope).status,
            Status::Error(EngineError::OversizedInput)
        );
        let ar512 = "ع".repeat(512);
        assert_eq!(conv(&e, &ar512, scope).status, Status::NoConversion);
        assert_eq!(
            conv(&e, &format!("{ar512}ع"), scope).status,
            Status::Error(EngineError::OversizedInput)
        );
        let emoji512 = "😂".repeat(512);
        assert_eq!(conv(&e, &emoji512, scope).status, Status::NoConversion);
        assert_eq!(
            conv(&e, &format!("{emoji512}😂"), scope).status,
            Status::Error(EngineError::OversizedInput)
        );
        // 102 ZWJ families (510 scalars) + "an" = 512 scalars; one more = 513.
        let fam = "👨‍👩‍👧".repeat(102);
        assert_eq!(fam.chars().count(), 510);
        let r = conv(&e, &format!("{fam}an"), scope);
        assert!(!matches!(r.status, Status::Error(_)));
        assert_eq!(
            conv(&e, &format!("{fam}ana"), scope).status,
            Status::Error(EngineError::OversizedInput)
        );
        // 508 combining marks after "ana " (4+508=512).
        let marks = format!("ana {}", "\u{064E}".repeat(508));
        assert!(!matches!(conv(&e, &marks, scope).status, Status::Error(_)));
    }
}

#[test]
fn degenerate_inputs() {
    let e = engine();
    for scope in [Scope::Word, Scope::Phrase] {
        for t in [
            "",
            " ",
            "   ",
            "\t\n",
            "\u{a0}",
            "\u{200F}",
            "\u{200D}",
            "...",
            "?!",
            "،؟",
            "😂",
            "👨‍👩‍👧👍🏽🇪🇬",
            "\u{0301}",
            "''",
            "'",
            "\r\n",
        ] {
            let r = conv(&e, t, scope);
            assert_eq!(r.status, Status::NoConversion, "{t:?} {scope:?}");
            assert!(r.candidates.is_empty());
        }
        for t in ["\0", "ana\0", "\0ana 3ayz"] {
            let r = conv(&e, t, scope);
            assert_eq!(r.status, Status::Error(EngineError::InvalidInput), "{t:?}");
            assert!(r.candidates.is_empty());
        }
    }
}

// ---------------------------------------------------------------------------
// 3. protected spans

#[test]
fn protected_spans_with_whitespace_boundaries() {
    let e = engine();
    // (input, substrings that must survive verbatim, must convert at least one word)
    let cases: &[(&str, &[&str])] = &[
        ("ana https://bas.com/keda.", &["https://bas.com/keda"]),
        ("ana (https://bas.com/keda)", &["https://bas.com/keda"]),
        (
            "ana https://en.wikipedia.org/wiki/Ana_(name)), bas",
            &["https://en.wikipedia.org/wiki/Ana_(name)"],
        ),
        ("ana user@mail.co bas", &["user@mail.co"]),
        ("ana ana@mail.co, bas", &["ana@mail.co"]),
        ("ana @user. bas", &["@user"]),
        ("ana @ana. bas", &["@ana"]),
        ("ana #tag! bas", &["#tag"]),
        ("ana #yalla! bas", &["#yalla"]),
        ("ana +20 100 123 4567 bas", &["+20 100 123 4567"]),
        ("ana 28/11 bas", &["28/11"]),
        ("ana 5:30pm bas", &["5:30pm"]),
        ("ana EGP 50 bas", &["EGP 50"]),
        ("ana 50.5$ bas", &["50.5$"]),
        ("ana getAna bas", &["getAna"]),
        ("ana mesh_fahm bas", &["mesh_fahm"]),
        ("ana notes.txt bas", &["notes.txt"]),
        ("ana bas.com bas", &["bas.com"]),
        ("ana www.ana.com bas", &["www.ana.com"]),
        (
            "ana keda.net/ana?x=bas#mesh bas",
            &["keda.net/ana?x=bas#mesh"],
        ),
        ("ana C:\\ana\\bas bas", &["C:\\ana\\bas"]),
        ("ana `ana` bas", &["`ana`"]),
        ("ana <ana> bas", &["<ana>"]),
    ];
    let mut failures = Vec::new();
    for (input, keep) in cases {
        let r = conv(&e, input, Scope::Phrase);
        if r.status != Status::Ok {
            failures.push(format!(
                "{input:?}: expected surrounding Franco to convert, got {:?}",
                r.status
            ));
        }
        for c in &r.candidates {
            for k in *keep {
                if !c.text.contains(k) {
                    failures.push(format!("{input:?}: {k:?} lost in {:?}", c.text));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn protected_spans_adjacent_to_non_space() {
    // Usernames, hashtags, emails and domains glued to emoji or other
    // non-space characters must still be preserved (spec §6.5, FX-AC-009).
    let e = engine();
    let cases: &[(&str, &str)] = &[
        ("#ana😂", "#ana"),
        ("@mesh👍🏽", "@mesh"),
        ("ana@gmail.com😂", "ana@gmail.com"),
        ("bas.com😂", "bas.com"),
        ("😂bas.com", "bas.com"),
        ("@ana-", "@ana"),
        ("#ana-bas", "#ana-bas"),
        ("@ana\u{2019}s", "@ana"),
        ("ana@gmail.com\u{061B}", "ana@gmail.com"),
        ("ana@gmail.comأنا", "ana@gmail.com"),
        ("la2\u{FE0F}\u{20E3}", "2\u{FE0F}\u{20E3}"), // "la" + keycap 2
    ];
    let mut failures = Vec::new();
    for (input, keep) in cases {
        for scope in [Scope::Word, Scope::Phrase] {
            for c in &conv(&e, input, scope).candidates {
                if !c.text.contains(keep) {
                    failures.push(format!(
                        "{input:?} {scope:?}: {keep:?} lost -> {:?}",
                        c.text
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

// ---------------------------------------------------------------------------
// 4. Franco edge cases

#[test]
fn franco_expected_outputs() {
    let e = engine();
    let p = Scope::Phrase;
    let w = Scope::Word;
    let cases: &[(&str, Scope, Option<&str>)] = &[
        ("3ayzzzzzz", w, Some("عايز")),
        ("aywaaaaa", w, Some("أيوه")),
        ("AYWAAAA", w, Some("أيوه")),
        ("3AYZ", w, Some("عايز")),
        ("Mesh", w, Some("مش")),
        ("ana,", w, Some("أنا,")),
        ("(ana)", w, Some("(أنا)")),
        ("el gam3a", p, Some("الجامعة")),
        ("elgam3a", w, Some("الجامعة")),
        ("El Gam3a", p, Some("الجامعة")),
        ("el el gam3a", p, Some("el الجامعة")),
        ("el", w, None),
        ("el", p, None),
        ("ana 3ayz el", p, Some("أنا عايز el")),
        ("in sha2 allah", p, Some("إن شاء الله")),
        ("ana,3ayz", p, Some("أنا,عايز")),
        ("ana.3ayz", p, Some("أنا.عايز")),
        ("ana\n3ayz", p, Some("أنا\nعايز")),
        ("ana\u{a0}3ayz", p, Some("أنا\u{a0}عايز")),
        ("ana\t\t3ayz", p, Some("أنا\t\tعايز")),
        ("2ana", w, None),
        ("3m", w, None),
        ("7aga2", w, None),
        ("deployment", w, None),
        ("3agl", p, None),
    ];
    let mut failures = Vec::new();
    for (input, scope, want) in cases {
        let got = top(&e, input, *scope);
        if got.as_deref() != *want {
            failures.push(format!("{input:?} {scope:?}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn article_rule_must_not_invent_words() {
    // The article rule attaches ال to any lexicon entry, including
    // pronouns, particles and multi-word phrases, producing non-words for
    // inputs that are not in the lexicon (FX-AC-012: unknown -> unchanged).
    let e = engine();
    let mut failures = Vec::new();
    for (input, scope) in [
        ("ella", Scope::Word), // إلا; becomes "ال" + "la" -> اللأ
        ("alla", Scope::Word),
        ("elleh", Scope::Word),  // -> الليه
        ("elmesh", Scope::Word), // -> المش
        ("albeit", Scope::Word), // English -> البيت
    ] {
        let r = conv(&e, input, scope);
        if r.status != Status::NoConversion {
            failures.push(format!("{input:?}: {:?}", texts(&r)));
        }
    }
    // In a phrase the real words may convert, but the article must stay as
    // typed instead of producing an invented definite form.
    for (input, invented) in [("el in sha2 allah", "الإن"), ("el ana", "الأنا")] {
        let r = conv(&e, input, Scope::Phrase);
        for t in texts(&r) {
            if t.contains(invented) || !t.starts_with("el ") {
                failures.push(format!("{input:?}: {t:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn elongation_must_not_create_words_from_letter_runs() {
    // `www` is not an elongated Franco word; collapsing it to `w` gives و.
    let e = engine();
    let mut failures = Vec::new();
    for t in ["www", "wwwwww", "WWW"] {
        for scope in [Scope::Word, Scope::Phrase] {
            let r = conv(&e, t, scope);
            if r.status != Status::NoConversion {
                failures.push(format!("{t:?} {scope:?}: {:?}", texts(&r)));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn franco_edge_report() {
    let e = engine();
    println!("\n=== Franco edge-case report ===");
    for (t, s) in [
        ("2ana", Scope::Word),
        ("3m", Scope::Word),
        ("7aga2", Scope::Word),
        ("aNa", Scope::Word),
        ("anA", Scope::Word),
        ("ANA", Scope::Word),
        ("ana'", Scope::Word),
        ("'ana'", Scope::Word),
        ("ana's", Scope::Word),
        ("la'", Scope::Word),
        ("ana ", Scope::Word),
        (" ana", Scope::Word),
        ("la", Scope::Word),
        ("w", Scope::Phrase),
        ("a w b", Scope::Phrase),
        ("ana\u{0301}", Scope::Word),
        ("fe\u{0301}", Scope::Word),
        ("ana\u{200D}", Scope::Word),
        ("el", Scope::Phrase),
        ("el el", Scope::Phrase),
        ("ella", Scope::Word),
        ("in sha2", Scope::Phrase),
        ("in sha2 allah", Scope::Phrase),
        ("in  sha2\nallah", Scope::Phrase),
        ("el\ngam3a", Scope::Phrase),
        ("el    gam3a", Scope::Phrase),
        ("ana\n\n3ayz", Scope::Phrase),
        ("ana.mesh", Scope::Phrase),
        ("ana/3ayz", Scope::Phrase),
        ("ana-3ayz", Scope::Phrase),
        ("3ayz!!!ana", Scope::Phrase),
        ("laaaa", Scope::Word),
        ("mmmn", Scope::Word),
        ("eeeeh", Scope::Word),
        ("baaaas", Scope::Word),
        ("5am", Scope::Word),
        ("ana٣ayz", Scope::Word),
        ("ａｎａ", Scope::Word),
    ] {
        let r = conv(&e, t, s);
        println!("{t:?} {s:?} -> {:?} {:?}", r.status, texts(&r));
    }
}

// ---------------------------------------------------------------------------
// 5. English false positives (report only)

#[test]
fn english_false_positive_report() {
    let e = engine();
    let sentences = [
        "I need to go to the mall today",
        "Let me know when you are free",
        "The meeting is at 5pm in room 12",
        "Can you send me the file please?",
        "Hi, how are you doing?",
        "See you tomorrow at the office",
        "La la land is a great movie",
        "Eh, I don't really know",
        "The mesh network is down again",
        "He is gay and proud",
        "Use the bait to catch the fish",
        "Ella went to the store",
        "Al said hi to everyone",
        "I have Wi-Fi at home",
        "This is my favourite sci-fi book",
        "Ya know what I mean",
        "Meet w the team later",
        "My mama made dinner",
        "Ana is my sister",
        "Bas is a Dutch name",
        "The fen was flooded last spring",
        "Salam everyone, welcome",
        "Tell me what you want",
        "I'll be there at 3pm, ok?",
        "The quick brown fox jumps over the lazy dog",
        "Please review the pull request before Friday",
        "Visit www.example.com for more info",
        "Ping me on Slack or email me",
        "We had a blast at the party",
        "Keep calm and carry on",
        "Hey hey, what is up?",
        "Is it fair to say that?",
        "WWW stands for World Wide Web",
        "Fe is the symbol for iron",
        "Fain would I go",
        "Yom Kippur starts tonight",
        "Mesh shaders are cool",
        "Abl and Olt are not words",
        "Kol Nidre is a prayer",
    ];
    println!("\n=== English sentences producing suggestions (phrase scope) ===");
    let mut hits = 0;
    for s in sentences {
        let r = conv(&e, s, Scope::Phrase);
        if r.status == Status::Ok {
            hits += 1;
            let triggers: Vec<String> = s
                .split_whitespace()
                .flat_map(|w| w.split(|c: char| !(c.is_ascii_alphanumeric() || c == '\'')))
                .filter(|w| !w.is_empty())
                .filter(|w| conv(&e, w, Scope::Phrase).status == Status::Ok)
                .map(|w| format!("{w}->{}", top(&e, w, Scope::Phrase).unwrap()))
                .collect();
            println!(
                "{s:?}\n    top: {:?}\n    triggers: {triggers:?}",
                r.candidates[0].text
            );
        }
    }
    println!(
        "{hits} of {} English sentences produced a suggestion",
        sentences.len()
    );
}

// ---------------------------------------------------------------------------
// 6. performance (meaningful only with --release)

fn stats(mut d: Vec<Duration>) -> String {
    d.sort();
    let n = d.len();
    let sum: Duration = d.iter().sum();
    format!(
        "n={n} avg={:?} p50={:?} p95={:?} p99={:?} max={:?}",
        sum / n as u32,
        d[n / 2],
        d[n * 95 / 100],
        d[n * 99 / 100],
        d[n - 1]
    )
}

#[test]
fn performance_report() {
    let t0 = Instant::now();
    let e = engine();
    let init = t0.elapsed();
    let phrase = "ana 3ayz aroo7 el gam3a bokra w mesh fahm leh keda ya 7abibi";
    println!(
        "\n=== perf (debug_assertions={}) ===\nEngine::new: {init:?}\nphrase len={} scalars",
        cfg!(debug_assertions),
        phrase.chars().count()
    );
    let first = conv(&e, phrase, Scope::Phrase);
    assert_eq!(first.status, Status::Ok);
    let mut d = Vec::with_capacity(10_000);
    for i in 0..10_000u64 {
        let req = Request::new(i, phrase, Scope::Phrase);
        let s = Instant::now();
        let r = e.convert(&req);
        d.push(s.elapsed());
        std::hint::black_box(r);
    }
    println!("phrase 60ch x10k: {}", stats(d));

    let mut d = Vec::with_capacity(10_000);
    for i in 0..10_000u64 {
        let req = Request::new(i, "3ayzzzz", Scope::Word);
        let s = Instant::now();
        std::hint::black_box(e.convert(&req));
        d.push(s.elapsed());
    }
    println!("word '3ayzzzz' x10k: {}", stats(d));

    // Worst-ish case: 512 scalars of lexicon words with elongation.
    let big = "3ayzzz enta ".repeat(43);
    let big: String = big.chars().take(512).collect();
    let mut d = Vec::with_capacity(1000);
    for i in 0..1000u64 {
        let req = Request::new(i, big.as_str(), Scope::Phrase);
        let s = Instant::now();
        std::hint::black_box(e.convert(&req));
        d.push(s.elapsed());
    }
    println!("phrase 512ch x1k: {}", stats(d));
}

#[allow(dead_code)]
fn _uses(_: Candidate) {}
