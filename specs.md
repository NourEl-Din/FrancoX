# FrancoX — Product & Engineering Specification

**Version:** 1.0  
**Status:** Android MVP baseline  
**Platform:** Android only  
**Primary language:** Egyptian Franco / Arabizi → Egyptian Arabic

## 1. Purpose

FrancoX is an Android keyboard that lets users type Egyptian Franco (Latin letters and digits representing Egyptian Arabic) and choose Arabic suggestions. The keyboard must preserve the user's control: suggestions never replace text until the user explicitly selects one.

**Product promise:** Write Franco naturally. Choose the Arabic suggestion. Keep control of what gets sent.

This document defines the MVP scope, required behavior, architecture boundaries, and acceptance criteria. It is the primary product and engineering reference for the Android MVP.

## 2. Product goals

The MVP must:
1. Provide an Android keyboard that users can enable through Android settings.
2. Support ordinary Latin/Franco typing.
3. Recognize common Egyptian Franco words and phrases.
4. Show ranked Arabic suggestions above the keyboard.
5. Replace only the exact composing text when the user selects a suggestion.
6. Preserve English words, numbers, URLs, email addresses, emoji and punctuation where appropriate.
7. Work offline for core conversion.
8. Remain usable as a normal keyboard if conversion is unavailable or uncertain.
9. Provide clear controls for suggestions, privacy and optional personalization.

## 3. Scope and boundaries

### In scope
- One native Android application containing onboarding, settings and an IME keyboard.
- Egyptian Franco → Egyptian Arabic conversion.
- Word-level and safe phrase-level suggestions.
- Mixed Franco, Arabic and English input.
- Local rules and a versioned lexicon.
- Optional local-model interface, provided the deterministic engine works without it.
- Optional user-approved personal dictionary, disabled by default.
- Local settings and data deletion.

### Explicitly out of scope
- iOS, Windows, macOS and Linux.
- Backend, user accounts, cloud sync or server-side conversion.
- Cloud LLM or sending typed text to an external API.
- Semantic translation into English.
- General-purpose AI writing, rewriting, grammar correction or summarization.
- Voice input or speech recognition.
- Training a custom model as a prerequisite.
- Automatic replacement without explicit user action.
- Typing history, keystroke collection or analytics that capture text.
- Themes, social features, subscriptions and monetization.
- Additional Arabic dialects in the initial release.

If a feature is not stated as an MVP requirement here, do not add it without product-owner approval.

## 4. Target user and language

The initial user is someone who regularly types Egyptian Arabic using Latin characters and digits in Android apps.

The MVP focuses on Egyptian Franco / Arabizi. Examples:

| Input | Expected candidate |
|---|---|
| `ana` | أنا |
| `3ayz` | عايز |
| `3amel eh` | عامل إيه |
| `enta fein` | أنت فين |
| `mesh fahm` | مش فاهم |
| `hab3atlak` | هبعتلك |
| `ana 3ayz aroo7 el gam3a` | أنا عايز أروح الجامعة |

There is no universal Franco spelling. Support common variants when present in the lexicon, such as `3ayz`, `3aiz`, `3ayez`, and `msh` / `mesh`. Unknown or ambiguous input must remain unchanged rather than being converted unreliably.

### Mixed-language behavior

Preserve English words by default.

Example:

`ana 3ayz a3mel deployment bokra`

Possible candidate:

`أنا عايز أعمل deployment بكرة`

The MVP does not semantically translate `deployment`.

## 5. Main user experience

### 5.1 Keyboard

Implement a native Android IME using `InputMethodService`.

The keyboard includes:
- Latin/Franco QWERTY layout.
- Suggestion strip above the keys.
- Space, backspace, enter, shift and symbols controls.
- Visible conversion-enabled state.
- Settings entry point.
- A practical way to switch layouts/modes where supported.

The keyboard must remain usable for literal text entry when conversion is disabled or fails.

### 5.2 Suggestion-first interaction

