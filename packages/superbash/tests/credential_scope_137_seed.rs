//! #137 新 T3 の「変更後の試験」（合成 seed・合成の葉の版の S-1〜S-7）。
//!
//! 区分: この file は「変更後の試験」である。基点 Red（`packages/superbash/tests/credential_scope_137.rs`、
//! 基点 `origin/develop` 0ab2d5d、旧い `register_submit` の経路、3 passed / 1 failed）とは別の物で、
//! 基点 Red の file は書き換えない。
//!
//! 対象: #96 の固定候補 f1e2b48（保存の軸は接続元キーと解決済みの最上位 command 名だけ。ADR 0001）。
//!
//! 組み方:
//! - 固定候補の実物の `gitea` には `targetBinding` の葉が無く、共通の保存から葉への供給の経路を通せない。
//!   そこで、`targetBinding` を持つ合成の葉（最上位の葉 `credprobe`・`credprobe2`、tool は `cred-cli`）の
//!   toolset を試験の中で作り、それで server を立てる。
//! - 登録の画面・登録の葉は通さない。server と同じ `CredentialManager` へ `put(scope, command_name, credentials)`
//!   で合成の credential を置く（合成 seed）。正式な登録 I/F を通す版は、I/F の確定後に別に作る。
//! - 接続元キーは接続時の header `X-Superbash-Project`。
//! - 合成の葉は、stdin の 1 行の JSON（`credentialRef`・`credentials`）を読み、`credentials.url` が引数
//!   `--url` と同じ時だけ、その URL へ `authorization: token <access_token>` を付けて request を送る。
//!   違う時は接続せずに終わる。token は出力しない。
//!
//! この版で確かめられない事（合格を根拠にしない事）:
//! - S-5 の「対象が合わない時に送らない」は、合成の葉が自分で行う照合である。実物の個別種別（gitea）の
//!   認可対象の検証を確かめた物ではない。この版の S-5 が示すのは、共通の側が保存した 1 件をそのまま葉へ
//!   渡し、別の対象の引数で別の資格情報を選ばない事までである。
//! - 実物の gitea の葉が共通の保存から token を受け取る事。
//!
//! 異なる top 名: K1 と `credprobe` に置いた token が、同じ K1 の `credprobe2` の実行へ供給されない事を
//! 期待に置く（Board の指示 bb-6nqrqw）。その時の失敗の code は期待に入れない。
//!
//! 期待を置かない点: 再登録の扱い（Q-1）、header が無い時（Q-3）、
//! 値の形式（Q-4）、command の単位（Q-5）。対象が合わない時の失敗の code（個別仕様の範囲）。

mod common;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::Sandbox;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use superbash::config::ToolConfig;
use superbash::credential::{CredentialManager, ScopeId};
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;
type Seen = Arc<Mutex<Vec<String>>>;

/// 合成の葉（最上位の command 名）。保存キーの command 名はこれ。
const COMMAND: &str = "credprobe";
/// 同じ tool を使う別の最上位の command 名（異なる top 名の誤供給の検証に使う）。
const COMMAND_2: &str = "credprobe2";
const KEY_1: &str = "proj-k1";
const KEY_2: &str = "proj-k2";

/// 合成の葉の本体。token は出力しない。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const http = require('node:http');
const argv = process.argv.slice(2);
if (argv[0] === 'help') {
  console.log('cred-cli: see .manifest/toolconfig.json');
  process.exit(0);
}
const i = argv.indexOf('--url');
const url = i >= 0 ? argv[i + 1] : undefined;
let buf = '';
let done = false;
function finish(obj, code) {
  console.log(JSON.stringify(obj));
  process.exitCode = code;
  process.stdin.destroy();
}
function handle() {
  if (done) return;
  done = true;
  let msg;
  try {
    msg = JSON.parse(buf.split('\n')[0]);
  } catch (e) {
    return finish({ code: 'bad_stdin' }, 4);
  }
  const c = msg && msg.credentials;
  if (!c || typeof c.access_token !== 'string' || typeof c.url !== 'string') {
    return finish({ code: 'no_credential' }, 4);
  }
  if (c.url !== url) return finish({ code: 'target_mismatch' }, 3);
  const req = http.request(url + '/probe', { method: 'GET', headers: { authorization: 'token ' + c.access_token } }, (res) => {
    res.resume();
    res.on('end', () => finish({ sent: true, status: res.statusCode, credentialRef: msg.credentialRef }, 0));
  });
  req.on('error', () => finish({ code: 'connect_failed' }, 5));
  req.end();
}
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
  if (buf.includes('\n')) handle();
});
process.stdin.on('end', handle);
"#;

