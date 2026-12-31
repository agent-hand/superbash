//! 登録（固定仕様 v12）の独立試験: 登録の入口と、通常の実行の入口との境界（Issue #82）。
//! 仕様 `.scratch/spec-v12-credential-interface.md` 8.3 の T-01・T-04・T-07・T-48・T-49 に対応する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset・登録コマンド・値は全て合成である。
//! 登録コマンドは、受けた argv・env の名前・stdin を記録の dir に 1 行ずつ書く。起動の回数はその行数で見る。
//! callback の state 照合・poll・保管と通常実行の受渡し・画面の表示は、別の試験 file が扱う。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{Sandbox, Server, is_error, start_server, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult, ReadResourceRequestParams};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

const SYNTH_TOKEN: &str = "SYNTH-TOK-manifest-4a90c7";
const SYNTH_CTX: &str = "SYNTH-CTX-manifest-e21b58";
/// 共通 App の固定の URI（8.3 の T-02）。T-01 の URI はこれと違う（command ごとの動的な URI）。
const REGISTER_URI: &str = "ui://superbash/register";
/// 基点の版の道具（`tests/apps.rs` と `tests/common/mod.rs` の `description` が確かめている 4 つ）。
const BASE_TOOLS: [&str; 4] = [
    "superbash-command",
    "tools_list",
    "register_tool",
    "register_submit",
];
/// v12 が足す道具（仕様 487 行、8.3 の T-49）。どちらも app 専用。
const ADDED_TOOLS: [&str; 2] = ["register_status", "register_cancel"];

