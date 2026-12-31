//! 登録（固定仕様 v12）の独立試験: 状態機械（取消・失敗終端・検査に通らない応答・scope の拒否）（Issue #82）。
//! 仕様 `.scratch/spec-v12-credential-interface.md` 8.3 の T-23（取消の部分）・T-26・T-30・T-39・T-58・T-59 に対応する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset・登録コマンド・値は全て合成である。
//! 登録コマンドと葉は、起動 1 回ごとに、受けた op と key の一覧だけを記録の dir に 1 行で書く。値そのものは記録しない。
//! 起動の回数はその行数で見る。
//! callback を送る部分・state 照合・poll・保管と通常実行の受渡し・画面の表示は、別の試験 file が扱う。

mod common;

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{Sandbox, Server, is_error, start_server, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

const SYNTH_TOKEN: &str = "SYNTH-TOK-state-41c9ab";
const SYNTH_CTX: &str = "SYNTH-CTX-state-7f30e2";
const SYNTH_REASON: &str = "SYNTH-REASON-state-2d81";
const SYNTH_TARGET: &str = "t1";
/// 合成の認可先 i0 の URL。この file の試験は接続しない。
const SYNTH_I0_URL: &str = "http://127.0.0.1:9/synth-i0/authorize";
/// 型に合わない header の値（既存の `tests/gitea_scope_e2e.rs` と同じ値）。
const BAD_HEADER: &str = "a/b";
/// scope の拒否の code（既存の `tests/gitea_scope_e2e.rs` と同じ並び）。
const SCOPE_CODES: [&str; 3] = ["scope_unbound", "scope_invalid", "not_registered"];

/// 登録 step の stdout の JSON 全体の上限（改行を含む）。Sam の技術判断（`.scratch/t82-limits.md` の追記）による。
const STEP_STDOUT_LIMIT: usize = 65536;

/// `probe-bad` の設定のうち、すぐ終わる物（8.2 の 9 つから「時間切れ」を除いた 8 つ）。
const BAD_MODES: [&str; 8] = [
    "unknown-kind",
    "completed-no-credentials",
    "not-json",
    "two-lines",
    "exit-nonzero",
    "oversize",
    "wrong-target",
    "bad-screen",
];

/// 合成の登録コマンド（8.2 の `probe-cb`・`probe-fail`・`probe-bad`）と通常の葉（`probe-use`）。
/// 設定 file の `mode` で `probe-bad` の応答を切り替える。stdin が閉じられない起動でも止まらないよう、3 秒で記録する。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const CONFIG = __CONFIG_FILE__;
const LIMIT = __STDOUT_LIMIT__;
const TOKEN = 'SYNTH-TOK-state-41c9ab';
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let mode = 'default';
try {
  mode = JSON.parse(fs.readFileSync(CONFIG, 'utf8')).mode || 'default';
} catch (e) {
  mode = 'default';
}
const keys = (o) => (o && typeof o === 'object' ? Object.keys(o) : []);
let buf = '';
let done = false;
const finish = () => {
  if (done) return;
  done = true;
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  const isObj = !!req && typeof req === 'object';
  const obj = (k) => (isObj && req[k] && typeof req[k] === 'object' ? req[k] : null);
  const ev = obj('event');
  const ctx = obj('context');
  const input = obj('input');
  const start = obj('start');
  const line = JSON.stringify({
    sub,
    mode,
    argc: argv.length,
    op: isObj && typeof req.op === 'string' ? req.op : null,
    requestKeys: keys(req),
    inputKeys: keys(input),
    contextKeys: keys(ctx),
    startKeys: keys(start),
    startHasCallbackUrl: !!start && 'callbackUrl' in start,
    eventType: ev && typeof ev.type === 'string' ? ev.type : null,
  });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  if (sub === 'probe-use') {
    out({ argc: argv.length, stdinKeys: keys(req) });
    process.exit(0);
  }
  const target = (input && input.target) || 't1';
  const mark = { mark: 'SYNTH-CTX-state-7f30e2' };
  const ok = { kind: 'completed', target, credentials: { secret: TOKEN } };
  const failed = { kind: 'failed', reason: 'SYNTH-REASON-state-2d81' };
  if (sub === 'probe-cb-reg' && isObj && req.op === 'begin') {
    out({ kind: 'interaction', url: 'http://127.0.0.1:9/synth-i0/authorize', wait: { type: 'callback' }, context: mark });
  } else if (sub === 'probe-bad-reg' && isObj && req.op === 'begin') {
    if (mode === 'unknown-kind') out({ kind: 'mystery', target, credentials: { secret: TOKEN } });
    else if (mode === 'completed-no-credentials') out({ kind: 'completed', target });
    else if (mode === 'not-json') process.stdout.write('this line is not json\n');
    else if (mode === 'two-lines') {
      out(ok);
      out(ok);
    } else if (mode === 'exit-nonzero') {
      process.stdout.write(JSON.stringify(ok) + '\n', () => process.exit(3));
      return;
    } else if (mode === 'oversize') out({ ...ok, pad: 'x'.repeat(LIMIT + 1) });
    else if (mode === 'timeout') {
      setInterval(() => {}, 1000);
      return;
    } else if (mode === 'wrong-target') out({ kind: 'completed', target: target + '-other', credentials: { secret: TOKEN } });
    else if (mode === 'bad-screen') out({ kind: 'input', screen: { title: 42, fields: 'not-a-list' }, context: mark });
    else out(failed);
  } else {
    out(failed);
  }
  process.stdout.write('', () => process.exit(0));
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

/// 未確定: 通常の葉が使う資格情報の宣言の形。仕様 289 行は key の名前と要否を P-12 とし、
/// 391 行・550 行は `targetBinding`（`credentialRef` と `targetArg`）と書く。形が変わったら、この関数だけを直す。
fn use_binding(credential_ref: &str) -> Value {
    json!({ "credentialRef": credential_ref, "targetArg": "target" })
}

/// 通常の実行の入口（道具 `superbash-command`）の引数の形。既存の `tests/gitea_scope_e2e.rs` の呼出しによる。
fn run_args(command: &str, args: Value) -> Value {
    json!({ "action": "execute", "name": command, "args": args })
}

/// 合成の toolset を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path, config_file: &Path) {
    let reg = |name: &str, cred: &str| {
        json!({
            "name": name,
            "description": format!("登録を宣言する合成の command（{name}）。"),
            "tool": "reg-cli",
            "register": {
                "available": true,
                "credentialRef": cred,
                "screen": {
                    "title": format!("{name} の登録"),
                    "fields": [{ "name": "target", "label": "対象", "required": true }]
                },
                "submit": { "command": format!("{name} {name}-reg") }
            },
            "subcommands": [{
                "name": format!("{name}-reg"),
                "description": format!("合成の登録コマンド（{name}-reg）。"),
                "spec": { "usage": format!("reg-cli {name}-reg"), "in": { "options": {} } }
            }]
        })
    };
    let probe_use = json!({
        "name": "probe-use",
        "description": "資格情報 probe を使う合成の通常の葉。",
        "tool": "reg-cli",
        "spec": {
            "subcommand": "probe-use",
            "usage": "reg-cli probe-use",
            "in": { "options": { "target": { "flag": "--target", "type": "string", "description": "対象" } } }
        },
        "targetBinding": use_binding("probe")
    });
    let config = json!({
        "name": "register-v12-state-tools",
        "description": "登録（v12）の状態機械の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe"),
            reg("probe-cb", "probe-c"),
            reg("probe-fail", "probe-f"),
            reg("probe-bad", "probe-b"),
            probe_use
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "register-v12-state-tools",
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
    let config_lit = serde_json::to_string(config_file.to_str().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS
            .replace("__RECORD_DIR__", &record_lit)
            .replace("__CONFIG_FILE__", &config_lit)
            .replace("__STDOUT_LIMIT__", &STEP_STDOUT_LIMIT.to_string()),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// `sub` の記録（起動 1 回が 1 行）。
fn records(record: &Path, sub: &str) -> Vec<Value> {
    match fs::read_to_string(record.join(format!("{sub}.jsonl"))) {
        Ok(t) => t
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// 全ての登録コマンド・葉の起動の回数。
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

fn status(r: &CallToolResult) -> String {
    sc(r)["status"].as_str().unwrap_or("").to_string()
}

/// 結果のどこにも、目印の文字列が無い。
fn assert_absent(what: &str, r: &CallToolResult, needles: &[&str]) {
    let all = serde_json::to_string(r).unwrap();
    for n in needles {
        assert!(!all.contains(n), "{what}: 結果に {n} がある: {all}");
    }
}

/// 正規の登録の失敗終端: `status` が `failed`、`code` が `registration_failed`（仕様 5.10 の表）。
/// 個別コマンドの `reason` の文・合成の値が結果に無く、入力の画面・欄へ切り替わっていない。
fn assert_failed(what: &str, r: &CallToolResult) {
    assert_eq!(
        status(r),
        "failed",
        "{what}: failed で無い: {} {}",
        sc(r),
        text(r)
    );
    assert_eq!(
        sc(r)["code"],
        "registration_failed",
        "{what}: code が違う: {}",
        sc(r)
    );
    assert_absent(what, r, &[SYNTH_REASON, SYNTH_TOKEN, SYNTH_CTX]);
    assert!(
        sc(r)["screen"].is_null(),
        "{what}: 入力の画面が出た: {}",
        sc(r)
    );
    assert!(
        sc(r)["stepId"].is_null(),
        "{what}: 入力待ちの stepId が出た: {}",
        sc(r)
    );
}

/// scope の拒否: 結果（またはプロトコルの error）の全体に `want` が在り、他の scope の code が無い。
/// 見方は既存の `tests/gitea_scope_e2e.rs` と同じ。
fn assert_scope_code(what: &str, all: &str, want: &str) {
    assert!(all.contains(want), "{what}: {want} で無い: {all}");
    for other in SCOPE_CODES.iter().filter(|c| **c != want) {
        assert!(!all.contains(other), "{what}: {other} が出ている: {all}");
    }
}

async fn connect(server: &Server, project: Option<&'static str>) -> Conn {
    connect_url(server.url(), project).await
}

/// `connect` と同じ接続を、`url` へ行う（T-26 が中継の address へ繋ぐ為）。
async fn connect_url(url: String, project: Option<&'static str>) -> Conn {
    let mut headers = HashMap::new();
    if let Some(p) = project {
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_static(p),
        );
    }
    let config = StreamableHttpClientTransportConfig::with_uri(url).custom_headers(headers);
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

/// 結果（またはプロトコルの error）の全体を文字列にする。
async fn call_text(c: &Conn, name: &'static str, args: Value) -> String {
    match try_call(c, name, args).await {
        Ok(r) => serde_json::to_string(&r).unwrap(),
        Err(e) => e,
    }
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

/// MCP セッションを持たない、header の無い生の HTTP の要求（`tools/call` を 1 つ）。応答の全体を返す。
/// 送り方は既存の `tests/connection.rs` の生の HTTP と同じ。
async fn raw_call(addr: SocketAddr, name: &str, args: Value) -> String {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": args }
    })
    .to_string();
    tokio::task::spawn_blocking(move || {
        let req = format!(
            "POST /mcp?repo=acme@consumer HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
             Accept: application/json, text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut raw = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match s.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => raw.extend_from_slice(&buf[..n]),
            }
        }
        String::from_utf8_lossy(&raw).into_owned()
    })
    .await
    .unwrap()
}

/// 8.2 の接続 a1（proj-a）・b1（proj-b）・x1（型に合わない header）を持つ環境。
struct Env {
    record: PathBuf,
    config: PathBuf,
    server: Server,
    a1: Conn,
    b1: Conn,
    x1: Conn,
}

impl Env {
    async fn new(name: &str) -> Env {
        let sb = Sandbox::new(name);
        let record = sb.root.join("v12-record");
        let toolset = sb.root.join("v12-toolset");
        let config = sb.root.join("v12-mode.json");
        fs::create_dir_all(&record).unwrap();
        fs::create_dir_all(&toolset).unwrap();
        write_toolset(&toolset, &record, &config);
        let server = start_server(&sb, &toolset, None).await;
        let a1 = connect(&server, Some("proj-a")).await;
        let b1 = connect(&server, Some("proj-b")).await;
        let x1 = connect(&server, Some(BAD_HEADER)).await;
        Env {
            record,
            config,
            server,
            a1,
            b1,
            x1,
        }
    }

    /// `probe-bad` の設定を切り替える。
    fn set_mode(&self, mode: &str) {
        fs::write(&self.config, json!({ "mode": mode }).to_string()).unwrap();
    }

    async fn close(self) {
        let _ = self.a1.cancel().await;
        let _ = self.b1.cancel().await;
        let _ = self.x1.cancel().await;
        self.server.stop().await;
    }
}

/// a1 で `command` に `register_submit`（target=t1）を 1 回送る。
async fn begin(env: &Env, command: &str) -> CallToolResult {
    let uri = screen_uri(&env.a1, command).await;
    submit(
        &env.a1,
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await
}

// 固定差分での確認（2026-12-30、Board 指示 bb-q97tvs）: #47 の候補 f8799ec と #95 の a32aa4e5 を merge した tree（5594784）に、
// この branch の試験を重ねて 1 回だけ実行した。この file の T-23・T-59 は、下の T-13 の手順で `probe-cb` が待機中に成らず
// failed / registration_failed で止まる。T-26 は、その時点では常に false を返す stub（`disable_callback_url`）で止まっていた。
// その stub は廃止した（Board 指示 bb-tuod7q）。T-26 は実際の `begin` の記録と結果を直接確かめる。
// 理由: 外から起動した server へ callback URL を供給する入口が未定義。f8799ec の製品側の `Events::new` は全て None を渡し、
// a32aa4e5 の main.rs・cli.rs・http.rs・server.rs にも供給口は見つからない。試験の側で入口を作る事（新しい製品 API）はしない。
// 同じ条件のうち crate 内の fixture で見える範囲は、crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる:
// `register_v12_internal_t23_cancel_after_callback_wait_never_puts`・
// `register_v12_internal_callback_wait_without_callback_url_fails_t26`・
// `register_v12_internal_t59_other_connection_cancel_never_puts`・
// `register_v12_internal_callback_wait_with_callback_url_waits`。
// 外の T-23・T-59 の条件は削っていない。入口が決まるまで Red のまま残す。T-26 の条件（起動 1 回・`startHasCallbackUrl` が false・
// failed / registration_failed・action 無し）も削っていない。

/// T-13 の手順: a1 で `probe-cb` を開始する。結果は待機中。登録 ID を返す。
async fn begin_callback_wait(env: &Env, what: &str) -> String {
    let before = launches(&env.record);
    let r = begin(env, "probe-cb").await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "{what}（T-13 の手順）: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    assert_eq!(
        status(&r),
        "waiting",
        "{what}（T-13 の手順）: 待機中で無い: {} {}",
        sc(&r),
        text(&r)
    );
    sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}（T-13 の手順）: registrationId が無い: {}", sc(&r)))
        .to_string()
}

/// T-23（取消の部分）: T-13 の後に `register_cancel`。結果は `cancelled`。登録コマンドは起きない。`put` は呼ばれない。
/// 取消の後に callback を送る部分は、callback の試験 file が扱う。
#[tokio::test]
async fn cancel_after_callback_wait_is_cancelled_t23() {
    let env = Env::new("v12-state-t23").await;
    let id = begin_callback_wait(&env, "T-23").await;
    let before = launches(&env.record);
    let r = call_named(&env.a1, "register_cancel", json!({ "registrationId": id })).await;
    assert!(
        !is_error(&r),
        "T-23: register_cancel が誤り: {} {}",
        sc(&r),
        text(&r)
    );
    assert_eq!(
        status(&r),
        "cancelled",
        "T-23: cancelled で無い: {}",
        sc(&r)
    );
    assert_eq!(
        sc(&r)["registrationId"],
        id.as_str(),
        "T-23: registrationId が違う: {}",
        sc(&r)
    );
    assert_absent("T-23", &r, &[SYNTH_CTX, SYNTH_TOKEN]);
    assert_eq!(
        launches(&env.record),
        before,
        "T-23: 取消で登録コマンドが起きた"
    );
    // `put` の呼出し回数（期待 0 回・T-23）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// 試験の中の TCP の中継（合成の fixture）。loopback の空き port で受け、本体（`to`。loopback）へそのまま流す。中身は替えない。
/// client がこの address へ繋ぐと、要求の Host は `127.0.0.1:<中継の port>` に成る（許可済みの Host で、port だけが
/// 本体の bind と違う）。本体の起動・設定は変えない。loopback の外では待ち受けない。
async fn forward(to: SocketAddr) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            tokio::spawn(async move {
                if let Ok(mut upstream) = tokio::net::TcpStream::connect(to).await {
                    let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
                }
            });
        }
    });
    (addr, task)
}