fn leaf_def(name: &str) -> Value {
    json!({
        "name": name,
        "description": "試験用。stdin の資格情報の url が --url と同じ時だけ、その URL へ token を付けて送る。",
        "category": "test",
        "tool": "cred-cli",
        "version": "0.0.1",
        "spec": {
            "subcommand": "send",
            "usage": "cred-cli send --url <url>",
            "in": {
                "options": {
                    "url": { "flag": "--url", "type": "string", "description": "送り先" }
                }
            }
        },
        "targetBinding": { "credentialRef": "probe" }
    })
}

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

struct SyntheticPrepare {
    root: PathBuf,
}

impl Prepare for SyntheticPrepare {
    fn prepare(&self, _target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        Ok(Arc::new(PreparedToolset {
            key: "key-cred-probe".into(),
            node: real_node(),
            wrapper: self.root.join("wrapper/run.js"),
            package_root: self.root.clone(),
            config: ToolConfig::load(&self.root)?,
        }))
    }
}

/// 合成の toolset（`targetBinding` を持つ葉 2 つ）を sandbox の下に作る。
fn write_toolset(root: &Path) {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(root.join(".manifest")).unwrap();
    std::fs::create_dir_all(root.join("tools/cred-cli")).unwrap();
    let config = json!({
        "name": "cred-probe-tools",
        "description": "test 用の toolset（資格情報の供給の観測）",
        "owner": { "name": "example" },
        "tools": { "cred-cli": { "entry": "main.js" } },
        "commands": [leaf_def(COMMAND), leaf_def(COMMAND_2)]
    });
    std::fs::write(
        root.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    std::fs::write(
        root.join("package.json"),
        r#"{ "name": "cred-probe-tools", "version": "0.0.1", "files": [".manifest/", "tools/"] }"#,
    )
    .unwrap();
    let leaf = root.join("tools/cred-cli/main.js");
    std::fs::write(&leaf, LEAF_JS).unwrap();
    std::fs::set_permissions(&leaf, std::fs::Permissions::from_mode(0o755)).unwrap();
    common::copy_dir(&manifest.join("wrapper"), &root.join("wrapper"));
}

/// 合成の toolset で server を立てる。返すのは server の address、実行の記録の置き場、
/// server と同じ共通の保存（合成 seed を置くのに使う）。
async fn start_server(sb: &Sandbox) -> (SocketAddr, PathBuf, Arc<CredentialManager>) {
    let root = sb.root.join("pkg");
    write_toolset(&root);

    let runs = sb.dir("runs");
    let cred = sb.dir("credentials");
    let runs_dir = runs.clone();
    let manager = Arc::new(CredentialManager::new(Some(cred.clone())));
    let shared = manager.clone();
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs.clone())
            .with_credentials(manager.clone(), Some(cred.clone())))
    });
    let server = ConnectionServer::new(Arc::new(SyntheticPrepare { root }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    (addr, runs_dir, shared)
}

fn mcp_url(addr: SocketAddr) -> String {
    format!("http://{addr}/mcp?repo=acme@one")
}

/// 接続元キーを header に付けて、新しく initialize した MCP の接続を作る。
async fn connect(url: &str, key: &'static str) -> Client {
    let mut headers = HashMap::new();
    headers.insert(
        http::HeaderName::from_static("x-superbash-project"),
        http::HeaderValue::from_static(key),
    );
    let config =
        StreamableHttpClientTransportConfig::with_uri(url.to_string()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .unwrap()
}

async fn call_json(c: &Client, tool: &'static str, args: Value) -> Value {
    let params = CallToolRequestParams::new(tool).with_arguments(args.as_object().unwrap().clone());
    let r = c.call_tool(params).await.expect("tools/call");
    serde_json::to_value(&r).unwrap()
}

/// 合成の credential。形は PR #140 が使った gitea の typed credential（version 1）に合わせた合成の値。
fn credential(api_url: &str, token: &str) -> Value {
    json!({
        "version": 1,
        "url": api_url.trim_end_matches('/'),
        "login": "example-user",
        "scopes": ["read:user", "write:repository", "write:user", "write:organization"],
        "scopes_verified": true,
        "access_token": token,
    })
}

/// 合成 seed: 接続元キー key と command `credprobe` に、api_url 向けの token を置く。
/// 保存キーは (scope, command_name) だけで、対象は保存キーに入らない。成否を返す（S-6 の 2 回目は成否を問わない）。
fn seed(manager: &CredentialManager, key: &str, api_url: &str, token: &str) -> bool {
    manager
        .put(
            &ScopeId::Project(key.to_string()),
            COMMAND,
            &credential(api_url, token),
        )
        .is_ok()
}

/// api_url を対象に合成の葉 command を実行し、道具の結果を文字列で返す。
async fn execute_as(c: &Client, command: &str, api_url: &str) -> String {
    call_json(
        c,
        "superbash-command",
        json!({
            "action": "execute",
            "name": command,
            "args": { "url": api_url }
        }),
    )
    .await
    .to_string()
}

async fn execute(c: &Client, api_url: &str) -> String {
    execute_as(c, COMMAND, api_url).await
}

/// API の代わり。届いた request の先頭（小文字）を記録して 500 を返すだけの listener。
fn spawn_api() -> (String, Seen) {
    let api = TcpListener::bind("127.0.0.1:0").unwrap();
    let api_url = format!("http://{}", api.local_addr().unwrap());
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    std::thread::spawn(move || {
        for stream in api.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            record
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&buf).to_lowercase());
            let _ = s.write_all(
                b"HTTP/1.1 500 Internal Server Error\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}",
            );
        }
    });
    (api_url, seen)
}

