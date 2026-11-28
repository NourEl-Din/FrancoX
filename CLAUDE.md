# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project state

FrancoX is an Android keyboard (IME) that suggests Egyptian Arabic for Egyptian Franco/Arabizi input (e.g. `3ayz` → عايز). A thin end-to-end slice works: Rust engine (`core/`, data in `data/`) → JNI (`native/android-jni/`) → keyboard (`keyboard/`) + setup app (`app/`). It has been verified on an API 37 emulator. Not built yet: the personal dictionary, instrumentation tests, and device testing. Repo: github.com/NourEl-Din/FrancoX (CI runs on every push).

**`specs.md` is the source of truth** for scope, behavior and acceptance criteria (FX-AC-001…020). Read the relevant section before you implement anything. If a request conflicts with it, ask for product-owner confirmation instead of deviating. Update `specs.md` only after a scope or behavior change is approved.

## Commands

Rust core (run from the repo root; on Windows, rustup puts tools in `%USERPROFILE%\.cargo\bin`):

```sh
cargo test --manifest-path core/Cargo.toml                          # all unit + golden tests
cargo test --manifest-path core/Cargo.toml -p francox-engine <name>   # tests whose name matches <name>
cargo test --manifest-path core/Cargo.toml --test golden            # golden cases only
cargo test --manifest-path core/Cargo.toml --test adversarial       # randomized invariants + edge cases (~10 s)
cargo test --manifest-path core/Cargo.toml --release --test adversarial performance_report -- --nocapture  # latency
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path core/Cargo.toml --check
```

JNI crate (a standalone crate with its own `Cargo.lock`): `cargo test|clippy|fmt --manifest-path native/android-jni/Cargo.toml`.