/// 合成の登録コマンド（8.2）。argv の先頭（subcommand）ごとの file に、argv・env の名前・stdin を 1 行で足す。
/// `probe-direct-reg`: begin で completed。`probe-cb-reg`: begin で interaction（wait: callback）。
/// `plain`: register 宣言の無い通常の葉。
/// stdin が閉じられない起動でも止まらないよう、3 秒で記録して終わる。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let buf = '';
let done = false;
const finish = () => {
  if (done) return;
  done = true;
  const line = JSON.stringify({ argv, envNames: Object.keys(process.env), stdin: buf });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  const ctx = { mark: 'SYNTH-CTX-manifest-e21b58' };
  if (!req || typeof req !== 'object') {
    // RegistrationRequest で無い起動（通常の実行の入口など）には、登録の応答を返さない
    if (sub === 'plain') process.stdout.write('plain-ok\n');
    process.exit(0);
  }
  if (sub === 'probe-direct-reg' && req.op === 'begin') {
    out({ kind: 'completed', target: req.input.target, credentials: { secret: 'SYNTH-TOK-manifest-4a90c7' } });
  } else if (sub === 'probe-cb-reg' && req.op === 'begin') {
    out({ kind: 'interaction', url: 'http://127.0.0.1:9/i0/authorize?mark=synth', wait: { type: 'callback' }, context: ctx });
  } else if (sub === 'probe-cb-reg' && req.op === 'resume') {
    out({ kind: 'completed', target: 't1', credentials: { secret: 'SYNTH-TOK-manifest-4a90c7' } });
  } else {
    out({ kind: 'failed', reason: 'SYNTH-REASON-manifest-9d06' });
  }
  process.exit(0);
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

/// 合成の toolset を `dir` に書く（8.2 の `probe-direct`・`probe-cb` と、register 宣言の無い `plain`）。
fn write_toolset(dir: &Path, record: &Path) {
    let reg = |name: &str, cred: &str, fields: Value| {
        json!({
            "name": name,
            "description": format!("登録を宣言する合成の command（{name}）。"),
            "tool": "reg-cli",
            "register": {
                "available": true,
                "credentialRef": cred,
                "screen": { "title": format!("{name} の登録"), "fields": fields },
                "submit": { "command": format!("{name} {name}-reg") }
            },
            "subcommands": [{
                "name": format!("{name}-reg"),
                "description": format!("合成の登録コマンド（{name}-reg）。"),
                "spec": { "usage": format!("reg-cli {name}-reg"), "in": { "options": {} } }
            }]
        })
    };
    let leaf = |name: &str| {
        json!({
            "name": name,
            "description": format!("合成の葉（{name}）。"),
            "tool": "reg-cli",
            "spec": { "subcommand": name, "usage": format!("reg-cli {name}"), "in": { "options": {} } }
        })
    };
    let target = || json!([{ "name": "target", "label": "対象", "required": true }]);
    let config = json!({
        "name": "register-v12-manifest-tools",
        "description": "登録（v12）の入口の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe", target()),
            reg("probe-cb", "probe-c", target()),
            leaf("plain")
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "register-v12-manifest-tools",
        "version": "0.1.0",
        "files": [".manifest/", "tools/"]
    });
    fs::write(
        dir.join("package.json"),
        serde_json::to_string_pretty(&package).unwrap(),
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    fs::write(&main, LEAF_JS.replace("__RECORD_DIR__", &record_lit)).unwrap();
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

/// 全ての葉の起動の回数。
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

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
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

/// 道具の呼出し。プロトコルの error は文字列で返す。
async fn try_call(c: &Conn, name: &'static str, args: Value) -> Result<CallToolResult, String> {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .map_err(|e| e.to_string())
}

async fn call_named(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    try_call(c, name, args).await.expect("tools/call")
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

/// `resources/read` の結果（JSON の形）。error は文字列で返す。
async fn read(c: &Conn, uri: &str) -> Result<Value, String> {
    c.read_resource(ReadResourceRequestParams::new(uri))
        .await
        .map(|r| serde_json::to_value(&r).unwrap())
        .map_err(|e| e.to_string())
}

/// 未確定: `register` 宣言の無い command を指す URI の作り方。仕様 562 行（T-04）は URI の形を書いていない。
/// ここでは、宣言の在る command の URI の中の command 名を置き換える。URI が command 名を含まない形に
/// 成ったら、この関数だけを直す。
fn undeclared_uri(declared_uri: &str, declared: &str, undeclared: &str) -> String {
    assert!(
        declared_uri.contains(declared),
        "T-04: URI が command 名を含まない（URI の作り方を直す）: {declared_uri}"
    );
    declared_uri.replace(declared, undeclared)
}

/// 未確定: 「画面を返さない」（仕様 562 行）の表し方。ここでは `resources/read` が error に成る事と読む。
/// 変わったら、この関数だけを直す。
fn shows_no_screen(r: &Result<Value, String>) -> bool {
    r.is_err()
}

/// 通常の実行の入口（道具 `superbash-command`）の引数の形。既存の `tests/mcp.rs` の呼出し（`{name, args}`）による。
fn run_args(command: &str, args: Value) -> Value {
    json!({ "name": command, "args": args })
}

/// 記録 1 行の stdin が、Server の発行した `RegistrationRequest`（仕様 300〜304 行）である。
/// `begin` は `context`（StartContext）に、Server が発行する `registrationId`・`state` を持つ。`resume` は `event` を持つ。
fn is_registration_request(rec: &Value) -> bool {
    let Some(raw) = rec["stdin"].as_str() else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return false;
    };
    match v["op"].as_str() {
        Some("begin") => {
            v["context"].get("registrationId").is_some() || v["context"].get("state").is_some()
        }
        Some("resume") => v.get("event").is_some(),
        _ => false,
    }
}

/// 本体の process が開いている file。仕様 565 行（T-07）・625 行は観測の方法を定めていないので、この試験は lsof で見る。
/// 見えるのは呼んだ時点で開いている file だけ。観測できない時は None を返す。
fn loaded_files(server: &Server) -> Option<Vec<String>> {
    // listen 中の port から本体の pid を引き、その process が開いている file（実行 file・mmap を含む）を lsof で読む。
    // 観測できるのは呼んだ時点で開いている file だけで、開いて閉じた file は見えない。
    let port = server.addr.port();
    let out = std::process::Command::new("lsof")
        .args(["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-Fp"])
        .output()
        .ok()?;
    let mut pids: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix('p').map(str::to_string))
        .collect();
    pids.sort();
    pids.dedup();
    if pids.len() != 1 {
        return None;
    }
    let out = std::process::Command::new("lsof")
        .args(["-p", &pids[0], "-Fn"])
        .output()
        .ok()?;
    let files: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix('n').map(str::to_string))
        .collect();
    // 観測が効いている事の確認: 本体の実行 file 自身が一覧に在る。無ければ観測できていないと扱う。
    let exe = fs::canonicalize(env!("CARGO_BIN_EXE_superbash")).ok()?;
    let exe = exe.to_str()?.to_string();
    if !files.iter().any(|f| *f == exe) {
        eprintln!("loaded_files: 本体の実行 file {exe} が一覧に無い: {files:?}");
        return None;
    }
    eprintln!("loaded_files: pid={} files={}", pids[0], files.len());
    Some(files)
}

