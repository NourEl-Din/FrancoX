//! Runs the versioned golden cases in data/golden-tests against the
//! shipped engine data.

use francox_engine::{Engine, Request, Scope, Status};
use serde::Deserialize;

const GOLDEN_V1: &str = include_str!("../../../../data/golden-tests/v1.json");

#[derive(Deserialize)]
struct GoldenFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    #[allow(dead_code)]
    category: String,
    scope: String,
    input: String,
    #[serde(default = "default_expect")]
    expect: String,
    expected_top: Option<String>,
    accepted: Option<Vec<String>>,
    min_candidates: Option<usize>,
    #[serde(default)]
    preserved: Vec<String>,
    #[allow(dead_code)]
    notes: Option<String>,
}

fn default_expect() -> String {
    "ok".into()
}

fn check(engine: &Engine, case: &Case) -> Result<(), String> {
    let scope = match case.scope.as_str() {
        "word" => Scope::Word,
        "phrase" => Scope::Phrase,
        s => return Err(format!("unknown scope {s}")),
    };
    let resp = engine.convert(&Request::new(1, case.input.clone(), scope));
    let texts: Vec<&str> = resp.candidates.iter().map(|c| c.text.as_str()).collect();

    match case.expect.as_str() {
        "no_conversion" => {
            return if resp.status == Status::NoConversion && texts.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "expected no_conversion, got {:?} {texts:?}",
                    resp.status
                ))
            };
        }
        "ok" => {}
        e => return Err(format!("unknown expect {e}")),
    }

    if resp.status != Status::Ok || texts.is_empty() {
        return Err(format!("expected ok, got {:?}", resp.status));
    }
    if let Some(top) = &case.expected_top {
        if texts[0] != top {
            return Err(format!("top: expected {top:?}, got {texts:?}"));
        }
    }
    if let Some(accepted) = &case.accepted {
        if !accepted.iter().any(|a| a == texts[0]) {
            return Err(format!("top {:?} not in accepted {accepted:?}", texts[0]));
        }
    }
    if let Some(min) = case.min_candidates {
        if texts.len() < min {
            return Err(format!("expected >= {min} candidates, got {texts:?}"));
        }
    }
    for p in &case.preserved {
        if let Some(t) = texts.iter().find(|t| !t.contains(p.as_str())) {
            return Err(format!("{p:?} not preserved in {t:?}"));
        }
    }
    for (i, c) in resp.candidates.iter().enumerate() {
        if c.rank != i + 1 {
            return Err("ranks must be 1..n".into());
        }
    }
    Ok(())
}

#[test]
fn golden_v1() {
    let engine = Engine::new().expect("shipped data must load");
    let file: GoldenFile = serde_json::from_str(GOLDEN_V1).expect("golden file must parse");
    assert!(!file.cases.is_empty());

    let failures: Vec<String> = file
        .cases
        .iter()
        .filter_map(|c| check(&engine, c).err().map(|e| format!("{}: {e}", c.id)))
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} golden cases failed:\n{}",
        failures.len(),
        file.cases.len(),
        failures.join("\n")
    );
}

#[test]
fn output_is_deterministic() {
    let a = Engine::new().unwrap();
    let b = Engine::new().unwrap();
    let file: GoldenFile = serde_json::from_str(GOLDEN_V1).unwrap();
    for case in &file.cases {
        for scope in [Scope::Word, Scope::Phrase] {
            let req = Request::new(1, case.input.clone(), scope);
            assert_eq!(a.convert(&req), b.convert(&req), "{}", case.id);
            assert_eq!(a.convert(&req), a.convert(&req), "{}", case.id);
        }
    }
}
