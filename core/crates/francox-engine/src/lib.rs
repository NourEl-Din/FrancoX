//! FrancoX core: deterministic, offline Egyptian Franco -> Egyptian Arabic
//! candidate generation. Platform-independent; performs no I/O and no
//! logging. Candidates are suggestions only; callers must never apply them
//! without explicit user selection.

mod decode;
mod lexicon;
mod protected;
mod rank;
mod rules;
mod tokenize;
mod types;
mod validate;

pub use types::{
    Candidate, DataError, Diagnostics, EngineError, Request, Response, Scope, Status,
    MAX_CANDIDATES, MAX_INPUT_SCALARS, TARGET_LOCALE,
};

use decode::Decoder;
use lexicon::Lexicon;
use rules::Rules;

const LEXICON_JSON: &str = include_str!("../../../../data/lexicon/ar-EG.json");
const RULES_JSON: &str = include_str!("../../../../data/rules/franco.json");

pub struct Engine {
    lexicon: Lexicon,
    rules: Rules,
    version: String,
}

impl Engine {
    /// Creates an engine from the shipped (embedded) lexicon and rules.
    pub fn new() -> Result<Self, DataError> {
        Self::from_data(LEXICON_JSON, RULES_JSON)
    }

    pub fn from_data(lexicon_json: &str, rules_json: &str) -> Result<Self, DataError> {
        let lexicon = Lexicon::from_json(lexicon_json)?;
        let rules = Rules::from_json(rules_json)?;
        let version = format!(
            "{}+lex.{}+rules.{}",
            env!("CARGO_PKG_VERSION"),
            lexicon.version,
            rules.version
        );
        Ok(Self {
            lexicon,
            rules,
            version,
        })
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn convert(&self, req: &Request) -> Response {
        let mut resp = Response {
            request_id: req.request_id,
            candidates: Vec::new(),
            status: Status::NoConversion,
            engine_version: self.version.clone(),
            diagnostics: Diagnostics::default(),
        };
        if let Err(e) = validate::validate(req) {
            resp.status = Status::Error(e);
            return resp;
        }

        let text = req.text.as_str();
        let tokens = tokenize::tokenize(text);
        let decoder = Decoder {
            lexicon: &self.lexicon,
            rules: &self.rules,
        };
        let segments = match req.scope {
            Scope::Word => decoder.decode_word(text, &tokens),
            Scope::Phrase => decoder.decode_phrase(text, &tokens),
        };
        // Lone one-character conversions (`w` -> و) are noise (§5.3); they
        // only appear alongside a real word.
        if !segments
            .iter()
            .any(|s| !s.options.is_empty() && s.end - s.start >= 2)
        {
            return resp;
        }

        // Every option is Arabic replacing a Latin span, so no candidate
        // can equal the input.
        resp.candidates = rank::top_candidates(text, &segments, req.max_candidates)
            .into_iter()
            .enumerate()
            .map(|(i, (text, score))| Candidate {
                text,
                rank: i + 1,
                score,
            })
            .collect();
        if !resp.candidates.is_empty() {
            resp.status = Status::Ok;
        }
        resp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        Engine::new().expect("shipped data must load")
    }

    #[test]
    fn shipped_data_loads_and_version_is_reported() {
        let e = engine();
        let r = e.convert(&Request::new(7, "ana", Scope::Word));
        assert_eq!(r.request_id, 7);
        assert_eq!(r.engine_version, e.version());
        assert!(e.version().contains("+lex.") && e.version().contains("+rules."));
        assert!(!r.diagnostics.model_used);
    }

    #[test]
    fn errors_return_no_candidates() {
        let e = engine();
        let r = e.convert(&Request::new(1, "ana ".repeat(200), Scope::Phrase));
        assert_eq!(r.status, Status::Error(EngineError::OversizedInput));
        assert!(r.candidates.is_empty());

        let mut req = Request::new(2, "ana", Scope::Word);
        req.max_candidates = 0;
        assert_eq!(
            e.convert(&req).status,
            Status::Error(EngineError::InvalidRange)
        );
    }

    #[test]
    fn respects_max_candidates_and_ranks_from_one() {
        let e = engine();
        let mut req = Request::new(1, "enta", Scope::Word);
        req.max_candidates = 1;
        let r = e.convert(&req);
        assert_eq!(r.candidates.len(), 1);
        assert_eq!(r.candidates[0].rank, 1);
    }

    #[test]
    fn word_scope_rejects_multiple_words_and_fragments() {
        let e = engine();
        for t in ["ana 3ayz", "a", "w", "", "   "] {
            assert_eq!(
                e.convert(&Request::new(1, t, Scope::Word)).status,
                Status::NoConversion,
                "{t:?}"
            );
        }
    }
}
