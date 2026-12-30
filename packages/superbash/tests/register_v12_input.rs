//! 登録（固定仕様 v12）の独立試験: 開始と追加入力の step（Issue #82）。
//! 仕様 `.scratch/spec-v12-credential-interface.md` 8.3 の T-05・T-06・T-08・T-43〜T-47 に対応する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset・登録コマンド・値は全て合成である。
//! 登録コマンドは、受けた argv・env の名前・stdin を記録の dir に 1 行ずつ書く。起動の回数はその行数で見る。
//! callback の state 照合・poll・保管と通常実行の受渡し・画面の表示・password は、別の試験 file が扱う。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{Sandbox, Server, is_error, start_server, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

const SYNTH_TOKEN: &str = "SYNTH-TOK-input-6b2e91";
const SYNTH_CTX: &str = "SYNTH-CTX-input-0d47aa";
const SYNTH_REASON: &str = "SYNTH-REASON-input-c3f5";
const SYNTH_TARGET: &str = "SYNTH-TGT-input-71be";
const SYNTH_EXTRA: &str = "SYNTH-VAL-extra-58d0";
/// 合成の認可先 i0 の URL（この file では server を起こさない。文字列の一致だけを見る）。
const I0_URL: &str = "http://127.0.0.1:9/i0/authorize?mark=synth";

/// `InputField` の候補（`options`）。仕様 298〜299 行の型 `options?: { value: string; label: string }[]` による。
const PERM_OPTIONS_JS: &str = "[{ value: 'p1', label: 'p1' }, { value: 'p9', label: 'p9' }]";

/// 合成の登録コマンド（8.2）。argv の先頭（subcommand）ごとの file に、argv・env の名前・stdin を 1 行で足す。
/// `probe-direct-reg`: begin で completed。
/// `probe-input-reg`: begin で input、resume（event.type: input）で perm が p1 なら interaction、p9 なら failed。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const OPTIONS = __PERM_OPTIONS__;
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  const line = JSON.stringify({ argv, envNames: Object.keys(process.env), stdin: buf });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  const ctx = { mark: 'SYNTH-CTX-input-0d47aa' };
  if (!req || typeof req !== 'object') {
    // RegistrationRequest で無い起動（通常の実行の入口など）には、登録の応答を返さない
    process.exit(0);
  }
  if (sub === 'probe-direct-reg' && req.op === 'begin') {
    out({ kind: 'completed', target: req.input.target, credentials: { secret: 'SYNTH-TOK-input-6b2e91' } });
  } else if (sub === 'probe-input-reg' && req.op === 'begin') {
    out({
      kind: 'input',
      screen: {
        title: 'probe-input の追加入力',
        fields: [{ name: 'perm', label: '権限', type: 'select', required: true, options: OPTIONS }],
      },
      context: ctx,
    });
  } else if (sub === 'probe-input-reg' && req.op === 'resume' && req.event && req.event.type === 'input') {
    if (req.event.values && req.event.values.perm === 'p1') {
      out({ kind: 'interaction', url: 'http://127.0.0.1:9/i0/authorize?mark=synth', wait: { type: 'callback' }, context: ctx });
    } else {
      out({ kind: 'failed', reason: 'SYNTH-REASON-input-c3f5' });
    }
  } else {
    out({ kind: 'failed', reason: 'SYNTH-REASON-input-c3f5' });
  }
  process.exit(0);
});
"#;