1. User types `ana 3ayz aroo7`.
2. FrancoX analyses the active word or phrase.
3. Arabic candidates appear in the suggestion strip.
4. Original text remains unchanged.
5. User taps a candidate.
6. Only the corresponding tracked composing span is replaced.
7. User continues typing.

Never delete or replace user text merely because a suggestion was generated, refreshed or dismissed.

### 5.3 Candidate rules

- Show up to three candidates.
- Rank the most likely candidate first.
- Avoid noisy suggestions for meaningless one-character fragments.
- Keep the original text available through normal editing or a safe undo action.
- Discard a candidate if its source text has changed.
- Ignore late responses from earlier input states.
- Selecting a candidate must not commit unrelated text.
- If no useful candidate exists, show no conversion suggestion.
- If safe phrase replacement is unavailable in an editor, fall back to word-level suggestions.

### 5.4 Word and phrase suggestions

Support:
- Word suggestions while typing.
- Phrase suggestions after a word boundary, such as Space, when enough context exists.

Phrase conversion may replace only the active composing phrase FrancoX is tracking. It must not unexpectedly rewrite previously committed words.

### 5.5 Settings

Provide:
- Enable/disable Franco suggestions.
- Enable/disable phrase suggestions.
- Enable/disable personal dictionary learning.
- Clear personal dictionary and approved corrections.
- Privacy information.
- Preferred output behavior where multiple supported behaviors exist.

No login or account is required.

## 6. Conversion behavior

### 6.1 Pipeline

The engine processes input through:
1. Input validation.
2. Protected-span detection.
3. Tokenization.
4. Script/language detection.
5. Candidate generation using rules and lexicon.
6. Candidate ranking.
7. Composition of converted and preserved spans.
8. Return of ranked candidates.

Conversion logic belongs in the Core module, not Android UI classes.

### 6.2 Deterministic baseline

The engine must work without ML and use:
- Centralized Franco character/digit rules.
- Versioned Egyptian lexicon.
- Common spelling variants.
- Word frequency or ranking weights.
- Lightweight local context rules.

The same input and the same rules/lexicon versions must produce deterministic results.

### 6.3 Hybrid extension boundary

The architecture may expose an interface for an optional local context model, but the MVP must not depend on one.

If introduced later, a model:
- Must run on-device and offline.
- May rerank or add candidates; it must never silently commit text.
- Must be optional and safely fall back to the deterministic engine.
- Must not block key rendering or ordinary typing.
- Must ignore/cancel stale requests.
- Must be justified by measured quality, latency, memory and battery impact.

No cloud LLM is permitted in the MVP.

### 6.4 Franco mapping

Support common Egyptian conventions, including:

| Symbol | Common mapping |
|---|---|
| `2` | ء / أ (context-dependent) |
| `3` | ع |
| `5` | خ |
| `6` | ط |
| `7` | ح |
| `8` | غ (other conventions only when explicitly supported) |
| `9` | ص |

This is not simple character substitution. Use word patterns and lexicon candidates to resolve ambiguity. Keep rules centralized and data-driven.

### 6.5 Preservation rules

Preserve English words, URLs, email addresses, phone-like/numeric sequences, dates, times, currency amounts, usernames, hashtags, emoji, symbols and detectable code-like spans.

Convert only spans identified as likely Franco. Do not alter already-Arabic tokens.

### 6.6 Arabic output style

- Use contemporary Egyptian Arabic, not forced MSA.
- Prefer common forms such as `عايز`, `مش`, `إيه`, `فين` and `بكرة` where appropriate.
- Maintain a project-owned orthography guide and lexicon.
- Keep alternative spellings explicit rather than random.
- Do not add meaning, words or punctuation the user did not intend.

### 6.7 Uncertainty

Internal ranking scores are not calibrated probabilities and must not be shown as percentages. If uncertain, show useful alternatives or no suggestion. Never auto-replace source text.

## 7. Android architecture

### 7.1 Technology

| Area | Technology |
|---|---|
| Android app and keyboard | Kotlin |
| Keyboard integration | Android `InputMethodService` |
| UI | Native Android Views |
| Shared conversion engine | Rust |
| Kotlin/native bridge | JNI |
| Local persistence | SQLite (Room optional) |
| Build | Gradle |
| Core tests | Rust unit/integration tests |
| Android tests | JUnit and instrumentation tests |

