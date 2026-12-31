//! 初期画面の選択の欄（Issue #183、対象の実装は #182）の独立試験。
//! 範囲: 既存の後続の select と同じ `options`（`value`・`label`）を、初期の manifest（`register.screen.fields`）で
//! 宣言した時の、manifest の正常・不正、初期 HTML の escape・CSP、`register_submit` の選択値・候補外の拒否、
//! text・password の後方互換だけ。新しい MCP の道具・条件分岐の I/F・初期の multiselect は扱わない。
//! 固定しない物（#182 で未確定）: 拒否の文言、必須で無い選択の欄の空文字、空文字の `value` の候補。
//! toolset・登録コマンド・値は全て合成で、外部通信・実認証・secret は使わない。
//! 登録コマンドは、受けた argv と stdin を記録の dir に 1 行ずつ書く。起動の回数はその行数で見る。

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{Client, Sandbox, is_error, start, text};
use rmcp::model::{CallToolRequestParams, CallToolResult, ReadResourceRequestParams};
use serde_json::{Value, json};
use superbash::config::ToolConfig;

/// 候補に無い合成の値の印。結果の文に出ない事を見る。
const SYNTH_OUT: &str = "SYNTH-OUT-183";
/// HTML の特別な文字を含む合成の候補の値。
const TRICKY_VALUE: &str = "q\"x<y&z";

/// 合成の登録コマンド。argv と stdin を `<subcommand>.jsonl` に 1 行で足し、0 で終わる（何も出さない）。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  fs.mkdirSync(RECORD, { recursive: true });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), JSON.stringify({ argv, stdin: buf }) + '\n');
  process.exit(0);
});
"#;

/// 選択の欄を持つ初期画面の欄（正常な形）。
fn select_fields() -> Value {
    json!([
        {
            "name": "kind", "label": "<b>種別</b>", "type": "select", "required": true,
            "options": [
                { "value": "npmjs", "label": "npmjs" },
                { "value": "private-registry", "label": "Private <i>Registry</i>" },
                { "value": TRICKY_VALUE, "label": "Q <i>x</i> & y" }
            ]
        },
        { "name": "url", "label": "URL" },
        {
            "name": "mode", "label": "方式", "type": "select",
            "options": [ { "value": "a", "label": "A" }, { "value": "b", "label": "B" } ]
        },
        { "name": "secret", "label": "秘密", "type": "password" }
    ])
}

/// text・password だけの初期画面の欄（#182 より前からある形）。
fn legacy_fields() -> Value {
    json!([
        { "name": "account", "label": "アカウント", "required": true },
        { "name": "note", "label": "メモ", "type": "text" },
        { "name": "token", "label": "トークン", "type": "password", "description": "合成の値" }
    ])
}

/// 登録を宣言する command `pick` と、送信先の葉 `pick-reg` を持つ合成の toolconfig。
fn config(fields: Value) -> Value {
    json!({
        "name": "register-initial-select-183-tools",
        "description": "初期画面の選択の欄の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            {
                "name": "pick",
                "description": "登録を宣言する合成の command（pick）。",
                "tool": "reg-cli",
                "spec": { "subcommand": "pick", "usage": "reg-cli pick" },
                "register": {
                    "available": true,
                    "screen": { "title": "pick <登録>", "fields": fields },
                    "submit": { "command": "pick-reg" }
                }
            },
            {
                "name": "pick-reg",
                "description": "合成の登録コマンド（pick-reg）。",
                "tool": "reg-cli",
                "spec": { "subcommand": "pick-reg", "usage": "reg-cli pick-reg", "in": { "options": {} } }
            }
        ]
    })
}

fn write_config(dir: &Path, config: &Value) {
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(config).unwrap(),
    )
    .unwrap();
}

