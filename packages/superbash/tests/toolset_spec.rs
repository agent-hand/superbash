//! toolset 指定の記法判別の fixture 駆動テスト（TS-B #27 小項目 1.1）。
//! 期待値は tests/fixtures/toolset-spec/cases.json にあり、実装ではなく doc の規則と契約から決めた物。

use std::collections::HashSet;

use serde_json::Value;
use superbash::toolset_spec::{ToolsetSpec, parse_toolset_spec};

const CASES: &str = include_str!("fixtures/toolset-spec/cases.json");

fn load() -> Vec<Value> {
    let v: Value = serde_json::from_str(CASES).expect("cases.json が JSON として不正");
    v.as_array().expect("cases.json は配列").clone()
}

fn input_of(case: &Value) -> &str {
    case["input"].as_str().expect("input は文字列")
}

/// 食い違いがあれば説明を返す。
fn mismatch(case: &Value) -> Option<String> {
    let input = input_of(case);
    let expect = &case["expect"];
    let kind = expect["kind"].as_str().unwrap_or("?");
    let actual = parse_toolset_spec(input);
    let ok = match (kind, &actual) {
        (
            "github",
            Ok(ToolsetSpec::GitHub {
                owner,
                repo,
                version,
            }),
        ) => {
            expect["owner"].as_str() == Some(owner.as_str())
                && expect["repo"].as_str() == Some(repo.as_str())
                && expect["version"].as_str() == version.as_deref()
        }
        // 旧記法は書いたまま。`npm:` だけは接頭辞を外すので、期待値に `spec` を書く。
        ("legacy", Ok(ToolsetSpec::Legacy(s))) => s == expect["spec"].as_str().unwrap_or(input),
        ("error", Err(e)) => expect["error"].as_str() == Some(e.kind.as_str()),
        _ => false,
    };
    if ok {
        None
    } else {
        Some(format!(
            "input={input:?}\n    期待={expect}\n    実際={actual:?}\n    note={}",
            case["note"].as_str().unwrap_or("")
        ))
    }
}

#[test]
fn all_cases_match_expectations() {
    let cases = load();
    let failures: Vec<String> = cases.iter().filter_map(mismatch).collect();
    assert!(
        failures.is_empty(),
        "{}/{} 件が食い違い:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn inputs_are_unique() {
    let cases = load();
    let mut seen = HashSet::new();
    let dups: Vec<&str> = cases
        .iter()
        .map(input_of)
        .filter(|i| !seen.insert(*i))
        .collect();
    assert!(dups.is_empty(), "input が重複: {dups:?}");
}

#[test]
fn fixture_covers_every_category() {
    let cases = load();
    assert!(cases.len() >= 40, "case が少ない: {}", cases.len());
    let count = |k: &str| cases.iter().filter(|c| c["expect"]["kind"] == k).count();
    assert!(count("github") >= 1, "github が無い");
    assert!(count("legacy") >= 1, "legacy が無い");
    assert!(count("error") >= 1, "error が無い");
    for kind in ["empty", "ambiguous", "unsupported_service", "invalid"] {
        let n = cases
            .iter()
            .filter(|c| c["expect"]["error"] == kind)
            .count();
        assert!(n >= 1, "error kind {kind} が無い");
    }
    for c in &cases {
        let k = c["expect"]["kind"].as_str().unwrap_or("");
        assert!(
            ["github", "legacy", "error"].contains(&k),
            "未知の expect.kind: {:?}",
            input_of(c)
        );
        assert!(
            c["note"].as_str().is_some_and(|n| !n.is_empty()),
            "note が無い: {:?}",
            input_of(c)
        );
    }
}

#[test]
fn legacy_keeps_input_string_exactly() {
    let cases = load();
    let mut checked = 0;
    for c in cases.iter().filter(|c| c["expect"]["kind"] == "legacy") {
        let input = input_of(c);
        match parse_toolset_spec(input) {
            Ok(ToolsetSpec::Legacy(s)) => {
                // `npm:` だけは接頭辞を外すので、期待値の `spec` と比べる（他は入力のまま）
                let want = c["expect"]["spec"].as_str().unwrap_or(input);
                assert_eq!(s, want, "Legacy の文字列が期待と違う");
                assert!(
                    want == input || input.to_ascii_lowercase().starts_with("npm:"),
                    "spec を書けるのは npm: の case だけ: {input:?}"
                );
                checked += 1;
            }
            other => {
                eprintln!("（legacy 期待だが別結果: {input:?} -> {other:?}。all_cases で報告）")
            }
        }
    }
    assert!(checked >= 1, "Legacy が 1 件も確認できない");
}
