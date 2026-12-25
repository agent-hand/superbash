mod common;

use common::*;
use superbash::prepared::PreparedToolset;

fn prepared(sb: &Sandbox) -> PreparedToolset {
    prepared_fixture(sb, &fixture())
}

fn run(
    sb: &Sandbox,
    pt: &PreparedToolset,
    name: &str,
    args: &str,
) -> (Vec<String>, std::process::Output) {
    let out = sb.wrapper(pt, None, &[name, args]);
    let argv = std::str::from_utf8(&out.stdout)
        .ok()
        .and_then(|s| serde_json::from_str(s.trim()).ok())
        .unwrap_or_default();
    (argv, out)
}

#[test]
fn argv_is_built_by_spec_in_and_special_values_stay_one_arg() {
    let sb = Sandbox::new("wrapper");
    let pt = prepared(&sb);

    // 設計 3.3 の例
    let (argv, out) = run(&sb, &pt, "lint", r#"{"fix":true,"target":"src"}"#);
    assert_eq!(
        argv,
        ["check", "--fix", "--", "src"],
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 3.3 の例の command 名は lint-cli: bin は tool 名で入っている
    let (argv, _) = run(&sb, &pt, "lint", r#"{}"#);
    assert_eq!(argv, ["check"]);
    let (argv, _) = run(&sb, &pt, "lint", r#"{"fix":false}"#);
    assert_eq!(argv, ["check"]);
    // 同じ tool の別の command
    let (argv, _) = run(&sb, &pt, "lint-list", "{}");
    assert_eq!(argv, ["list"]);
    // options は定義の順、string・number は flag と値の 2 引数、positionals は定義の順
    let (argv, _) = run(
        &sb,
        &pt,
        "count",
        r#"{"more":"m","text":"t","label":"L","limit":5}"#,
    );
    assert_eq!(
        argv,
        ["tally", "--limit", "5", "--label", "L", "--", "t", "m"]
    );

    for v in ["a b", "--x", ";ls", "$(id)", "`id`", "a'b", "*", "x\"y"] {
        let args = serde_json::json!({ "target": v, "fix": true }).to_string();
        let (argv, out) = run(&sb, &pt, "lint", &args);
        assert_eq!(
            argv,
            ["check", "--fix", "--", v],
            "value {v:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        // 値は option の値としても 1 引数のまま
        let args = serde_json::json!({ "label": v, "text": v }).to_string();
        let (argv, _) = run(&sb, &pt, "count", &args);
        assert_eq!(argv, ["tally", "--label", v, "--", v], "value {v:?}");
    }
}

#[test]
fn bad_calls_fail_with_usage_exit_code() {
    let sb = Sandbox::new("wrapper-bad");
    let pt = prepared(&sb);
    for (name, args) in [
        ("nope", "{}"),
        ("lint", r#"{"unknown":1}"#),
        ("count", "{}"),
        ("count", r#"{"text":1}"#),
        ("lint", "not json"),
    ] {
        let (_, out) = run(&sb, &pt, name, args);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{name} {args}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty());
    }
}