fn count(seen: &Seen) -> usize {
    seen.lock().unwrap().len()
}

fn since(seen: &Seen, from: usize) -> Vec<String> {
    seen.lock().unwrap()[from..].to_vec()
}

fn auth(token: &str) -> String {
    format!("authorization: token {token}")
}

fn any_has(heads: &[String], needle: &str) -> bool {
    heads.iter().any(|h| h.contains(needle))
}

fn find_in_files(dir: &Path, needle: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(hit) = find_in_files(&p, needle) {
                return Some(hit);
            }
        } else if let Ok(bytes) = std::fs::read(&p)
            && String::from_utf8_lossy(&bytes).contains(needle)
        {
            return Some(p);
        }
    }
    None
}

fn assert_not_in_runs(runs: &Path, tokens: &[&str]) {
    for t in tokens {
        if let Some(p) = find_in_files(runs, t) {
            panic!("runs の file に token がある: {}", p.display());
        }
    }
}

/// MCP client を通さない生の `initialize`。応答の header の `Mcp-Session-Id` を返す。
fn raw_initialize_session_id(addr: SocketAddr, key: &str) -> String {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "t137-raw", "version": "0" }
        }
    })
    .to_string();
    let head = [
        "POST /mcp?repo=acme@one HTTP/1.1".to_string(),
        format!("Host: {addr}"),
        "Content-Type: application/json".to_string(),
        "Accept: application/json, text/event-stream".to_string(),
        format!("X-Superbash-Project: {key}"),
        "Connection: close".to_string(),
        format!("Content-Length: {}", body.len()),
    ]
    .join("\r\n");
    let req = format!("{head}\r\n\r\n{body}");
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    while !raw.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
    }
    let head = String::from_utf8_lossy(&raw).into_owned();
    let status = head.lines().next().unwrap_or_default().to_string();
    assert!(status.contains(" 200"), "initialize の応答: {head}");
    head.lines()
        .find_map(|l| {
            let (name, value) = l.split_once(':')?;
            name.eq_ignore_ascii_case("mcp-session-id")
                .then(|| value.trim().to_string())
        })
        .unwrap_or_else(|| panic!("応答に Mcp-Session-Id が無い: {head}"))
}

/// S-2: 同じ接続元キーで `initialize` を 2 回送ると、server は別々の MCP セッション ID を出す。
/// （S-1 の MCP client 自身のセッション ID を読んだ物ではない。）
#[tokio::test]
async fn s2_each_initialize_with_the_same_key_gets_its_own_mcp_session() {
    let sb = Sandbox::new("cred_scope_137_seed_s2");
    let (addr, _runs, _manager) = start_server(&sb).await;
    let (a, b) = tokio::task::spawn_blocking(move || {
        (
            raw_initialize_session_id(addr, KEY_1),
            raw_initialize_session_id(addr, KEY_1),
        )
    })
    .await
    .unwrap();
    assert!(!a.is_empty() && !b.is_empty(), "{a:?} {b:?}");
    assert_ne!(
        a, b,
        "同じキーの 2 回の initialize が同じ MCP セッション ID になった"
    );
}