/// T-26: callback URL を渡していない登録処理で、登録コマンドが `wait: callback` を返すと `failed`。
#[tokio::test]
async fn callback_wait_without_callback_url_fails_t26() {
    // callback URL が実際に渡らない条件で `begin` を呼ぶ: 許可済みの Host（`127.0.0.1`）だが、port が本体の bind と違う
    // （loopback の中継を通す。#177 の技術 I/F、Board bb-j04gnv。本人の ADR が port の細目まで決めたという意味では無い）。
    // 直接の接続は、#177 から接続先の Host で callback URL を渡すので、T-26 の前提（URL 無し）に成らない（#178）。
    // 起動の引数・env は足さない。失敗の期待（起動 1 回・`startHasCallbackUrl` が false・failed・action 無し）は変えない。
    // `callbackUrl` が渡っていない事は仮定せず、登録コマンドが受けた `begin` の記録（`startHasCallbackUrl`）で確かめる。
    let env = Env::new("v12-state-t26").await;
    let (via, relay) = forward(env.server.addr).await;
    assert_ne!(
        via.port(),
        env.server.addr.port(),
        "T-26: 中継の port が本体と同じ"
    );
    let url = env
        .server
        .url()
        .replace(&env.server.addr.to_string(), &via.to_string());
    assert!(
        url.contains(&via.to_string()),
        "T-26: 中継の URL を作れていない: {url}"
    );
    let c = connect_url(url, Some("proj-a")).await;
    let uri = screen_uri(&c, "probe-cb").await;
    let r = submit(
        &c,
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await;
    let rec = records(&env.record, "probe-cb-reg");
    assert_eq!(rec.len(), 1, "T-26: 登録コマンドの起動が 1 回で無い");
    assert_eq!(
        rec[0]["startHasCallbackUrl"], false,
        "T-26: begin に callbackUrl が渡っている: {}",
        rec[0]
    );
    assert_failed("T-26", &r);
    assert!(
        sc(&r)["action"].is_null(),
        "T-26: action が在る: {}",
        sc(&r)
    );
    // `put` の呼出し回数（期待 0 回・T-26）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    let _ = c.cancel().await;
    relay.abort();
    env.close().await;
}

/// T-30（probe-fail）: 登録コマンドが `failed` を返すと、結果は `failed`。`reason` の文は結果に無い。
#[tokio::test]
async fn failed_step_ends_failed_without_reason_t30() {
    let env = Env::new("v12-state-t30-fail").await;
    let r = begin(&env, "probe-fail").await;
    assert_failed("T-30（probe-fail）", &r);
    // `put` の呼出し回数（期待 0 回・T-30（probe-fail））は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-30（probe-bad）: 検査に通らない応答（「時間切れ」を除く 8 つの設定）は、どれも `failed`。
#[tokio::test]
async fn invalid_step_responses_end_failed_t30() {
    let env = Env::new("v12-state-t30-bad").await;
    for mode in BAD_MODES {
        let what = format!("T-30（probe-bad {mode}）");
        env.set_mode(mode);
        let before = records(&env.record, "probe-bad-reg").len();
        let r = begin(&env, "probe-bad").await;
        let rec = records(&env.record, "probe-bad-reg");
        assert!(
            rec.len() > before,
            "{what}: 登録コマンドが起きていない（設定が効いていない）: {}",
            sc(&r)
        );
        assert_eq!(
            rec[rec.len() - 1]["mode"],
            mode,
            "{what}: 登録コマンドの設定が違う"
        );
        assert_failed(&what, &r);
        // `put` の呼出し回数（期待 0 回・この試験の各設定）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    }
    env.close().await;
}

// T-30（probe-bad 時間切れ）: 登録コマンドが終わらない時の failed / registration_failed と `put` 0 回は、crate 内試験
// （src/mcp/register_v12_internal_tests.rs の `register_v12_internal_t30_step_timeout_never_puts`）が短い step timeout で確かめる。
// 外からは step timeout（既定 10 分）を縮める入口が無い。

/// T-39: x1（型に合わない header）で `register_submit` と `probe-use`。どちらも `scope_invalid`。登録コマンドも葉も起きない。
#[tokio::test]
async fn invalid_header_is_scope_invalid_t39() {
    let env = Env::new("v12-state-t39").await;
    let uri = screen_uri(&env.a1, "probe-direct").await;
    let before = launches(&env.record);
    let j = call_text(
        &env.x1,
        "register_submit",
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await;
    assert_scope_code("T-39（register_submit）", &j, "scope_invalid");
    let j = call_text(
        &env.x1,
        "superbash-command",
        run_args("probe-use", json!({ "target": SYNTH_TARGET })),
    )
    .await;
    assert_scope_code("T-39（probe-use）", &j, "scope_invalid");
    assert_eq!(
        launches(&env.record),
        before,
        "T-39: 登録コマンドか葉が起きた"
    );
    env.close().await;
}

/// T-58: header が無く、MCP セッションが割り当てられていない HTTP の要求で `register_submit` と `probe-use`。
/// どちらも `scope_unbound`。登録コマンドも葉も起きない。
#[tokio::test]
async fn sessionless_request_without_header_is_scope_unbound_t58() {
    let env = Env::new("v12-state-t58").await;
    let uri = screen_uri(&env.a1, "probe-direct").await;
    let before = launches(&env.record);
    let reply = raw_call(
        env.server.addr,
        "register_submit",
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await;
    assert_scope_code("T-58（register_submit）", &reply, "scope_unbound");
    let reply = raw_call(
        env.server.addr,
        "superbash-command",
        run_args("probe-use", json!({ "target": SYNTH_TARGET })),
    )
    .await;
    assert_scope_code("T-58（probe-use）", &reply, "scope_unbound");
    assert_eq!(
        launches(&env.record),
        before,
        "T-58: 登録コマンドか葉が起きた"
    );
    env.close().await;
}

/// T-59（callback を送る前まで）: b1 が a1 の `registrationId` で `register_cancel` すると、登録 ID が無い時と同じ結果。
/// その後、a1 の `register_cancel` と `register_status` の結果は `cancelled`。登録コマンドは起きない。`put` は呼ばれない。
/// 最後に callback を送る部分は、callback の試験 file が扱う。
#[tokio::test]
async fn cancel_from_other_connection_is_same_as_unknown_id_t59() {
    let env = Env::new("v12-state-t59").await;
    let id = begin_callback_wait(&env, "T-59").await;
    let before = launches(&env.record);

    let unknown = call_named(
        &env.b1,
        "register_cancel",
        json!({ "registrationId": "synthetic-unknown-registration-id" }),
    )
    .await;
    let other = call_named(&env.b1, "register_cancel", json!({ "registrationId": id })).await;
    assert!(
        is_error(&unknown),
        "T-59: 登録 ID が無い時の結果が誤りで無い: {}",
        sc(&unknown)
    );
    assert_eq!(
        sc(&unknown)["code"],
        "not_found",
        "T-59: 登録 ID が無い時の code が違う: {}",
        sc(&unknown)
    );
    assert_eq!(
        is_error(&other),
        is_error(&unknown),
        "T-59: b1 の結果が、登録 ID が無い時と違う: {}",
        sc(&other)
    );
    assert_eq!(
        sc(&other)["code"],
        sc(&unknown)["code"],
        "T-59: b1 の code が、登録 ID が無い時と違う: {}",
        sc(&other)
    );
    assert_ne!(
        status(&other),
        "cancelled",
        "T-59: b1 が a1 の登録処理を取り消せた: {}",
        sc(&other)
    );
    assert_absent(
        "T-59（b1）",
        &other,
        &[SYNTH_CTX, SYNTH_TOKEN, SYNTH_I0_URL],
    );

    let r = call_named(&env.a1, "register_cancel", json!({ "registrationId": id })).await;
    assert!(
        !is_error(&r),
        "T-59: a1 の register_cancel が誤り（b1 の呼出しで登録処理が変わった）: {} {}",
        sc(&r),
        text(&r)
    );
    assert_eq!(
        status(&r),
        "cancelled",
        "T-59: a1 の register_cancel が cancelled で無い: {}",
        sc(&r)
    );
    let r = call_named(&env.a1, "register_status", json!({ "registrationId": id })).await;
    assert_eq!(
        status(&r),
        "cancelled",
        "T-59: a1 の register_status が cancelled で無い: {} {}",
        sc(&r),
        text(&r)
    );
    assert_absent("T-59（a1）", &r, &[SYNTH_CTX, SYNTH_TOKEN]);
    assert_eq!(launches(&env.record), before, "T-59: 登録コマンドが起きた");
    // `put` の呼出し回数（期待 0 回・T-59）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}
