//! 定義側の fixture（tests/fixtures/superbash-json）の型・version の選択・正規化と、
//! 利用側の schema（superbash.schema.json）と `consumer` の parser の突合。
//! 試験の一覧は tests/fixtures/superbash-json/README.md と cases.json。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;
use superbash::config::ToolConfig;
use superbash::consumer::{ConsumerErrorCode, ConsumerManifest};
use superbash::manifest::Manifest;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn dir() -> PathBuf {
    root().join("tests/fixtures/superbash-json")
}

fn read(rel: &str) -> String {
    fs::read_to_string(dir().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[derive(Deserialize)]
struct Cases {
    valid: Vec<ValidCase>,
    invalid: Vec<InvalidCase>,
}

#[derive(Deserialize)]
struct ValidCase {
    file: String,
    name: String,
    select: Option<String>,
    selected: String,
    expected: String,
}

#[derive(Deserialize)]
struct InvalidCase {
    file: String,
    select: Option<String>,
    code: String,
}

#[derive(Deserialize)]
struct Expected {
    toolconfig: ToolConfig,
    shas: BTreeMap<String, String>,
}

fn cases() -> Cases {
    serde_json::from_str(&read("cases.json")).unwrap()
}

/// 失敗を全部集めてから出す（1 件ずつ直さずに済む）。
fn report(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} 件\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn valid_cases_select_and_normalize_to_expected() {
    let c = cases();
    assert!(c.valid.len() >= 10, "正例が少なすぎる");
    let mut bad = Vec::new();
    for v in &c.valid {
        let id = format!("{} select={:?}", v.file, v.select);
        let n = match Manifest::parse(&read(&v.file))
            .and_then(|m| m.normalize(&v.name, v.select.as_deref()))
        {
            Ok(n) => n,
            Err(e) => {
                bad.push(format!("{id}: {e}"));
                continue;
            }
        };
        let exp: Expected = serde_json::from_str(&read(&v.expected)).unwrap();
        if n.version != v.selected {
            bad.push(format!(
                "{id}: 選ばれた版 {} / 期待 {}",
                n.version, v.selected
            ));
        }
        if n.shas != exp.shas {
            bad.push(format!("{id}: shas {:?} / 期待 {:?}", n.shas, exp.shas));
        }
        // 文字列で比べる（options・positionals・commands の順も見る）。省略と既定値の差は両方を同じ型に通して消す。
        let got = serde_json::to_string(&n.config).unwrap();
        let want = serde_json::to_string(&exp.toolconfig).unwrap();
        if got != want {
            bad.push(format!(
                "{id}: toolconfig が期待値と違う\n  got  {got}\n  want {want}"
            ));
        }
        // 内部 manifest の文字列は、既存の型でそのまま読み戻せる
        let back: ToolConfig = serde_json::from_str(&n.toolconfig_json().unwrap()).unwrap();
        if serde_json::to_string(&back).unwrap() != got {
            bad.push(format!("{id}: 内部 manifest を読み戻すと変わる"));
        }
    }
    report(bad);
}

#[test]
fn invalid_cases_fail_with_expected_code() {
    let c = cases();
    let mut bad = Vec::new();
    let mut seen = BTreeSet::new();
    for i in &c.invalid {
        let id = format!("{} select={:?}", i.file, i.select);
        seen.insert(i.code.as_str());
        match Manifest::parse(&read(&i.file))
            .and_then(|m| m.normalize("fixture-toolset", i.select.as_deref()))
        {
            Ok(n) => bad.push(format!(
                "{id}: 通ってしまった（版 {}）。期待 {}",
                n.version, i.code
            )),
            Err(e) if e.code.as_str() != i.code => bad.push(format!("{id}: 期待 {} / {e}", i.code)),
            Err(_) => {}
        }
    }
    for code in [
        "parse",
        "unknown-field",
        "empty-manifest",
        "empty-toolset",
        "empty-commands",
        "invalid-version",
        "duplicate-version",
        "version-not-found",
        "no-default-version",
        "invalid-tool-name",
        "duplicate-tool",
        "invalid-path",
        "invalid-sandbox",
        "invalid-sha",
        "tool-mismatch",
        "duplicate-command",
        "invalid-command",
        "reserved-help",
    ] {
        if !seen.contains(code) {
            bad.push(format!("異常例に {code} が 1 件も無い"));
        }
    }
    report(bad);
}

#[test]
fn every_fixture_file_is_listed_in_cases() {
    let c = cases();
    let mut listed: BTreeSet<String> = c.valid.iter().map(|v| v.file.clone()).collect();
    listed.extend(c.valid.iter().map(|v| v.expected.clone()));
    listed.extend(c.invalid.iter().map(|i| i.file.clone()));
    let mut bad = Vec::new();
    for sub in ["valid", "invalid", "expected"] {
        for e in fs::read_dir(dir().join(sub)).unwrap() {
            let rel = format!("{sub}/{}", e.unwrap().file_name().to_string_lossy());
            if !listed.contains(&rel) {
                bad.push(format!("cases.json に無い: {rel}"));
            }
        }
    }
    report(bad);
}

/// 利用側の schema（`superbash.schema.json`）と `consumer` の parser を同じ入力で突き合わせる 1 件。
/// `schema`: schema が通すか。`code`: parser の結果（None は通る）。
struct SchemaCase {
    text: String,
    schema: bool,
    code: Option<ConsumerErrorCode>,
}

fn one(tool: &str) -> String {
    format!(r#"[{{"version":"1.0.0","toolset":[{tool}]}}]"#)
}

fn schema_cases() -> Vec<SchemaCase> {
    use ConsumerErrorCode as C;
    let mut v = Vec::new();
    let mut add = |text: String, schema: bool, code: Option<C>| {
        v.push(SchemaCase { text, schema, code });
    };
    let t = r#"{"name":"a","source":"o@r"}"#;

    // 正例
    add(one(t), true, None);
    add(
        r#"[
          {"version":"1.0.0","toolset":[{"name":"macbuild","source":"agent-hand@superbash","path":"packages/commands"}]},
          {"version":"v1.2.0","description":"d","owner":{"team":"x"},"toolset":[
            {"name":"macbuild","source":"agent-hand@superbash","path":"packages/commands"},
            {"name":"other","source":"someone@tools"}]},
          {"version":"2.0.0-rc.1","toolset":[{"name":"next","source":"someone@next"}]},
          {"version":"nightly","toolset":[{"name":"n","source":"someone@nightly"}]}
        ]"#
        .to_string(),
        true,
        None,
    );

    // 形の誤り（schema も parser も拒む）
    add("{".into(), false, Some(C::Parse));
    add("{}".into(), false, Some(C::Parse));
    add("[]".into(), false, Some(C::EmptyManifest));
    add(
        r#"[{"version":"1.0.0","toolset":[]}]"#.into(),
        false,
        Some(C::EmptyToolset),
    );
    add(r#"[{"version":"1.0.0"}]"#.into(), false, Some(C::Parse));
    add(
        format!(r#"[{{"version":"","toolset":[{t}]}}]"#),
        false,
        Some(C::InvalidVersion),
    );
    add(
        format!(r#"[{{"version":"1.0.0","x":1,"toolset":[{t}]}}]"#),
        false,
        Some(C::UnknownField),
    );
    for source in [
        "",
        "github:o/r",
        "./local",
        "o@r@1.0.0",
        "https://github.com/o/r",
    ] {
        add(
            one(&format!(r#"{{"name":"a","source":"{source}"}}"#)),
            false,
            Some(C::InvalidSource),
        );
    }
    for path in ["", "/abs", "../x", "a/../b", "a//b", "a/", "./a", "a\\\\b"] {
        add(
            one(&format!(r#"{{"name":"a","source":"o@r","path":"{path}"}}"#)),
            false,
            Some(C::InvalidPath),
        );
    }
    add(
        one(r#"{"name":"a","source":"o@r","path":1}"#),
        false,
        Some(C::InvalidPath),
    );
    for name in ["", "../a", "a/b", ".a", "a b"] {
        add(
            one(&format!(r#"{{"name":"{name}","source":"o@r"}}"#)),
            false,
            Some(C::InvalidName),
        );
    }
    add(one(r#"{"source":"o@r"}"#), false, Some(C::Parse));
    add(one(r#"{"name":"a"}"#), false, Some(C::Parse));
    add(
        one(r#"{"name":"a","source":"o@r","ref":"main"}"#),
        false,
        Some(C::UnknownField),
    );

    // 旧の形（command の詳細）は schema も parser も拒む
    for key in ["entry", "module", "sandbox", "sha", "commands"] {
        add(
            one(&format!(r#"{{"name":"a","source":"o@r","{key}":"x"}}"#)),
            false,
            Some(C::LegacySchema),
        );
    }
    add(
        one(r#"{"name":"a","entry":"run.js","commands":[]}"#),
        false,
        Some(C::LegacySchema),
    );

    // 意味の誤り（schema は通し、parser だけが拒む）
    add(
        one(r#"{"name":"a","source":"o@r"},{"name":"a","source":"o@s"}"#),
        true,
        Some(C::DuplicateName),
    );
    add(
        format!(
            r#"[{{"version":"1.0.0","toolset":[{t}]}},{{"version":"v1.0.0","toolset":[{t}]}}]"#
        ),
        true,
        Some(C::DuplicateVersion),
    );
    v
}

#[test]
fn schema_and_consumer_parser_agree_on_the_reference_form() {
    let cases = schema_cases();
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR")).join("superbash-json-schema");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let files: Vec<PathBuf> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let p = tmp.join(format!("{i:03}.json"));
            fs::write(&p, &c.text).unwrap();
            p
        })
        .collect();
    let out = std::process::Command::new("node")
        .arg(root().join("tests/support/schema-check.mjs"))
        .arg(root().join("../../superbash.schema.json"))
        .args(&files)
        .output()
        .expect("node を起動できない");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let res: BTreeMap<String, bool> = serde_json::from_slice(&out.stdout).unwrap();
    let mut bad = Vec::new();
    for (c, f) in cases.iter().zip(&files) {
        let got = res[f.to_str().unwrap()];
        if got != c.schema {
            bad.push(format!("schema が {} / 期待 {}: {}", got, c.schema, c.text));
        }
        let parsed = ConsumerManifest::parse(&c.text).err().map(|e| e.code);
        if parsed != c.code {
            bad.push(format!(
                "parser が {:?} / 期待 {:?}: {}",
                parsed, c.code, c.text
            ));
        }
        // schema が拒む物を parser が通す事は無い（逆は意味の誤りだけ）
        if !got && parsed.is_none() {
            bad.push(format!("schema が拒む物を parser が通す: {}", c.text));
        }
    }
    let _ = fs::remove_dir_all(&tmp);
    report(bad);
}

#[test]
fn schema_holds_only_references_and_no_command_details() {
    let schema: Value = serde_json::from_str(
        &fs::read_to_string(root().join("../../superbash.schema.json")).unwrap(),
    )
    .unwrap();
    let keys = |v: &Value| -> Vec<String> {
        let mut k: Vec<String> = v["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        k.sort();
        k
    };
    // 最上位は version の配列。command の詳細を置く definitions は無い
    assert_eq!(schema["type"], "array");
    assert_eq!(schema["minItems"], 1);
    assert!(schema.get("definitions").is_none());
    let version = &schema["items"];
    assert_eq!(
        keys(version),
        ["description", "owner", "toolset", "version"]
    );
    assert_eq!(
        version["required"],
        serde_json::json!(["version", "toolset"])
    );
    assert_eq!(version["additionalProperties"], false);
    // toolset の要素は参照（name・source・path）だけ
    let toolset = &version["properties"]["toolset"];
    assert_eq!(toolset["type"], "array");
    assert_eq!(toolset["minItems"], 1);
    let tool = &toolset["items"];
    assert_eq!(keys(tool), ["name", "path", "source"]);
    assert_eq!(tool["required"], serde_json::json!(["name", "source"]));
    assert_eq!(tool["additionalProperties"], false);
}