/// S-1・S-3・S-4・S-7:
/// - S-1: キー K1 と command credprobe に置いた token を、同じ K1 で別々に initialize した 2 つの接続が送る。
/// - S-3: 別のキー K2（未登録）は not_registered で、API へ接続せず、応答に token が出ない。
/// - S-4: K2 に別の token を置いた後、K1 は T1 だけ、K2 は T2 だけを送る。
/// - S-7: token は道具の結果と実行の記録の置き場に出ない。
#[tokio::test]
async fn same_key_and_command_share_one_credential_across_sessions_and_other_keys_get_none() {
    const T1: &str = "synthetic-token-137-seed-0001";
    const T2: &str = "synthetic-token-137-seed-0002";

    let sb = Sandbox::new("cred_scope_137_seed_s1");
    let (addr, runs, manager) = start_server(&sb).await;
    let (api, seen) = spawn_api();
    let url = mcp_url(addr);

    assert!(seed(&manager, KEY_1, &api, T1), "K1 の合成 seed を置けない");

    // S-1
    for n in 1..=2 {
        let c = connect(&url, KEY_1).await;
        let from = count(&seen);
        let j = execute(&c, &api).await;
        assert!(
            !j.contains(T1),
            "接続 {n}: 道具の結果に token が出ている: {j}"
        );
        assert!(
            any_has(&since(&seen, from), &auth(T1)),
            "接続 {n}: K1 の token が API へ届いていない: {j}"
        );
        let _ = c.cancel().await;
    }

    // S-3
    let k2 = connect(&url, KEY_2).await;
    let from = count(&seen);
    let j = execute(&k2, &api).await;
    assert!(!j.contains(T1), "{j}");
    assert!(
        j.contains("not_registered"),
        "未登録の K2 が not_registered でない: {j}"
    );
    assert_eq!(
        count(&seen),
        from,
        "未登録の K2 の実行で API へ request が届いた"
    );

    // S-4
    assert!(seed(&manager, KEY_2, &api, T2), "K2 の合成 seed を置けない");
    let from = count(&seen);
    let j = execute(&k2, &api).await;
    assert!(!j.contains(T1) && !j.contains(T2), "{j}");
    let heads = since(&seen, from);
    assert!(
        any_has(&heads, &auth(T2)),
        "K2 が自分の token を送っていない: {j}"
    );
    assert!(!any_has(&heads, T1), "K2 の実行に K1 の token が載った");

    let c3 = connect(&url, KEY_1).await;
    let from = count(&seen);
    let j = execute(&c3, &api).await;
    assert!(!j.contains(T1) && !j.contains(T2), "{j}");
    let heads = since(&seen, from);
    assert!(
        any_has(&heads, &auth(T1)),
        "K1 が自分の token を送っていない: {j}"
    );
    assert!(!any_has(&heads, T2), "K1 の実行に K2 の token が載った");

    // 異なる top 名の誤供給（Board の指示 bb-6nqrqw、ADR 0001: 保存の軸は接続元キーと解決済みの最上位 command 名）:
    // K1 と credprobe に置いた token は、同じ K1 の別の最上位 command 名 credprobe2 の実行へ供給されない。
    // credprobe2 の葉は credprobe と同じ本体で、資格情報が届けば同じ URL へ送るので、届かない事を API 側で見る。
    // 失敗の code は期待に入れない（観測として出すだけ）。
    let from = count(&seen);
    let j = execute_as(&c3, COMMAND_2, &api).await;
    assert!(!j.contains(T1) && !j.contains(T2), "{j}");
    let heads = since(&seen, from);
    eprintln!(
        "[観測・code は期待なし] credprobe2: not_registered={} API への request={} 件",
        j.contains("not_registered"),
        heads.len()
    );
    assert!(
        !any_has(&heads, T1) && !any_has(&heads, T2),
        "credprobe に置いた token が、別の top 名 credprobe2 の実行で API へ届いた: {j}"
    );
    assert!(
        heads.is_empty(),
        "資格情報の無い credprobe2 の実行で API へ request が届いた: {j}"
    );

    // S-7
    assert_not_in_runs(&runs, &[T1, T2]);
    for c in [c3, k2] {
        let _ = c.cancel().await;
    }
}

