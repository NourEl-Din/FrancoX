use std::fmt;

pub const TARGET_LOCALE: &str = "ar-EG";
pub const MAX_INPUT_SCALARS: usize = 512;
pub const MAX_CANDIDATES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The active word only.
    Word,
    /// The active composing phrase, offered at a word boundary.
    Phrase,
}

/// One conversion request. `text` must be only the active composing text,
/// never the full editor contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub request_id: u64,
    pub text: String,
    pub target_locale: String,
    pub scope: Scope,
    pub max_candidates: usize,
}

impl Request {
    pub fn new(request_id: u64, text: impl Into<String>, scope: Scope) -> Self {
        Self {
            request_id,
            text: text.into(),
            target_locale: TARGET_LOCALE.to_string(),
            scope,
            max_candidates: MAX_CANDIDATES,
        }
    }
}

/// A ranked candidate. `score` is an internal ranking weight, not a
/// probability, and must never be shown in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub text: String,
    pub rank: usize,
    pub score: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    NoConversion,
    Error(EngineError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Diagnostics {
    pub model_used: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub request_id: u64,
    pub candidates: Vec<Candidate>,
    pub status: Status,
    pub engine_version: String,
    pub diagnostics: Diagnostics,
}

/// Request-level errors. These never carry source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    InvalidInput,
    OversizedInput,
    UnsupportedLocale,
    InvalidRange,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            EngineError::InvalidInput => "invalid input",
            EngineError::OversizedInput => "input exceeds maximum length",
            EngineError::UnsupportedLocale => "unsupported target locale",
            EngineError::InvalidRange => "max_candidates out of range",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for EngineError {}

/// Shipped rules/lexicon data failed to load or validate. The message
/// describes the data problem; it never contains user text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataError(pub String);

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid engine data: {}", self.0)
    }
}

impl std::error::Error for DataError {}