Do not use Flutter or React Native for the keyboard itself. The keyboard must integrate with Android's native IME lifecycle.

### 7.2 Responsibilities

**Android application**
- Onboarding and keyboard-enablement instructions.
- Opening Android input-method settings.
- Settings and privacy information.
- Personal dictionary management.
- App and engine version display.

**Keyboard service**
- IME lifecycle and keyboard rendering.
- Key input and composing buffer.
- Calling the conversion engine.
- Candidate display and selection.
- Backspace, enter, cursor and editor changes.
- Sensitive-field suppression.

**Core engine**
- Normalization and tokenization.
- Protected-span detection.
- Franco decoding and lexicon lookup.
- Candidate generation and ranking.
- Mixed-text composition.

**Local data**
- Shipped rules and lexicon.
- User preferences.
- Optional approved personal dictionary entries.
- Schema/version migrations.

### 7.3 Suggested project structure

```text
francox/
├── app/
│   └── src/main/java/.../app/
│       ├── MainActivity.kt
│       ├── OnboardingActivity.kt
│       └── SettingsActivity.kt
├── keyboard/
│   └── src/main/java/.../keyboard/
│       ├── FrancoXInputMethodService.kt
│       ├── KeyboardController.kt
│       ├── KeyboardView.kt
│       ├── CandidateStripView.kt
│       ├── CompositionSession.kt
│       └── SensitiveFieldPolicy.kt
├── core/
│   ├── Cargo.toml
│   └── crates/
│       ├── francox-types/
│       ├── francox-normalizer/
│       ├── francox-tokenizer/
│       ├── francox-protected-spans/
│       ├── francox-rules/
│       ├── francox-lexicon/
│       ├── francox-decoder/
│       ├── francox-ranker/
│       └── francox-engine/
├── native/android-jni/
├── data/
│   ├── lexicon/
│   ├── rules/
│   ├── orthography/
│   └── golden-tests/
├── docs/
│   └── adr/
├── tests/evaluation/
├── specs.md
├── README.md
└── SECURITY.md
```

Do not create empty modules just to match this tree. Add modules when there is a concrete implementation need. Keep the structure simple.

## 8. Core engine contract

The Core is platform-independent Rust code. It must not depend on Android classes, UI frameworks, JNI types or Android storage APIs.

### 8.1 Request

The logical request contains:
- `request_id`: unique platform-generated identifier.
- `text`: active word or phrase.
- `target_locale`: `ar-EG` for MVP.
- `scope`: `word` or `phrase`.
- `max_candidates`: 1–3.
- `options`: conversion options.
- Optional bounded local context, only when safe and available.

Do not send the full editor contents. Send only the active composing text and minimum context needed.

### 8.2 Response

The response contains:
- `request_id`.
- Ordered candidate strings.
- `status`: `ok`, `no_conversion` or `error`.
- `engine_version`.
- Non-sensitive diagnostics, such as whether a local model was used.

Each candidate may contain text, rank, internal score and source category. Do not expose internal scores or implementation categories in the UI.

### 8.3 Error behavior

Errors may include invalid input, oversized input, unsupported locale, invalid ranges, engine-not-ready, optional-model-unavailable and internal error.

On any conversion error:
- Keep the original text.
- Continue normal literal typing.
- Do not crash the keyboard.
- Do not log the source text.

### 8.4 JNI boundary

JNI is a thin transport adapter:
- No conversion rules in JNI.
- Convert Kotlin strings safely.
- Release native resources deterministically.
- Prevent Rust panics crossing the FFI boundary.
- Map native errors to typed Kotlin results.
- Handle engine creation/destruction across keyboard service lifecycle changes.

## 9. Input editing and Android IME safety

### 9.1 Composition ownership

FrancoX may replace only text it is currently tracking as its own composing text.

