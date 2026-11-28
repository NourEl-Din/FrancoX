//! Centralized, data-driven Franco context rules (data/rules/franco.json).

use serde::Deserialize;

use crate::types::DataError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RulesFile {
    version: String,
    article: ArticleFile,
    elongation: ElongationFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArticleFile {
    franco: Vec<String>,
    #[serde(default)]
    attached: Vec<String>,
    arabic: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ElongationFile {
    min_run: usize,
}

#[derive(Debug, Clone)]
pub struct Rules {
    pub version: String,
    /// Franco spellings of the definite article (`el`, `al`, ...), lowercase.
    pub article_franco: Vec<String>,
    /// Subset of `article_franco` that may also be written glued to the
    /// word (`elgam3a`). Kept narrow: `al`+word collides with English
    /// (`albeit`).
    pub article_attached: Vec<String>,
    /// Arabic definite article prefix (`ال`).
    pub article_arabic: String,
    /// Runs of this many identical characters are treated as elongation
    /// (`3ayzzz` -> `3ayz`) when an exact lexicon lookup fails.
    pub elongation_min_run: usize,
}

impl Rules {
    pub fn from_json(json: &str) -> Result<Self, DataError> {
        let f: RulesFile =
            serde_json::from_str(json).map_err(|e| DataError(format!("rules: {e}")))?;
        if f.version.trim().is_empty() {
            return Err(DataError("rules: empty version".into()));
        }
        if f.article.franco.is_empty()
            || f.article
                .franco
                .iter()
                .any(|a| a.is_empty() || !a.chars().all(|c| c.is_ascii_lowercase()))
        {
            return Err(DataError(
                "rules: article.franco must be non-empty lowercase ASCII".into(),
            ));
        }
        if !f
            .article
            .attached
            .iter()
            .all(|a| f.article.franco.contains(a))
        {
            return Err(DataError(
                "rules: article.attached must be a subset of article.franco".into(),
            ));
        }
        if f.article.arabic.is_empty() {
            return Err(DataError("rules: empty article.arabic".into()));
        }
        if f.elongation.min_run < 3 {
            return Err(DataError("rules: elongation.min_run must be >= 3".into()));
        }
        Ok(Self {
            version: f.version,
            article_franco: f.article.franco,
            article_attached: f.article.attached,
            article_arabic: f.article.arabic,
            elongation_min_run: f.elongation.min_run,
        })
    }

    pub fn is_article(&self, word_lower: &str) -> bool {
        self.article_franco.iter().any(|a| a == word_lower)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_rules() {
        assert!(Rules::from_json("{}").is_err());
        assert!(Rules::from_json(
            r#"{"version":"1","article":{"franco":["EL"],"arabic":"ال"},"elongation":{"min_run":3}}"#
        )
        .is_err());
        assert!(Rules::from_json(
            r#"{"version":"1","article":{"franco":["el"],"arabic":"ال"},"elongation":{"min_run":2}}"#
        )
        .is_err());
    }
}