/// 合成の toolset を `dir` に書く（8.2 の `probe-direct` と `probe-input`）。
fn write_toolset(dir: &Path, record: &Path) {
    let reg = |name: &str, cred: &str, fields: Value| {
        json!({
            "name": name,
            "description": format!("登録を宣言する合成の command（{name}）。"),
            "tool": "reg-cli",
            "spec": { "subcommand": name, "usage": format!("reg-cli {name}") },
            "register": {
                "available": true,
                "credentialRef": cred,
                "screen": { "title": format!("{name} の登録"), "fields": fields },
                "submit": { "command": format!("{name}-reg") }
            }
        })
    };
    let leaf = |name: &str| {
        json!({
            "name": name,
            "description": format!("合成の登録コマンド（{name}）。"),
            "tool": "reg-cli",
            "spec": { "subcommand": name, "usage": format!("reg-cli {name}"), "in": { "options": {} } }
        })
    };
    let target = || json!([{ "name": "target", "label": "対象", "required": true }]);
    let config = json!({
        "name": "register-v12-input-tools",
        "description": "登録（v12）の開始と追加入力の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe", target()),
            reg("probe-input", "probe-i", target()),
            leaf("probe-direct-reg"),
            leaf("probe-input-reg")
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        "{\n  \"name\": \"register-v12-input-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS
            .replace("__RECORD_DIR__", &record_lit)
            .replace("__PERM_OPTIONS__", PERM_OPTIONS_JS),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 登録コマンド `sub` の記録（起動 1 回が 1 行）。
fn records(record: &Path, sub: &str) -> Vec<Value> {
    match fs::read_to_string(record.join(format!("{sub}.jsonl"))) {
        Ok(t) => t
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// 全ての登録コマンドの起動の回数。
fn launches(record: &Path) -> usize {
    fs::read_dir(record)
        .unwrap()
        .map(|e| {
            fs::read_to_string(e.unwrap().path())
                .unwrap()
                .lines()
                .count()
        })
        .sum()
}

/// 記録 1 行の stdin を JSON として読む。
fn stdin_json(rec: &Value) -> Value {
    serde_json::from_str(rec["stdin"].as_str().expect("stdin の記録が無い"))
        .unwrap_or_else(|e| panic!("stdin が JSON で無い: {e}: {}", rec["stdin"]))
}

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    k.sort();
    k
}

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

fn status(r: &CallToolResult) -> String {
    sc(r)["status"]
        .as_str()
        .unwrap_or("<status が無い>")
        .to_string()
}

/// 誤りの結果の固定の code（Sam の技術判断: isError が真で、structuredContent に code を持つ）。
fn error_code(r: &CallToolResult) -> String {
    sc(r)["code"]
        .as_str()
        .unwrap_or("<code が無い>")
        .to_string()
}

/// 結果の `action` の URL。仕様 256 行は `action` を `{type: "open", url}` とし、`structuredContent` だけに置くとする
/// （【提案】。8.4 の 627 行は `action` の形を照合の対象に残している。変わったら、この関数だけを直す）。
fn action_url(r: &CallToolResult) -> Option<String> {
    sc(r)["action"]["url"].as_str().map(str::to_string)
}

/// 結果のどこにも、目印の文字列が無い。
fn assert_absent(what: &str, r: &CallToolResult, needles: &[&str]) {
    let all = serde_json::to_string(r).unwrap();
    for n in needles {
        assert!(!all.contains(n), "{what}: 結果に {n} がある: {all}");
    }
}

async fn connect(server: &Server, project: Option<&'static str>) -> Conn {
    let mut headers = HashMap::new();
    if let Some(v) = project {
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_static(v),
        );
    }
    let config =
        StreamableHttpClientTransportConfig::with_uri(server.url()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .expect("initialize")
}

async fn call_named(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

async fn submit(c: &Conn, args: Value) -> CallToolResult {
    call_named(c, "register_submit", args).await
}

/// `register_tool` が返す画面の URI。
async fn screen_uri(c: &Conn, command: &str) -> String {
    let r = call_named(c, "register_tool", json!({ "command": command })).await;
    assert!(!is_error(&r), "register_tool {command}: {}", text(&r));
    sc(&r)["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("register_tool {command}: uri が無い: {}", sc(&r)))
        .to_string()
}

/// 断る結果: isError が真、structuredContent の code が `code`、登録コマンドは起きない、目印が無い。
async fn assert_refused(
    c: &Conn,
    record: &Path,
    what: &str,
    args: Value,
    code: &str,
    absent: &[&str],
) -> CallToolResult {
    let before = launches(record);
    let r = submit(c, args).await;
    assert!(is_error(&r), "{what}: isError が真で無い: {}", sc(&r));
    assert_eq!(error_code(&r), code, "{what}: code が違う: {}", sc(&r));
    assert_eq!(launches(record), before, "{what}: 登録コマンドが起きた");
    assert_absent(what, &r, absent);
    r
}

/// 8.2 の接続 a1（proj-a）と b1（proj-b）を持つ環境。
struct Env {
    sb: Sandbox,
    record: PathBuf,
    server: Server,
    a1: Conn,
    b1: Conn,
}

impl Env {
    async fn new(name: &str) -> Env {
        let sb = Sandbox::new(name);
        let record = sb.root.join("v12-record");
        let dir = sb.root.join("v12-toolset");
        fs::create_dir_all(&record).unwrap();
        fs::create_dir_all(&dir).unwrap();
        write_toolset(&dir, &record);
        let server = start_server(&sb, &dir, None).await;
        let a1 = connect(&server, Some("proj-a")).await;
        let b1 = connect(&server, Some("proj-b")).await;
        Env {
            sb,
            record,
            server,
            a1,
            b1,
        }
    }

    async fn close(self) {
        let _ = self.a1.cancel().await;
        let _ = self.b1.cancel().await;
        self.server.stop().await;
    }
}

/// T-43 の手順: a1 で `probe-input` に `register_submit`（target=t1）。(registrationId, stepId, 結果) を返す。
async fn begin_input(env: &Env, what: &str) -> (String, String, CallToolResult) {
    let uri = screen_uri(&env.a1, "probe-input").await;
    let before = launches(&env.record);
    let r = submit(&env.a1, json!({ "uri": uri, "values": { "target": "t1" } })).await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "{what}（T-43 の手順）: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    assert_eq!(
        status(&r),
        "input_required",
        "{what}（T-43 の手順）: {}",
        sc(&r)
    );
    let id = sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}: registrationId が無い: {}", sc(&r)))
        .to_string();
    let step = sc(&r)["stepId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}: stepId が無い: {}", sc(&r)))
        .to_string();
    (id, step, r)
}

/// T-05・T-06: 開始で登録コマンドが 1 回起き、stdin は begin の 1 行の JSON。argv は現行と同じ形。
#[tokio::test]
async fn begin_launches_once_with_begin_request_t05_t06() {
    let env = Env::new("v12-input-t05").await;
    let uri = screen_uri(&env.a1, "probe-direct").await;
    assert_eq!(
        launches(&env.record),
        0,
        "T-01: register_tool で登録コマンドが起きた"
    );

    let r = submit(&env.a1, json!({ "uri": uri, "values": { "target": "t1" } })).await;
    let recs = records(&env.record, "probe-direct-reg");
    assert_eq!(
        recs.len(),
        1,
        "T-05: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    assert_eq!(launches(&env.record), 1, "T-05: 他の登録コマンドが起きた");
    let raw = recs[0]["stdin"].as_str().unwrap();
    assert!(
        raw.ends_with('\n'),
        "T-05: stdin の末尾が改行で無い: {raw:?}"
    );
    assert_eq!(
        raw.matches('\n').count(),
        1,
        "T-05: stdin が 1 行で無い: {raw:?}"
    );
    let req = stdin_json(&recs[0]);
    assert_eq!(req["op"], "begin", "T-05: op: {req}");
    assert_eq!(keys(&req["input"]), ["target"], "T-05: input の key: {req}");
    assert_eq!(req["input"]["target"], "t1", "T-05: {req}");
    let ck = keys(&req["context"]);
    for must in ["registrationId", "state"] {
        assert!(
            ck.iter().any(|k| k == must),
            "T-05: context に {must} が無い: {ck:?}"
        );
    }
    for k in &ck {
        assert!(
            ["registrationId", "state", "callbackUrl"].contains(&k.as_str()),
            "T-05: context に余分な key {k} がある"
        );
    }
    assert!(!is_error(&r), "T-05: {}", text(&r));
    assert_eq!(status(&r), "completed", "T-05: {}", sc(&r));
    assert!(
        sc(&r)["registrationId"].is_string(),
        "T-05: registrationId が無い: {}",
        sc(&r)
    );
    let state = req["context"]["state"]
        .as_str()
        .unwrap_or("<state が無い>")
        .to_string();
    assert_absent("T-05", &r, &[SYNTH_TOKEN, &state]);
    // `put` の呼出し回数（期待 1 回・T-05）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。

    // T-06: argv は command 名と引数だけ。file のパス・秘密が無い
    let argv: Vec<String> = recs[0]["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        argv.first().map(String::as_str),
        Some("probe-direct-reg"),
        "T-06: {argv:?}"
    );
    let root = env.sb.root.to_str().unwrap().to_string();
    for a in &argv {
        for n in [root.as_str(), SYNTH_TOKEN, state.as_str()] {
            assert!(!a.contains(n), "T-06: argv に {n} がある: {argv:?}");
        }
    }
    env.close().await;
}

/// T-08: 宣言に無い欄を付けて／必須の欄を欠いて開始すると `invalid_input`。登録コマンドは起きない。
#[tokio::test]
async fn begin_with_bad_values_is_invalid_input_t08() {
    let env = Env::new("v12-input-t08").await;
    let uri = screen_uri(&env.a1, "probe-direct").await;
    assert_refused(
        &env.a1,
        &env.record,
        "T-08（宣言に無い欄）",
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET, "extra": SYNTH_EXTRA } }),
        "invalid_input",
        &[SYNTH_TARGET, SYNTH_EXTRA],
    )
    .await;
    assert_refused(
        &env.a1,
        &env.record,
        "T-08（必須の欄が無い）",
        json!({ "uri": uri, "values": {} }),
        "invalid_input",
        &[],
    )
    .await;
    assert_eq!(launches(&env.record), 0, "T-08: 登録コマンドが起きた");
    // `put` の呼出し回数（期待 0 回・T-08）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-43: `probe-input` の開始で、結果は入力待ち（stepId を持つ）。結果に context の印・state が無い。
/// 追加入力の画面の中身（title・欄）は、画面の表示の試験 file が扱う。
#[tokio::test]
async fn input_step_returns_input_required_t43() {
    let env = Env::new("v12-input-t43").await;
    let (_id, _step, r) = begin_input(&env, "T-43").await;
    let recs = records(&env.record, "probe-input-reg");
    assert_eq!(recs.len(), 1, "T-43: 登録コマンドの起動が 1 回で無い");
    let req = stdin_json(&recs[0]);
    assert_eq!(req["op"], "begin", "T-43: {req}");
    let state = req["context"]["state"]
        .as_str()
        .unwrap_or("<state が無い>")
        .to_string();
    assert_absent("T-43", &r, &[SYNTH_CTX, &state]);
    // `put` の呼出し回数（期待 0 回・T-43）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

// 固定差分での確認（2026-12-30、Board 指示 bb-q97tvs）: #47 の候補 f8799ec と #95 の a32aa4e5 を merge した tree（5594784）に、
// この branch の試験を重ねて実行すると、この file の T-44・T-45・T-47 は、追加入力の再送の結果が待機中に成らず
// failed / registration_failed で止まる。`probe-input-reg` の resume は `wait: callback` の interaction を返すが、
// 外から起動した server へ callback URL を供給する入口が未定義（state の試験 file の注記と同じ）。
// 原因がこの入口の欠如である事は code の読みと失敗の形からの推定で、切り分けの実測はしていない。
// 同じ条件のうち crate 内の fixture で見える範囲は、crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる:
// `register_v12_internal_t44_input_resubmit_waits_never_puts`・
// `register_v12_internal_t45_input_rejections_never_put`・
// `register_v12_internal_t47_other_connection_resubmit_never_puts`。
// 外の 3 件（T-44・T-45・T-47）の条件は削っていない。入口が決まるまで Red のまま残す。

/// T-44: 追加入力の再送（perm=p1）で登録コマンドが 1 回起き（resume・input）、結果は待機中で action の URL は i0 の URL。
/// その後の callback で completed に成る部分は、状態機械の試験 file が扱う。
#[tokio::test]
async fn input_resubmit_resumes_and_waits_t44() {
    let env = Env::new("v12-input-t44").await;
    let (id, step, _) = begin_input(&env, "T-44").await;
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1" } }),
    )
    .await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-44: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    let recs = records(&env.record, "probe-input-reg");
    let req = stdin_json(recs.last().unwrap());
    assert_eq!(req["op"], "resume", "T-44: {req}");
    assert_eq!(req["event"]["type"], "input", "T-44: {req}");
    assert_eq!(
        keys(&req["event"]["values"]),
        ["perm"],
        "T-44: values の key: {req}"
    );
    assert_eq!(
        req["context"]["mark"], SYNTH_CTX,
        "T-44: context の印が begin の物と違う: {req}"
    );
    assert!(!is_error(&r), "T-44: {}", text(&r));
    assert_eq!(status(&r), "waiting", "T-44: {}", sc(&r));
    assert_eq!(
        action_url(&r).as_deref(),
        Some(I0_URL),
        "T-44: action の URL: {}",
        sc(&r)
    );
    assert_absent("T-44", &r, &[SYNTH_CTX]);
    // `put` の呼出し回数（期待 0 回・T-44）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-45: 違う stepId・画面定義に無い欄・必須の欄の欠落・使用済みの stepId は、どれも `invalid_input`。
/// 「記録は変わらない」は、断った後に正しい stepId の再送が通る事で確かめる（未確定: 仕様 603 行は確かめ方を決めていない）。
#[tokio::test]
async fn input_resubmit_rejections_t45() {
    let env = Env::new("v12-input-t45").await;
    let (id, step, _) = begin_input(&env, "T-45").await;
    let wrong_step = format!("{step}-wrong");
    for (what, args, absent) in [
        (
            "T-45（違う stepId）",
            json!({ "registrationId": id, "stepId": wrong_step, "values": { "perm": "p1" } }),
            vec![],
        ),
        (
            "T-45（画面定義に無い欄）",
            json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1", "extra": SYNTH_EXTRA } }),
            vec![SYNTH_EXTRA],
        ),
        (
            "T-45（必須の欄が無い）",
            json!({ "registrationId": id, "stepId": step, "values": {} }),
            vec![],
        ),
    ] {
        assert_refused(&env.a1, &env.record, what, args, "invalid_input", &absent).await;
    }

    // 記録は変わらない: 正しい stepId の再送が通る（T-44 と同じ）
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1" } }),
    )
    .await;
    assert_eq!(
        status(&r),
        "waiting",
        "T-45: 断った後の正しい再送が通らない: {}",
        sc(&r)
    );
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-45: 正しい再送で登録コマンドが 1 回起きない"
    );

    // T-44 の後、同じ stepId でもう 1 度
    assert_refused(
        &env.a1,
        &env.record,
        "T-45（使用済みの stepId）",
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1" } }),
        "invalid_input",
        &[],
    )
    .await;
    // `put` の呼出し回数（期待 0 回・T-45）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-46: perm=p9 で登録コマンドが failed を返し、結果は failed。action の URL は返らない。
#[tokio::test]
async fn input_rejected_by_command_fails_t46() {
    let env = Env::new("v12-input-t46").await;
    let (id, step, _) = begin_input(&env, "T-46").await;
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p9" } }),
    )
    .await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-46: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    assert_eq!(status(&r), "failed", "T-46: {}", sc(&r));
    assert!(
        sc(&r)["code"].is_string(),
        "T-46: 失敗の結果に code が無い: {}",
        sc(&r)
    );
    assert_eq!(
        action_url(&r),
        None,
        "T-46: action の URL が返った: {}",
        sc(&r)
    );
    assert_absent("T-46", &r, &[SYNTH_CTX, SYNTH_REASON, I0_URL]);
    // `put` の呼出し回数（期待 0 回・T-46）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-47: b1 が a1 の registrationId・stepId で再送すると、登録 ID が無い時と同じ結果。a1 の登録処理は変わらない。
#[tokio::test]
async fn input_resubmit_from_other_connection_is_not_found_t47() {
    let env = Env::new("v12-input-t47").await;
    let (id, step, _) = begin_input(&env, "T-47").await;

    let unknown = assert_refused(
        &env.b1,
        &env.record,
        "T-47（存在しない登録 ID）",
        json!({ "registrationId": "synth-no-such-registration", "stepId": step, "values": { "perm": "p1" } }),
        "not_found",
        &[],
    )
    .await;
    let other = assert_refused(
        &env.b1,
        &env.record,
        "T-47（b1 が a1 の登録 ID を使う）",
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1" } }),
        "not_found",
        &[SYNTH_CTX],
    )
    .await;
    assert_eq!(
        sc(&other),
        sc(&unknown),
        "T-47: 別の接続の登録 ID の結果が、登録 ID が無い時の結果と違う"
    );
    assert_eq!(
        text(&other),
        text(&unknown),
        "T-47: 誤りの文が、登録 ID が無い時と違う"
    );

    // a1 の登録処理は変わらない: a1 の正しい再送が通る
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "registrationId": id, "stepId": step, "values": { "perm": "p1" } }),
    )
    .await;
    assert_eq!(
        status(&r),
        "waiting",
        "T-47: b1 の呼出しの後、a1 の再送が通らない: {}",
        sc(&r)
    );
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-47: a1 の再送で登録コマンドが 1 回起きない"
    );
    // `put` の呼出し回数（期待 0 回・T-47）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}