- Track source text and a monotonically increasing revision.
- Associate every conversion request with that revision.
- Before applying a candidate, verify the active composing text still matches the request source.
- If it differs, discard the candidate.
- Cursor movement, selection changes, editor changes or service restart invalidate unsafe pending candidates.
- Never assume the full editor contents are accessible.
- Never replace text outside the tracked composing span.

### 9.2 Android APIs

Use Android IME APIs appropriately:
- `InputMethodService` for lifecycle.
- `InputConnection` for editor interaction.
- `setComposingText()` for active composing text.
- `commitText()` to commit the selected candidate.
- `deleteSurroundingText()` only when the exact safe replacement range is known and tested.

Handle editors that provide incomplete or inconsistent surrounding-text behavior.

### 9.3 Sensitive input

Disable conversion, suggestions, contextual processing and personalization in:
- Password and visible-password fields.
- PIN and numeric-password fields.
- Fields Android identifies as sensitive.
- Fields whose input policy cannot be determined safely.

For email, URI, phone and numeric fields, default to no Franco conversion. Never retain text from a sensitive field.

### 9.4 Compatibility

Test representative standard Android fields, messaging fields, search fields, multiline fields and supported WebView fields. Some apps may restrict third-party keyboards.

Do not claim universal app compatibility. If an editor cannot safely support composition/replacement, fall back to ordinary typing without conversion.

## 10. Local data and personalization

### 10.1 Shipped lexicon

Each lexicon entry should support:
- Canonical Franco form.
- Accepted Franco variants.
- Canonical Egyptian Arabic output.
- Optional alternatives.
- Locale/dialect.
- Frequency/ranking weight.
- Lexicon version.

Illustrative entry:

```json
{
  "canonical_franco": "3ayz",
  "variants": ["3aiz", "3ayez"],
  "canonical_arabic": "عايز",
  "alternatives": [],
  "locale": "ar-EG",
  "frequency": 100
}
```

Validate and version the final data format.

### 10.2 Personal dictionary

Personalization is optional and disabled by default.

If enabled:
- Store only explicit user-approved word-level corrections or entries.
- Never store complete sentences or conversation history.
- Allow users to inspect and delete entries.
- Never upload personal entries.
- Never learn from sensitive fields.
- Do not infer preference merely because a suggestion was displayed.

### 10.3 Local storage

Store only settings, optional personal dictionary entries, approved word-level corrections and schema version.

Do not store raw keystroke logs, complete messages, clipboard history, editor contents, passwords or full phrase context. Use app-private storage.

## 11. Privacy and security

FrancoX is a keyboard, so privacy is a core requirement.

It must:
1. Work offline for deterministic conversion.
2. Never send typed text to a server.
3. Never log source text, candidate text, context or clipboard contents.
4. Never collect typing history.
5. Disable conversion and personalization in sensitive fields.
6. Store personal dictionary data only in app-private storage.
7. Let users disable and delete personalization data.
8. Explain during onboarding that FrancoX is a third-party keyboard and describe its local processing.
9. Request no unnecessary permissions.

Do not add Internet permission to the MVP unless a separately approved requirement justifies it. Cloud conversion is not permitted.

## 12. Performance and reliability

- Key rendering and key response must not wait for model inference.
- Run deterministic conversion off the main UI thread where appropriate.
- Cancel or ignore stale requests.
- Bound input length and candidate generation.
- Continue accepting input while conversion runs.
- If conversion fails, ordinary typing remains available.
- Do not load a large optional model during keyboard startup.
- Do not require model download.

Initial targets to validate on representative devices:

| Measure | Target |
|---|---:|
| Deterministic word conversion | P95 under 50 ms |
| Candidates returned | Up to 3 |
| Maximum request input | 512 Unicode scalar values |
| Core offline availability | Required |
| Keyboard usable after conversion failure | Required |

These are targets, not claims of achieved performance. Measure and report actual results.

## 13. Testing requirements

### Core tests
Test mappings, spelling variants, unknown and ambiguous words, Egyptian colloquial forms, mixed Arabic/English, protected spans, punctuation, spacing, numbers, dates, currency, emoji, Unicode, empty/oversized input, deterministic output and candidate ordering.

