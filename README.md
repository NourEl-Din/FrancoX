# FrancoX

[![CI](https://github.com/NourEl-Din/FrancoX/actions/workflows/ci.yml/badge.svg)](https://github.com/NourEl-Din/FrancoX/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Write Franco naturally. Choose the Arabic suggestion. Keep control of what gets sent.**

FrancoX is an Android keyboard for people who type Egyptian Arabic in Latin letters and digits (Franco / Arabizi). As you type, it suggests Egyptian Arabic above the keys. Your text changes only when you tap a suggestion.

| You type | FrancoX suggests |
|---|---|
| `ana 3ayz aroo7 el gam3a` | أنا عايز أروح الجامعة |
| `3amel eh` | عامل إيه |
| `mesh fahm` | مش فاهم |
| `ana 3ayz a3mel deployment bokra` | أنا عايز أعمل deployment بكرة |

## Principles

- **Suggestions only.** FrancoX never replaces text automatically.
- **Offline and private.** Conversion runs on the device. No internet permission, no servers, no cloud AI, no analytics. Typed text is never logged or stored.
- **Conservative.** English words, links, emails, numbers, emoji and existing Arabic are left exactly as typed. Unknown words stay unchanged rather than being guessed.
- **Egyptian, not MSA.** Output follows contemporary Egyptian spelling (عايز، مش، إيه، فين، بكرة).
- **Off in sensitive fields.** Password, PIN and other sensitive fields get no conversion.

The full product and engineering specification is in [`specs.md`](specs.md).

## Status

Early development; there is no installable keyboard yet.

| Component | State |
|---|---|
| Rust conversion engine (`core/`) | ✅ First version: lexicon-based, deterministic, tested |
| Lexicon and rules (`data/`) | 🟡 Seed lexicon of about 90 common words |
| JNI bridge (Kotlin ↔ Rust) | ⏳ Not started |
| Android keyboard and app | ⏳ Not started |

## Repository layout

```text
core/                       Rust workspace
  crates/francox-engine/    Conversion engine (platform-independent, no I/O)
    tests/golden.rs         Runs the versioned golden cases
    tests/adversarial.rs    Randomized invariants, edge cases, latency report
data/
  lexicon/ar-EG.json        Versioned Egyptian lexicon (Franco keys → Arabic)
  rules/franco.json         Context rules (definite article, elongation)
  golden-tests/v1.json      Expected input → output cases
specs.md                    Product & engineering specification (source of truth)
```

## How the engine works

1. **Validate:** locale `ar-EG`, at most 512 characters, 1–3 candidates.
2. **Tokenize:** split into words, spaces and punctuation. URLs, emails, `@handles`, `#tags`, numbers, times, prices and code are marked protected.
3. **Decode:** match the longest sequence of words against the lexicon, with spelling variants (`3ayz`/`3aiz`), stretched letters (`3ayzzz`) and the article rule (`el gam3a` → الجامعة).
4. **Rank:** score by word frequency and return up to 3 whole-text candidates. Everything not converted is copied back byte for byte.

The same input with the same data version always gives the same output. No machine learning is involved.

## Development

Requires [Rust](https://rustup.rs) (stable).

```sh
cargo test --manifest-path core/Cargo.toml                       # all tests
cargo test --manifest-path core/Cargo.toml --test golden         # golden cases only
cargo test --manifest-path core/Cargo.toml -p francox-engine <name>  # single test
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path core/Cargo.toml --check

# Latency report (release build)
cargo test --manifest-path core/Cargo.toml --release --test adversarial performance_report -- --nocapture
```

### Adding words

Add entries to `data/lexicon/ar-EG.json`:

```json
{ "canonical_franco": "3ayz", "variants": ["3aiz", "3ayez"], "canonical_arabic": "عايز",
  "alternatives": [], "frequency": 95 }
```

- Franco keys are lowercase. Each key may appear only once across the whole file, and loading fails otherwise.
- Put extra Arabic spellings in `alternatives`, not in a second entry.
- Set `"article": true` only for nouns and adjectives that can take ال.
- Avoid variants that are common English words.
- Bump `version` and add a golden case to `data/golden-tests/v1.json`.

## Scope

FrancoX targets Android and Egyptian Arabic only. iOS and desktop, cloud features, English translation, AI rewriting, voice input and other dialects are out of scope for the MVP. See [`specs.md`](specs.md) §3 and §17.

## License

[MIT](LICENSE)