/// 8.2 の接続 a1（proj-a）を持つ環境。
struct Env {
    record: PathBuf,
    toolset: PathBuf,
    server: Server,
    a1: Conn,
}

impl Env {
    async fn new(name: &str) -> Env {
        let sb = Sandbox::new(name);
        let record = sb.root.join("v12-record");
        let toolset = sb.root.join("v12-toolset");
        fs::create_dir_all(&record).unwrap();
        fs::create_dir_all(&toolset).unwrap();
        write_toolset(&toolset, &record);
        let server = start_server(&sb, &toolset, None).await;
        let a1 = connect(&server, Some("proj-a")).await;
        Env {
            record,
            toolset,
            server,
            a1,
        }
    }

    async fn close(self) {
        let _ = self.a1.cancel().await;
        self.server.stop().await;
    }
}

/// T-01: 登録入口の道具を `{command: probe-direct}` で呼ぶと、結果は動的な画面取得 URI。登録コマンドは起きない。
#[tokio::test]
async fn register_tool_returns_dynamic_uri_without_launch_t01() {
    let env = Env::new("v12-manifest-t01").await;
    let r = call_named(
        &env.a1,
        "register_tool",
        json!({ "command": "probe-direct" }),
    )
    .await;
    assert!(!is_error(&r), "T-01: {}", text(&r));
    let uri = sc(&r)["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("T-01: uri が無い: {}", sc(&r)))
        .to_string();
    assert_ne!(
        uri, REGISTER_URI,
        "T-01: 動的な URI で無い（共通 App の固定の URI と同じ）"
    );
    assert_eq!(launches(&env.record), 0, "T-01: 登録コマンドが起きた");
    // `put` の呼出し回数（期待 0 回・T-01）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-04: `register` 宣言の無い command を指す URI を `resources/read` すると、画面を返さない。
#[tokio::test]
async fn undeclared_command_uri_returns_no_screen_t04() {
    let env = Env::new("v12-manifest-t04").await;
    let uri = screen_uri(&env.a1, "probe-direct").await;
    let bad = undeclared_uri(&uri, "probe-direct", "plain");
    let r = read(&env.a1, &bad).await;
    assert!(
        shows_no_screen(&r),
        "T-04: 宣言の無い command の URI が画面を返した: {bad}: {r:?}"
    );
    assert_eq!(launches(&env.record), 0, "T-04: 葉が起きた");
    env.close().await;
}

/// T-07: 本体の process が読み込んだ file を、T-05 の前後で比べる。個別コマンドの package の code が読み込まれていない。
#[tokio::test]
async fn server_process_does_not_load_package_code_t07() {
    let env = Env::new("v12-manifest-t07").await;
    let before = loaded_files(&env.server).expect("T-07: 読み込んだ file を調べる方法が無い");
    let uri = screen_uri(&env.a1, "probe-direct").await;
    let r = call_named(
        &env.a1,
        "register_submit",
        json!({ "uri": uri, "values": { "target": "t1" } }),
    )
    .await;
    assert_eq!(
        sc(&r)["status"],
        "completed",
        "T-07（T-05 の手順）: {}",
        sc(&r)
    );
    let after = loaded_files(&env.server).expect("T-07: 読み込んだ file を調べる方法が無い");
    let package = env.toolset.to_str().unwrap().to_string();
    for f in before.iter().chain(after.iter()) {
        assert!(
            !f.contains(&package) && !f.contains("tools/reg-cli/"),
            "T-07: 個別コマンドの package の code が本体の process に読み込まれた: {f}"
        );
    }
    env.close().await;
}

/// T-48: 通常の実行の入口から `probe-cb` の登録コマンドの葉を呼ぶ。`op`・`input`・`context` の名前の値を入れた呼出しも行う。
/// 登録コマンドの stdin に `RegistrationRequest` が渡らない。登録 ID が作られない。結果に合成の token・context の印が無い。
#[tokio::test]
async fn normal_entry_never_sends_registration_request_t48() {
    let env = Env::new("v12-manifest-t48").await;
    let cases = [
        ("T-48（引数が無い）", json!({})),
        (
            "T-48（op・input・context の名前の値）",
            json!({ "op": "begin", "input": { "target": "t1" }, "context": { "mark": "synth-arg" } }),
        ),
    ];
    for (what, args) in cases {
        // 通常の入口が呼出しを断ってもよい（プロトコルの error を含む）。その時は葉が起きていない事だけを下で見る
        match try_call(
            &env.a1,
            "superbash-command",
            run_args("probe-cb probe-cb-reg", args),
        )
        .await
        {
            Ok(r) => {
                assert_absent(what, &r, &[SYNTH_TOKEN, SYNTH_CTX]);
                assert!(
                    sc(&r).get("registrationId").is_none(),
                    "{what}: 結果に registrationId がある: {}",
                    sc(&r)
                );
            }
            Err(e) => {
                for n in [SYNTH_TOKEN, SYNTH_CTX] {
                    assert!(!e.contains(n), "{what}: error に {n} がある: {e}");
                }
            }
        }
        for rec in records(&env.record, "probe-cb-reg") {
            assert!(
                !is_registration_request(&rec),
                "{what}: 登録コマンドの stdin に RegistrationRequest が渡った: {}",
                rec["stdin"]
            );
        }
    }
    // `put` の呼出し回数（期待 0 回・T-48）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-49（道具の一覧）: 基点の 4 つは残り、足した `register_status`・`register_cancel` は app 専用（`visibility: ["app"]`）。
/// この 2 つの他に道具は増えていない。
#[tokio::test]
async fn added_tools_are_app_only_t49() {
    let env = Env::new("v12-manifest-t49").await;
    let tools = serde_json::to_value(env.a1.list_all_tools().await.expect("tools/list")).unwrap();
    let tools = tools
        .as_array()
        .expect("T-49: tools/list が配列で無い")
        .clone();
    let names: Vec<String> = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    for b in BASE_TOOLS {
        assert!(
            names.iter().any(|n| n == b),
            "T-49: 基点の道具 {b} が無い: {names:?}"
        );
    }
    for a in ADDED_TOOLS {
        let t = tools
            .iter()
            .find(|t| t["name"] == a)
            .unwrap_or_else(|| panic!("T-49: 道具 {a} が無い: {names:?}"));
        assert_eq!(
            t["_meta"]["ui"]["visibility"],
            json!(["app"]),
            "T-49: {a} が app 専用で無い: {t}"
        );
    }
    for n in &names {
        assert!(
            // open_settings は Issue #219 で足した設定メニューの入口（v12 の範囲の外）
            BASE_TOOLS.contains(&n.as_str())
                || ADDED_TOOLS.contains(&n.as_str())
                || n == "open_settings",
            "T-49: 道具が増えている: {n}"
        );
    }
    assert_eq!(launches(&env.record), 0, "T-49: 葉が起きた");
    env.close().await;
}

/// T-49（基点との比較）: 既存の command の一覧とフィルタ、既存の葉の出方、既存の道具の引数が基点と同じ。
#[tokio::test]
async fn command_list_and_arguments_match_baseline_t49() {
    // 基点の値: develop の e4c2e3f を build し、この file の合成 toolset から `credentialRef` を除いた物で
    // 取った `tools/list`（基点は `credentialRef` を読めない）。toolset を変えた時は取り直す。
    let base: Value =
        serde_json::from_str(include_str!("fixtures/register_v12_baseline_e4c2e3f.json")).unwrap();
    let env = Env::new("v12-manifest-t49-base").await;
    let tools = serde_json::to_value(env.a1.list_all_tools().await.expect("tools/list")).unwrap();
    let find = |list: &Value, name: &str| -> Value {
        list.as_array()
            .expect("T-49: 道具の一覧が配列で無い")
            .iter()
            .find(|t| t["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("T-49: 道具 {name} が無い"))
    };
    // 通常の実行の入口（command の一覧・フィルタ・葉の出方・引数）と登録入口の道具は、基点と同じ。
    for name in ["superbash-command", "register_tool"] {
        assert_eq!(
            find(&tools, name),
            find(&base["tools"], name),
            "T-49: {name} の定義が基点と違う"
        );
    }
    // register_submit: 引数（inputSchema）の他は基点と同じ。
    let mut now = find(&tools, "register_submit");
    let mut was = find(&base["tools"], "register_submit");
    let now_schema = now.as_object_mut().unwrap().remove("inputSchema").unwrap();
    let was_schema = was.as_object_mut().unwrap().remove("inputSchema").unwrap();
    assert_eq!(now, was, "T-49: register_submit の引数の他が基点と違う");
    // 基点の引数（実測）。ここが変わったら fixture の取り直しで、下の許容済み差も見直す。
    assert_eq!(
        was_schema,
        json!({
            "type": "object",
            "properties": {
                "uri": { "type": "string" },
                "values": { "type": "object", "additionalProperties": { "type": "string" } }
            },
            "required": ["uri", "values"],
            "additionalProperties": false
        }),
        "T-49: 基点の register_submit の引数が実測の控えと違う"
    );
    // 許容済み差は次の 3 つだけで、他は基点と同じ（値の型と required まで固定する）。
    // (1) registrationId・stepId（string）が増える: Issue #89 の `register_submit({registrationId,stepId,values})`、仕様 5.2（238 行）。
    // (2) required が ["values"] だけになる: 仕様 5.2（261 行。開始は uri、追加入力は registrationId・stepId のどちらかだけ）。
    // (3) values の値が文字列に限られなくなる: 仕様 259・298 行（multiselect の値は文字列 1 つにならない）。
    //     (3) は #89 の文面に直接の記述が無く、仕様からの読み取りである。
    assert_eq!(
        now_schema,
        json!({
            "type": "object",
            "properties": {
                "uri": { "type": "string" },
                "registrationId": { "type": "string" },
                "stepId": { "type": "string" },
                "values": { "type": "object", "additionalProperties": true }
            },
            "required": ["values"],
            "additionalProperties": false
        }),
        "T-49: register_submit の引数が、基点の物と許容済み差（registrationId・stepId・required・values の値の型）だけで無い"
    );
    // tools_list: 説明文は Issue #83 の合意（manifest の全 command を返す）で変わる許容済み差。基点と同じである事は求めない。
    // 説明文の他（名前・引数・_meta）は基点と同じ。
    let mut now = find(&tools, "tools_list");
    let mut was = find(&base["tools"], "tools_list");
    let now_desc = now.as_object_mut().unwrap().remove("description");
    was.as_object_mut().unwrap().remove("description");
    assert_eq!(now, was, "T-49: tools_list の説明文の他が基点と違う");
    assert!(
        now_desc
            .as_ref()
            .and_then(Value::as_str)
            .is_some_and(|d| !d.is_empty()),
        "T-49: tools_list の説明文が無い"
    );
    // tools_list の結果: 基点は register を宣言した command だけを返した。Issue #83 の合意で manifest の全 command を
    // 各 1 回返す（許容済み差）。register を宣言しない command の available は null。基点と同じである事は求めない。
    let listed = sc(&call_named(&env.a1, "tools_list", json!({})).await);
    let mut got: Vec<(String, Value)> = listed["tools"]
        .as_array()
        .expect("T-49: tools_list の結果に tools の配列が無い")
        .iter()
        .map(|t| {
            (
                t["name"]
                    .as_str()
                    .expect("T-49: name が文字列で無い")
                    .to_string(),
                t["available"].clone(),
            )
        })
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    let want: Vec<(String, Value)> = [
        ("plain", Value::Null),
        ("probe-cb", json!(true)),
        ("probe-cb probe-cb-reg", Value::Null),
        ("probe-direct", json!(true)),
        ("probe-direct probe-direct-reg", Value::Null),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    assert_eq!(
        got, want,
        "T-49: tools_list の結果が、manifest の全 command（各 1 回）と宣言どおりの available で無い"
    );
    assert_eq!(launches(&env.record), 0, "T-49: 葉が起きた");
    env.close().await;
}