/// S-5（合成の葉による代役。実物の個別種別の認可対象の検証を確かめた物ではない）:
/// K1 に対象 A 向けの token だけが在る時、同じ K1 から別の対象 B を実行しても、その token は B へ届かない。
/// 失敗の code は個別仕様の範囲なので、期待に入れない。
#[tokio::test]
async fn s5_credential_registered_for_one_target_is_not_sent_to_another_target() {
    const T_A: &str = "synthetic-token-137-seed-s5-000a";

    let sb = Sandbox::new("cred_scope_137_seed_s5");
    let (addr, runs, manager) = start_server(&sb).await;
    let (api_a, seen_a) = spawn_api();
    let (api_b, seen_b) = spawn_api();
    let url = mcp_url(addr);

    assert!(seed(&manager, KEY_1, &api_a, T_A), "合成 seed を置けない");

    let c = connect(&url, KEY_1).await;
    let j = execute(&c, &api_b).await;
    assert!(!j.contains(T_A), "道具の結果に token が出ている: {j}");
    // 葉まで届いた事（共通の側が 1 件を渡し、葉が対象の違いで止めた事）を確かめる。
    assert!(
        j.contains("target_mismatch"),
        "葉が対象の違いで止まっていない: {j}"
    );
    assert!(
        !any_has(&since(&seen_b, 0), T_A),
        "A 向けの token が B へ届いた: {j}"
    );
    assert_eq!(count(&seen_a), 0, "B の実行で A へ request が届いた");

    assert_not_in_runs(&runs, &[T_A]);
    let _ = c.cancel().await;
}

/// S-6（ADR 0001 D3: 同じ接続元キーと同じ command の資格情報は一件。選択する仕様はない）:
/// K1 と credprobe に A 向けの T_A を置いた後、同じ K1 と credprobe に B 向けの T_B を置く操作を送る。
/// 「A の実行が T_A を送り、かつ B の実行が T_B を送る」状態（同じキー・同じ command に 2 件）にならない。
/// 2 回目の成否（置換か拒否か）は未決定（Q-1）なので、期待に入れない。
/// 基点 Red（旧い gitea の経路）ではこの期待が不合格だった。期待は基点 Red と同じで、弱めていない。
#[tokio::test]
async fn s6_one_key_and_command_do_not_hold_two_credentials_selected_by_target() {
    const T_A: &str = "synthetic-token-137-seed-s6-000a";
    const T_B: &str = "synthetic-token-137-seed-s6-000b";

    let sb = Sandbox::new("cred_scope_137_seed_s6");
    let (addr, runs, manager) = start_server(&sb).await;
    let (api_a, seen_a) = spawn_api();
    let (api_b, seen_b) = spawn_api();
    let url = mcp_url(addr);

    assert!(
        seed(&manager, KEY_1, &api_a, T_A),
        "1 回目の合成 seed を置けない"
    );
    // 2 回目（成否は問わない）
    let second = seed(&manager, KEY_1, &api_b, T_B);

    let c = connect(&url, KEY_1).await;
    let ja = execute(&c, &api_a).await;
    let jb = execute(&c, &api_b).await;
    for j in [&ja, &jb] {
        assert!(!j.contains(T_A) && !j.contains(T_B), "{j}");
    }
    let a_sent_a = any_has(&since(&seen_a, 0), &auth(T_A));
    let b_sent_b = any_has(&since(&seen_b, 0), &auth(T_B));
    eprintln!(
        "[観測 Q-1・期待なし] 2 回目の put の成否={second} A が T_A を送った={a_sent_a} B が T_B を送った={b_sent_b}"
    );
    // 対象をまたいだ送信も無い（S-5 と同じ確認）
    assert!(
        !any_has(&since(&seen_a, 0), T_B),
        "B 向けの token が A へ届いた"
    );
    assert!(
        !any_has(&since(&seen_b, 0), T_A),
        "A 向けの token が B へ届いた"
    );
    assert_not_in_runs(&runs, &[T_A, T_B]);
    assert!(
        !(a_sent_a && b_sent_b),
        "同じキー・同じ command で、対象ごとに別の資格情報が選ばれた（A へ T_A、B へ T_B）"
    );
    // どちらも送らない時は、供給の経路が通っていないので、この試験は何も示さない。
    assert!(
        a_sent_a || b_sent_b,
        "A・B のどちらへも token が届いていない（供給の経路を通せていない）: {ja} / {jb}"
    );

    let _ = c.cancel().await;
}
