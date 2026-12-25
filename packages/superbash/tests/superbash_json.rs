//! `.superbash.json` の fixture（tests/fixtures/superbash-json）と、型・version の選択・正規化・schema の突合。
//! 試験の一覧は tests/fixtures/superbash-json/README.md と cases.json。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;
use superbash::config::ToolConfig;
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

/// schema だけで拒める種類（形）。それ以外（重複・参照・選択・予約語）は schema を通り、superbash が拒む。
const STRUCTURAL: [&str; 11] = [
    "parse",
    "unknown-field",
    "empty-manifest",
    "empty-toolset",
    "empty-commands",
    "invalid-version",
    "invalid-tool-name",
    "invalid-path",
    "invalid-sandbox",
    "invalid-sha",
    "invalid-command",
];

#[test]
fn schema_accepts_valid_and_rejects_structural_invalid() {
    let c = cases();
    let mut files: BTreeSet<&str> = c.valid.iter().map(|v| v.file.as_str()).collect();
    files.extend(c.invalid.iter().map(|i| i.file.as_str()));
    let out = std::process::Command::new("node")
        .arg(root().join("tests/support/schema-check.mjs"))
        .arg(root().join("../../superbash.schema.json"))
        .args(files.iter().map(|f| dir().join(f)))
        .output()
        .expect("node を起動できない");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let res: BTreeMap<String, bool> = serde_json::from_slice(&out.stdout).unwrap();
    let ok = |f: &str| res[dir().join(f).to_str().unwrap()];
    let mut bad = Vec::new();
    for v in &c.valid {
        if !ok(&v.file) {
            bad.push(format!("{}: 正例が schema に通らない", v.file));
        }
    }
    for i in c.invalid.iter().filter(|i| i.file.starts_with("invalid/")) {
        let structural = STRUCTURAL.contains(&i.code.as_str());
        if structural && ok(&i.file) {
            bad.push(format!(
                "{}: 形の誤り（{}）が schema に通ってしまう",
                i.file, i.code
            ));
        }
        if !structural && !ok(&i.file) {
            bad.push(format!(
                "{}: 意味の誤り（{}）だけのはずが schema で落ちる",
                i.file, i.code
            ));
        }
    }
    report(bad);
}

#[test]
fn schema_reuses_toolconfig_definitions_and_has_no_named_toolset() {
    let load = |name: &str| -> Value {
        serde_json::from_str(&fs::read_to_string(root().join("../..").join(name)).unwrap()).unwrap()
    };
    let new = load("superbash.schema.json");
    let old = load("toolconfig.schema.json");
    for k in ["sandbox", "subcommand", "subspec", "spec", "in", "out"] {
        assert_eq!(new["definitions"][k], old["definitions"][k], "{k}");
    }
    // command は tool が省ける事だけが違う
    let (nc, oc) = (
        &new["definitions"]["command"],
        &old["definitions"]["command"],
    );
    assert_eq!(nc["required"], serde_json::json!(["name"]));
    assert_eq!(nc["anyOf"], oc["anyOf"]);
    // key の順は見ない（serde_json は preserve_order で書いた順を保つ）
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
    assert_eq!(keys(nc), keys(oc));
    // 最上位は配列。version 要素に name は無く、toolset は tool の配列
    assert_eq!(new["type"], "array");
    let version = &new["definitions"]["version"];
    assert_eq!(
        keys(version),
        ["description", "owner", "toolset", "version"]
    );
    assert_eq!(version["additionalProperties"], false);
    assert_eq!(version["properties"]["toolset"]["type"], "array");
    assert_eq!(
        keys(&new["definitions"]["tool"]),
        ["commands", "entry", "module", "name", "sandbox", "sha"]
    );
}
