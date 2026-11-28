use crate::types::{EngineError, Request, MAX_CANDIDATES, MAX_INPUT_SCALARS, TARGET_LOCALE};

pub fn validate(req: &Request) -> Result<(), EngineError> {
    if req.target_locale != TARGET_LOCALE {
        return Err(EngineError::UnsupportedLocale);
    }
    if !(1..=MAX_CANDIDATES).contains(&req.max_candidates) {
        return Err(EngineError::InvalidRange);
    }
    if req.text.chars().count() > MAX_INPUT_SCALARS {
        return Err(EngineError::OversizedInput);
    }
    if req.text.contains('\0') {
        return Err(EngineError::InvalidInput);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Scope;

    fn req(text: &str) -> Request {
        Request::new(1, text, Scope::Phrase)
    }

    #[test]
    fn accepts_normal_and_empty_input() {
        assert_eq!(validate(&req("ana 3ayz")), Ok(()));
        assert_eq!(validate(&req("")), Ok(()));
    }

    #[test]
    fn length_limit_counts_unicode_scalars() {
        assert_eq!(validate(&req(&"ع".repeat(512))), Ok(()));
        assert_eq!(
            validate(&req(&"ع".repeat(513))),
            Err(EngineError::OversizedInput)
        );
    }

    #[test]
    fn rejects_bad_locale_and_range() {
        let mut r = req("ana");
        r.target_locale = "ar-SA".into();
        assert_eq!(validate(&r), Err(EngineError::UnsupportedLocale));

        for bad in [0, 4] {
            let mut r = req("ana");
            r.max_candidates = bad;
            assert_eq!(validate(&r), Err(EngineError::InvalidRange));
        }
    }

    #[test]
    fn rejects_nul() {
        assert_eq!(validate(&req("a\0b")), Err(EngineError::InvalidInput));
    }
}