### Android tests
Test keyboard enablement, literal typing, candidate display and selection, replacement, backspace, cursor movement, phrase suggestions, stale responses, editor changes, service recreation, sensitive-field suppression, offline operation, native library failure, engine errors, accessibility labels and touch targets.

### Golden tests
Maintain versioned input/output examples. Each case includes input, expected top candidate or accepted candidates, protected spans, ambiguity notes and category.

If an ML model is later introduced, keep evaluation examples separate from training/tuning data.

### Measurements
Measure Top-1 accuracy, Top-3 accuracy, protected-span preservation, mixed-language preservation, P50/P95 latency, crashes and fallback behavior. Never report accuracy without describing the dataset and evaluation method.

## 14. Acceptance criteria

| ID | Scenario | Expected result |
|---|---|---|
| FX-AC-001 | User enables FrancoX | Keyboard can be selected and used |
| FX-AC-002 | User types ordinary Latin text | Literal text entry works |
| FX-AC-003 | User types known Franco word | Relevant Arabic suggestion appears |
| FX-AC-004 | User types known Franco phrase | Phrase candidate appears at a safe boundary |
| FX-AC-005 | User ignores suggestion | Original text remains unchanged |
| FX-AC-006 | User selects candidate | Only tracked composing span is replaced |
| FX-AC-007 | User types before candidate returns | Stale candidate is ignored |
| FX-AC-008 | Input contains English | English words remain unchanged |
| FX-AC-009 | Input contains URL/email | Protected span remains exactly unchanged |
| FX-AC-010 | Input contains emoji/punctuation | They are preserved |
| FX-AC-011 | Input is ambiguous | Alternatives or no suggestion |
| FX-AC-012 | Input is unknown | Original text is preserved |
| FX-AC-013 | Password/PIN field | No conversion or personalization |
| FX-AC-014 | Device is offline | Deterministic conversion works |
| FX-AC-015 | Optional model unavailable | Deterministic engine still works |
| FX-AC-016 | Native engine fails | Literal typing remains usable |
| FX-AC-017 | Suggestions disabled | No conversion suggestions |
| FX-AC-018 | Personalization disabled | No personal corrections stored |
| FX-AC-019 | User clears personal data | Personal entries are deleted |
| FX-AC-020 | Editor cannot safely replace composition | Fall back to ordinary typing |

## 15. Definition of done

The Android MVP is complete when:
- The app installs and the keyboard can be enabled.
- Ordinary text entry works.
- The Rust engine generates Egyptian Arabic candidates for supported Franco input.
- Suggestions do not replace text automatically.
- Candidate selection safely replaces only the tracked composing span.
- Mixed English/Arabic and protected spans are handled conservatively.
- Sensitive fields suppress conversion and personalization.
- Deterministic conversion works offline.
- The keyboard remains usable when conversion fails.
- Settings and privacy controls work.
- Core and Android acceptance tests pass.
- Supported Android versions and known editor limitations are documented.

## 16. Rules for implementation agents

- Treat this document as the source of truth for MVP scope and behavior.
- Build Android only.
- Do not add a backend, cloud service or cloud LLM.
- Do not implement automatic text replacement.
- Do not store or log typed messages.
- Do not put conversion logic in Android UI classes or JNI.
- Do not add abstractions/modules without a concrete need.
- Prefer the simplest implementation that satisfies these requirements.
- Keep the project buildable and testable as changes are made.
- When unclear, preserve the user's text and do not convert.
- If a requested change conflicts with this specification, ask for product-owner confirmation.
- Update this specification only when a product behavior or scope change is approved.

## 17. Deferred ideas

These are not MVP work:
- Windows, Linux, macOS and iOS.
- Native desktop input methods.
- Cloud accounts and dictionary sync.
- Cloud LLM conversion.
- English semantic translation.
- Voice input.
- Advanced AI rewriting.
- Additional Arabic dialects.
- Advanced personalization/model training.
- Extensive themes and customization.
- Monetization.

---

**End of specification.**