/// 合成の toolset を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path, fields: Value) {
    write_config(dir, &config(fields));
    fs::write(
        dir.join("package.json"),
        "{\n  \"name\": \"register-initial-select-183-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    fs::write(&main, LEAF_JS.replace("__RECORD_DIR__", &record_lit)).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 製品の読込みの検査（`ToolConfig::load`）に、`fields` を持つ合成の manifest を通す。
fn load_fields(tag: &str, fields: Value) -> Result<ToolConfig, String> {
    let dir: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("initial-select-183-manifest")
        .join(tag);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    write_config(&dir, &config(fields));
    ToolConfig::load(&dir).map_err(|e| format!("{e:#}"))
}

/// 登録コマンド `sub` の記録（起動 1 回が 1 行）。
fn records(record: &Path, sub: &str) -> Vec<Value> {
    let Ok(s) = fs::read_to_string(record.join(format!("{sub}.jsonl"))) else {
        return Vec::new();
    };
    s.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

async fn call_named(c: &Client, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

/// `register_tool` で画面の URI を得て、その `resources/read` の HTML を返す。
async fn screen(c: &Client, command: &str) -> (String, String) {
    let r = call_named(c, "register_tool", json!({ "command": command })).await;
    assert!(!is_error(&r), "register_tool: {}", text(&r));
    let uri = r.structured_content.clone().unwrap_or(Value::Null)["uri"]
        .as_str()
        .expect("uri")
        .to_string();
    let res = c
        .read_resource(ReadResourceRequestParams::new(uri.clone()))
        .await
        .unwrap_or_else(|e| panic!("{uri}: {e}"));
    let res = serde_json::to_value(&res).unwrap();
    let html = res["contents"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("text が無い: {res}"))
        .to_string();
    (uri, html)
}

async fn submit(c: &Client, uri: &str, values: Value) -> CallToolResult {
    call_named(
        c,
        "register_submit",
        json!({ "uri": uri, "values": values }),
    )
    .await
}

/// 送信が通り、葉が 1 回だけ起動され、値が stdin だけ（argv で無く）で届いた事を見る。
async fn assert_delivered(c: &Client, uri: &str, record: &Path, values: Value) {
    let before = records(record, "pick-reg").len();
    let r = submit(c, uri, values.clone()).await;
    assert!(!is_error(&r), "{values}: {}", text(&r));
    assert_eq!(
        r.structured_content.clone().unwrap(),
        json!({ "ok": true, "exit_code": 0, "timed_out": false }),
        "{values}"
    );
    let recs = records(record, "pick-reg");
    assert_eq!(recs.len(), before + 1, "{values}: 起動の回数");
    let last = recs.last().unwrap();
    let stdin: Value = serde_json::from_str(last["stdin"].as_str().unwrap()).unwrap();
    assert_eq!(stdin, values, "stdin の値");
    // argv は要素ごとに見る（JSON の文字列にすると、引用符を含む値を見逃す）
    let argv: Vec<&str> = last["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    for v in values.as_object().unwrap().values() {
        let v = v.as_str().unwrap();
        assert!(
            v.is_empty() || !argv.iter().any(|a| a.contains(v)),
            "argv に値がある: {argv:?}"
        );
    }
}

/// 送信が拒まれ、葉が起動されず、結果に合成の値が出ない事を見る（文言は固定しない）。
async fn assert_rejected(c: &Client, uri: &str, record: &Path, values: Value) {
    let before = records(record, "pick-reg").len();
    let r = submit(c, uri, values.clone()).await;
    assert!(is_error(&r), "{values} が通った");
    assert!(r.structured_content.is_none(), "{values}");
    let all = serde_json::to_string(&r).unwrap();
    assert!(!all.contains(SYNTH_OUT), "結果に値がある: {all}");
    assert_eq!(
        records(record, "pick-reg").len(),
        before,
        "{values}: 拒んだのに葉が起動された"
    );
}

/// `html` の中の `<tag ...>` の開きタグの中身（属性の文字列）を、出た順に返す。
fn open_tags(html: &str, tag: &str) -> Vec<String> {
    let head = format!("<{tag}");
    html.match_indices(head.as_str())
        .filter_map(|(i, _)| {
            let rest = &html[i + head.len()..];
            let next = rest.chars().next()?;
            if !(next.is_whitespace() || next == '>') {
                return None;
            }
            let end = rest.find('>')?;
            Some(rest[..end].to_string())
        })
        .collect()
}

fn assert_csp_and_no_script(html: &str) {
    for want in [
        "default-src 'none'",
        "form-action 'none'",
        "base-uri 'none'",
    ] {
        assert!(html.contains(want), "CSP に {want} が無い:\n{html}");
    }
    assert!(!html.contains("<script"), "{html}");
}

// --- manifest ---

#[test]
fn manifest_accepts_initial_select_with_options() {
    let cfg = load_fields("valid", select_fields())
        .unwrap_or_else(|e| panic!("正常な manifest が拒まれた: {e}"));
    // 読んだ定義を書き戻しても、型と候補が残る（準備の経路は定義を JSON へ書き戻す）
    let back = serde_json::to_value(&cfg).unwrap();
    let fields = &back["commands"][0]["register"]["screen"]["fields"];
    assert_eq!(fields[0]["type"], "select", "{fields}");
    assert_eq!(
        fields[0]["options"],
        select_fields()[0]["options"],
        "{fields}"
    );
    assert_eq!(
        fields[2]["options"],
        select_fields()[2]["options"],
        "{fields}"
    );
    // 選択で無い欄は候補を持たないまま
    for i in [1, 3] {
        let o = fields[i].get("options");
        assert!(o.is_none() || o == Some(&json!([])), "{fields}");
    }
}

#[test]
fn manifest_rejects_malformed_initial_select() {
    // 対照: 正常な形は通る（旧製品ではここで落ちる。下の拒否が「options を知らない」だけで通らない為）
    load_fields("invalid-control", select_fields())
        .unwrap_or_else(|e| panic!("正常な manifest が拒まれた: {e}"));
    let opt = || json!([{ "value": "a", "label": "A" }]);
    let cases: Vec<(&str, Value)> = vec![
        (
            "select-without-options",
            json!([{ "name": "k", "label": "K", "type": "select" }]),
        ),
        (
            "select-empty-options",
            json!([{ "name": "k", "label": "K", "type": "select", "options": [] }]),
        ),
        (
            "select-duplicate-value",
            json!([{ "name": "k", "label": "K", "type": "select",
                "options": [{ "value": "a", "label": "A" }, { "value": "a", "label": "B" }] }]),
        ),
        (
            "options-not-array",
            json!([{ "name": "k", "label": "K", "type": "select", "options": "a" }]),
        ),
        (
            "option-without-label",
            json!([{ "name": "k", "label": "K", "type": "select", "options": [{ "value": "a" }] }]),
        ),
        (
            "option-without-value",
            json!([{ "name": "k", "label": "K", "type": "select", "options": [{ "label": "A" }] }]),
        ),
        (
            "option-value-not-string",
            json!([{ "name": "k", "label": "K", "type": "select", "options": [{ "value": 1, "label": "A" }] }]),
        ),
        (
            "options-on-default-text",
            json!([{ "name": "k", "label": "K", "options": opt() }]),
        ),
        (
            "options-on-text",
            json!([{ "name": "k", "label": "K", "type": "text", "options": opt() }]),
        ),
        (
            "options-on-password",
            json!([{ "name": "k", "label": "K", "type": "password", "options": opt() }]),
        ),
        // 初期画面に複数選択は無い
        (
            "initial-multiselect",
            json!([{ "name": "k", "label": "K", "type": "multiselect", "options": opt() }]),
        ),
    ];
    for (tag, fields) in cases {
        assert!(
            load_fields(tag, fields.clone()).is_err(),
            "{tag} が通った: {fields}"
        );
    }
}

#[test]
fn manifest_text_and_password_still_load() {
    load_fields("legacy", legacy_fields()).unwrap_or_else(|e| panic!("{e}"));
    // 既存の fixture（text・password だけ）もそのまま読める
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/register-tools");
    ToolConfig::load(&fixture).unwrap_or_else(|e| panic!("{e:#}"));
}

/// schema の、画面の欄の定義（`type` の enum に password を持つ object）を探す。
fn find_field_schema(v: &Value) -> Option<&Value> {
    match v {
        Value::Object(o) => {
            let is_field = o
                .get("properties")
                .and_then(|p| p["type"]["enum"].as_array())
                .is_some_and(|e| e.contains(&json!("password")));
            if is_field {
                return Some(v);
            }
            o.values().find_map(find_field_schema)
        }
        Value::Array(a) => a.iter().find_map(find_field_schema),
        _ => None,
    }
}

#[test]
fn schema_declares_select_and_options() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../toolconfig.schema.json");
    let schema: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let field = find_field_schema(&schema).expect("画面の欄の定義が無い");
    let types = field["properties"]["type"]["enum"].as_array().unwrap();
    for want in ["text", "password", "select"] {
        assert!(
            types.contains(&json!(want)),
            "type に {want} が無い: {types:?}"
        );
    }
    assert!(!types.contains(&json!("multiselect")), "{types:?}");
    assert_eq!(field["properties"]["type"]["default"], "text");
    let options = &field["properties"]["options"];
    assert_eq!(options["type"], "array", "{options}");
    let required = options["items"]["required"]
        .as_array()
        .expect("options.items.required");
    for want in ["value", "label"] {
        assert!(required.contains(&json!(want)), "{required:?}");
        assert_eq!(
            options["items"]["properties"][want]["type"], "string",
            "{options}"
        );
    }
    // 欄の必須は今までどおり（options は必須にしない）
    let field_required = field["required"].as_array().expect("required");
    for want in ["name", "label"] {
        assert!(field_required.contains(&json!(want)), "{field_required:?}");
    }
    assert!(
        !field_required.contains(&json!("options")),
        "{field_required:?}"
    );
}

// --- 実際の superbash（HTTP）と MCP client ---

#[tokio::test]
async fn initial_select_html_and_submit_over_http() {
    let sb = Sandbox::new("initial-select-183");
    let dir = sb.root.join("select-toolset");
    let record = sb.root.join("record");
    write_toolset(&dir, &record, select_fields());
    let c = start(&sb, &dir, None).await;

    // 道具は増えない
    let tools: Vec<String> = c
        .list_all_tools()
        .await
        .unwrap()
        .iter()
        .map(|t| t.name.to_string())
        .collect();
    let mut sorted = tools.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        [
            // Issue #219: 設定メニューの入口
            "open_settings",
            "register_submit",
            "register_tool",
            "superbash-command",
            "tools_list"
        ],
        "道具が増減した（並びは見ない）"
    );

    let (uri, html) = screen(&c, "pick").await;
    for want in [
        "data-submit=\"1\"",
        // 選択の欄は、escape した label・value だけを見る（属性の並び・id の付け方は固定しない）
        ">&lt;b&gt;種別&lt;/b&gt;</label>",
        "value=\"npmjs\"",
        ">npmjs</option>",
        "value=\"private-registry\"",
        ">Private &lt;i&gt;Registry&lt;/i&gt;</option>",
        "value=\"q&quot;x&lt;y&amp;z\"",
        ">Q &lt;i&gt;x&lt;/i&gt; &amp; y</option>",
        "value=\"a\"",
        ">A</option>",
        "value=\"b\"",
        ">B</option>",
        // text・password の欄は今までの書き方のまま（添字は欄の並び）
        "<input id=\"field-1\" name=\"url\" type=\"text\">",
        "<input id=\"field-3\" name=\"secret\" type=\"password\">",
    ] {
        assert!(html.contains(want), "{want} が無い:\n{html}");
    }
    for banned in ["<b>", "<i>", "<登録>", "multiple", TRICKY_VALUE] {
        assert!(!html.contains(banned), "{banned} がある:\n{html}");
    }
    // 選択の欄は kind（必須）と mode（任意）の 2 つだけ
    let selects = open_tags(&html, "select");
    assert_eq!(selects.len(), 2, "{html}");
    assert!(
        selects[0].contains("name=\"kind\"") && selects[0].contains(" required"),
        "{selects:?}"
    );
    assert!(
        selects[1].contains("name=\"mode\"") && !selects[1].contains("required"),
        "{selects:?}"
    );
    assert_eq!(html.matches("</select>").count(), 2, "{html}");
    assert_csp_and_no_script(&html);
    // 読み直しても同じ
    assert_eq!(screen(&c, "pick").await, (uri.clone(), html.clone()));

    // 候補の値は、他の欄と同じ string のまま stdin だけへ届く
    assert_delivered(&c, &uri, &record, json!({ "kind": "private-registry" })).await;
    assert_delivered(
        &c,
        &uri,
        &record,
        json!({ "kind": "npmjs", "url": "https://r.example.invalid/SYNTH-free", "mode": "b", "secret": "SYNTH-pw-183" }),
    )
    .await;
    assert_delivered(
        &c,
        &uri,
        &record,
        json!({ "kind": TRICKY_VALUE, "mode": "a" }),
    )
    .await;

    // 候補に無い値・string で無い値・必須の欠け・画面に無い欄は拒む（葉は起動しない）
    for bad in [
        json!({ "kind": format!("{SYNTH_OUT}-other") }),
        json!({ "kind": format!("npmjs{SYNTH_OUT}") }),
        json!({ "kind": "NPMJS" }),
        json!({ "kind": "npmjs " }),
        json!({ "kind": "Private <i>Registry</i>" }),
        json!({ "kind": "npmjs", "mode": format!("{SYNTH_OUT}-mode") }),
        json!({ "kind": ["npmjs"] }),
        json!({ "kind": 1 }),
        json!({ "kind": null }),
        json!({ "kind": "npmjs", "mode": ["a", "b"] }),
        json!({}),
        json!({ "kind": "" }),
        json!({ "url": "x" }),
        json!({ "kind": "npmjs", "other": "x" }),
        // 印の付いた値（結果に出ない事まで見る）
        json!({ "kind": [format!("{SYNTH_OUT}-arr")] }),
        json!({ "kind": "npmjs", "other": format!("{SYNTH_OUT}-extra") }),
        json!({ "kind": format!("{SYNTH_OUT}-k"), "secret": format!("{SYNTH_OUT}-pw") }),
    ] {
        assert_rejected(&c, &uri, &record, bad).await;
    }
    // 拒んだ後も、正しい値は通る
    assert_delivered(&c, &uri, &record, json!({ "kind": "npmjs" })).await;
}

#[tokio::test]
async fn text_and_password_screen_is_unchanged_over_http() {
    let sb = Sandbox::new("initial-select-183-legacy");
    let dir = sb.root.join("legacy-toolset");
    let record = sb.root.join("record");
    write_toolset(&dir, &record, legacy_fields());
    let c = start(&sb, &dir, None).await;

    let (uri, html) = screen(&c, "pick").await;
    for want in [
        "data-submit=\"1\"",
        "<label for=\"field-0\">アカウント</label>",
        "<input id=\"field-0\" name=\"account\" type=\"text\" required>",
        "<input id=\"field-1\" name=\"note\" type=\"text\">",
        "<input id=\"field-2\" name=\"token\" type=\"password\">",
        "<p class=\"hint\">合成の値</p>",
    ] {
        assert!(html.contains(want), "{want} が無い:\n{html}");
    }
    for banned in ["<select", "<option", "field-3"] {
        assert!(!html.contains(banned), "{banned} がある:\n{html}");
    }
    assert_csp_and_no_script(&html);

    // text・password は候補で絞られない（自由な文字列が通る）
    assert_delivered(
        &c,
        &uri,
        &record,
        json!({ "account": "SYNTH-free-account", "note": "npmjs <b>", "token": "SYNTH-pw-183" }),
    )
    .await;
    assert_delivered(&c, &uri, &record, json!({ "account": "a", "note": "" })).await;
    for bad in [
        json!({}),
        json!({ "account": "" }),
        json!({ "account": 1 }),
        json!({ "account": "a", "other": "x" }),
    ] {
        assert_rejected(&c, &uri, &record, bad).await;
    }
}