Android (Windows: set `JAVA_HOME` to Android Studio's JBR, e.g. `D:\Android Studio\jbr`; `local.properties` holds `sdk.dir` and is gitignored):

```sh
./gradlew assembleDebug                      # APK; builds the Rust .so for all ABIs via cargo-ndk first
./gradlew :keyboard:testDebugUnitTest        # Kotlin unit tests (JVM)
./gradlew :keyboard:testDebugUnitTest --tests '*CompositionSessionTest'   # one test class
```

Requires the Rust targets `aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`, `cargo install cargo-ndk`, SDK platform 37 and NDK `30.0.16248370` (the version is pinned in `keyboard/build.gradle.kts`).

**Emulator** (AVD `Medium_Phone_API_37.0`):
- Install: `adb install -r app/build/outputs/apk/debug/app-debug.apk`
- Select the keyboard: `adb shell ime enable|set io.github.noureldin.francox/.keyboard.FrancoXInputMethodService`. Use the short `/.keyboard…` form; the fully qualified ID is rejected.
- Show it: the emulator has a hardware keyboard, so run `adb shell settings put secure show_ime_with_hard_keyboard 1` or the on-screen keyboard stays hidden.
- Don't use `am start -S`: force-stopping the package makes Android fall back to Gboard.
- Injected `adb` taps lose the first key after tapping into a text field. Gboard does the same, so this is an emulator artifact, not a FrancoX bug.

## Architecture (specs.md §7–9)

Three layers, with strict boundaries:

1. **Rust core (`core/`)**: all conversion logic. The pipeline runs in this order: validate → detect protected spans → tokenize → detect script → generate candidates from rules and lexicon → rank → compose → return. It must be platform-independent, with no Android, JNI or storage dependencies. It must also be deterministic: the same input plus the same rules/lexicon version gives the same output. The engine has to work without ML. A local model may only plug in later as an optional reranker.
2. **JNI adapter (`native/android-jni/`)**: thin transport only. It holds no conversion rules, catches panics before they reach the FFI boundary, maps errors to typed Kotlin results, and frees native resources deterministically across IME service lifecycle changes.
3. **Kotlin Android (`app/` for onboarding and settings, `keyboard/` for the `InputMethodService`)**: native Views only, with no Flutter or React Native. It owns the composing buffer, the candidate strip, and sensitive-field suppression.

Data (`data/`): Franco rules, a versioned lexicon (canonical franco, variants, canonical arabic, alternatives, locale, frequency), and golden tests. Keep the mappings data-driven and centralized. Franco conversion isn't simple character substitution, so ambiguity is resolved through the lexicon.

### Current core engine (`core/crates/francox-engine`)

- `lib.rs` embeds `data/lexicon/ar-EG.json` and `data/rules/franco.json` with `include_str!`, so the engine does no file I/O. Changing the data means rebuilding. `Engine::from_data` takes custom JSON for tests. `engine_version` combines the crate version with both data versions, so bump a data file's `version` whenever you change it.
- The flow is `validate` → `tokenize` (which calls `protected` on each whitespace chunk; tokens tile the input exactly by byte offset) → `decode` (greedy longest match over consecutive Latin words, plus the `el`/`al` article rule, both separate and attached) → `rank` (a width-k beam over additive scores; a stable sort keeps lexicon order on ties) → recompose. Spans that don't convert are copied back verbatim from the input.
- **Candidates come only from the lexicon.** A Franco word that isn't in the lexicon is preserved, never guessed by transliteration. Word scope requires a single Latin word of at least 2 chars. Single-letter entries like `w` convert only in phrase scope, and only next to a real word.
- **Words that are never converted** (`is_convertible` in `decode.rs`):
  - short all-caps words without digits (`LA`, `MESH`)
  - hyphenated compounds (`Wi-Fi`)
  - words followed by a combining mark, joiner or keycap
  - matches that would span a line break
- **Article rule:**
  - `el`/`al`/`il` + word applies only to entries marked `"article": true` (nouns and adjectives).
  - An entry whose Arabic already starts with ال absorbs a separate article.
  - Only prefixes listed in `article.attached` (currently `el`) may be glued to the word, because `al`+word collides with English.
- **Protected spans:** the tokenizer first trims sentence punctuation, then retries with any non-alphanumeric edge trimmed. Any `@` inside a word, or a word followed by `(`, protects the whole chunk.
- Lexicon loading fails on duplicate Franco keys across all entries, uppercase keys, non-Arabic output, keys longer than 4 words, or duplicate alternatives. Give one Franco key with several Arabic spellings a single entry, using `alternatives`. Avoid variants that are common English words (e.g. `bet`, `slam`, `gay`, `bait`, `la`).
- Golden cases (`data/golden-tests/v1.json`) take `expect` (`ok`/`no_conversion`), `expected_top`, `accepted`, `min_candidates`, and `preserved` (substrings that must appear verbatim in every candidate). Add a golden case for every behavior change.

### JNI and Android (package `io.github.noureldin.francox`, minSdk 28, no AndroidX)

- **JNI** (`native/android-jni/src/lib.rs`):
  - The engine sits behind an opaque `jlong` handle. `nativeConvert` returns `String[]` = `[status, candidates…]`, where status is `ok`, `no_conversion` or `error:<code>`.
  - Every entry point uses `catch_unwind`, and the panic hook is silenced, because std panic messages can quote string contents.
  - Kotlin calls all of it from one worker thread, which is also where `destroy` runs.
- **Build wiring:** `keyboard/build.gradle.kts` registers a per-variant `CargoNdkBuild` task through `androidComponents.onVariants` and `addGeneratedSourceDirectory`. AGP 9 forbids wiring task outputs through `sourceSets`. Built-in Kotlin (AGP 9) is used, with no Kotlin plugin applied.
- **`keyboard/` classes:**
  - `FrancoXInputMethodService`: lifecycle and keys
  - `CompositionSession` (pure Kotlin, unit-tested): the composing text + revision; builds requests and validates candidates
  - `ConversionWorker`: single background thread, results posted to main, superseded requests skipped
  - `SensitiveFieldPolicy` (pure, unit-tested)
  - `KeyboardView` / `CandidateStripView`: code-built Views
  - `FrancoXPrefs`: SharedPreferences shared with `app/`
- **Composition model:**
  - All typed text stays in the editor's composing region, up to 200 chars. A Word request covers the last word; a Phrase request covers the whole composing text and is sent only right after a space, with ≥2 words and phrases enabled.
  - A candidate is applied with `commitText` (it replaces only the composing region) and only after three checks:
    - `replacementFor` confirms the revision and the text.
    - `editorMatchesSession` confirms through `getTextBeforeCursor` that the editor really holds the composing text.
    - The character before the composing text isn't a letter or digit, so a candidate never replaces part of a word.
  - `onUpdateSelection` finishes the composition as typed whenever the cursor leaves the composing end or the composing span is lost.
  - Composing spans FrancoX doesn't own are finished, never overwritten: on `onStartInputView`, and when `onUpdateSelection` reports a span while the session is empty.
  - Never add a reset path that drops text without calling `finishComposingText()`. `fallBackToLiteral()` is the pattern to follow.
  - Known gap: lagging `onUpdateSelection` calls can split one composition into two. No text is lost, and the word-boundary check stops a split from producing a wrong replacement. LatinIME-style tracking of the expected selection would remove the gap.
  - Incognito fields (`IME_FLAG_NO_PERSONALIZED_LEARNING`) keep suggestions, but `FieldPolicy.personalizationAllowed` is false. The personal dictionary must respect that.
  - In blocked fields, with suggestions off, or when the engine is unavailable, keys go straight to `commitText`, and no composing text is ever created.
- **App:** `app/` declares the IME service and `res/xml/method.xml`, contains `MainActivity` (onboarding, test field, app and engine versions) and `SettingsActivity`, and requests **no permissions**. CI fails if the APK requests any.
- The input view pads itself by the navigation-bar inset, because IME windows are drawn edge-to-edge.

Add modules from the §7.3 tree only when there is a concrete need. Don't scaffold empty crates or modules.

## Invariants that are easy to violate

- **Never auto-replace text.** Text changes only when the user explicitly selects a candidate, and generating, refreshing or dismissing suggestions must never alter it.
- **Composition ownership:** track the composing text together with a monotonically increasing revision, and tag every request with that revision. Before you apply a candidate, check that the source text still matches. Otherwise discard the candidate. Cursor moves, selection changes, editor changes and service restarts invalidate pending candidates. Never touch text outside the tracked span. Use `deleteSurroundingText()` only when the exact range is known and tested.
- Send the engine only the active word or phrase plus minimal context, never the full editor contents. Input is capped at 512 Unicode scalars, and the engine returns at most 3 candidates.
- **Preserve rather than convert:** English words, URLs, emails, numbers, dates, currency, usernames, hashtags, emoji, code-like spans and existing Arabic stay untouched. Unknown or ambiguous input stays unchanged.
- Output is contemporary Egyptian Arabic (عايز، مش، إيه، فين، بكرة), not MSA. Never add words or punctuation the user didn't type.
- Never show internal scores or source categories in the UI.
- **Privacy:** no Internet permission, no backend, no cloud LLM, no analytics. Never log source text, candidate text, context or clipboard contents, including in error paths. Disable conversion and personalization in password, PIN, sensitive and undeterminable fields. For email, URI, phone and numeric fields, conversion defaults to off.
- The personal dictionary is off by default. It stores only explicitly approved word-level entries in app-private storage, never sentences or history.
- Keys must never wait on conversion. Run conversion off the main thread, and drop stale responses. If the engine fails, literal typing must keep working.

## Out of scope (don't add)

iOS and desktop platforms, accounts and sync, cloud conversion, English translation, AI rewriting or grammar, voice input, other dialects, themes, and monetization.
