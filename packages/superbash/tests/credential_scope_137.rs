//! #137 新 T3（ADR 0001 準拠）の独立試験。合成の対照・Red 実証であり、最終の合格条件ではない。
//!
//! 位置づけ（Board の指示 bb-039zl1）:
//! - 基点は `origin/develop` 0ab2d5d。登録は旧い `register_submit` の token 手入力の経路を使う。
//!   この経路は今回の正式な仕様ではない。この file の合否を、新 T3 の最終の合格条件にしない。
//! - #145 の確定後は、共通管理の合成 seed か正式な登録 I/F と、接続時の header で作り直す。
//!
//! 確かめる事: 接続元キー（HTTP header `X-Superbash-Project` の値）と command で資格情報が決まる事を、
//! 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）で確かめる。
//! 使う I/F は基点に在る物だけ（header、`register_submit`、`superbash-command`）。
//! API は合成の listener、token は合成の値。ケース番号は docs/handoff-137-credential-scope-test.md の 2 章。
//! 未決定の点（再登録の扱い、command 間の共有、header が無い時、値の形式、command の単位）の期待は置かない。

mod common;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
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
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;
type Seen = Arc<Mutex<Vec<String>>>;

const SCREEN: &str = "ui://superbash/register?command=gitea";
const KEY_1: &str = "proj-k1";
const KEY_2: &str = "proj-k2";

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// 実物の wrapper・node・commands の toolset で動く準備（取得と依存の導入はしない）。
struct CommandsPrepare {
    root: PathBuf,
}

impl Prepare for CommandsPrepare {
    fn prepare(&self, _target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        Ok(Arc::new(PreparedToolset {
            key: "key-commands".into(),
            node: real_node(),
            wrapper: self.root.join("wrapper/run.js"),
            package_root: self.root.clone(),
            config: ToolConfig::load(&self.root)?,
        }))
    }
}

/// 実物の commands の toolset で server を立てる（gitea_scope_e2e.rs と同じ組み方）。
/// 返すのは server の address と、実行の記録の置き場。
async fn start_server(sb: &Sandbox) -> (SocketAddr, PathBuf) {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commands = manifest.join("../commands");
    assert!(
        commands.join("tools/gitea/dist/main.mjs").is_file(),
        "gitea の dist が無い。packages/commands を build してから実行する"
    );
    let root = sb.root.join("pkg");
    common::copy_dir(&commands.join(".manifest"), &root.join(".manifest"));
    common::copy_dir(&commands.join("tools"), &root.join("tools"));
    std::fs::copy(commands.join("package.json"), root.join("package.json")).unwrap();
    common::copy_dir(&manifest.join("wrapper"), &root.join("wrapper"));
    std::fs::create_dir_all(root.join("dispatch")).unwrap();
    std::fs::copy(
        manifest.join("wrapper/dispatch.mjs"),
        root.join("dispatch/run.mjs"),
    )
    .unwrap();

    let runs = sb.dir("runs");
    let cred = sb.dir("credentials");
    let runs_dir = runs.clone();
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs.clone()).with_credential_root(cred.clone()))
    });
    let server = ConnectionServer::new(Arc::new(CommandsPrepare { root }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    (addr, runs_dir)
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

/// 道具を呼び、結果の全体を JSON にして返す。
async fn call_json(c: &Client, tool: &'static str, args: Value) -> Value {
    let params = CallToolRequestParams::new(tool).with_arguments(args.as_object().unwrap().clone());
    let r = c.call_tool(params).await.expect("tools/call");
    serde_json::to_value(&r).unwrap()
}

/// 登録画面の送信（gitea の token を api_url の接続先に登録する）。旧い手入力の経路。
async fn submit(c: &Client, api_url: &str, token: &str) -> Value {
    call_json(
        c,
        "register_submit",
        json!({ "uri": SCREEN, "values": { "url": api_url, "token": token } }),
    )
    .await
}

/// api_url を対象に `gitea repo create` を実行し、道具の結果を文字列で返す。
async fn execute(c: &Client, api_url: &str) -> String {
    call_json(
        c,
        "superbash-command",
        json!({
            "action": "execute",
            "name": "gitea repo create",
            "args": { "repo": "example-user/x", "url": api_url }
        }),
    )
    .await
    .to_string()
}

/// gitea の API の代わり。届いた request の先頭（小文字）を記録して 500 を返すだけの listener。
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
            let _ = s.read(&mut chunk);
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

/// from 番目より後に届いた request。
fn since(seen: &Seen, from: usize) -> Vec<String> {
    seen.lock().unwrap()[from..].to_vec()
}

fn auth(token: &str) -> String {
    format!("authorization: token {token}")
}

fn any_has(heads: &[String], token: &str) -> bool {
    heads.iter().any(|h| h.contains(token))
}

/// dir の下の file に needle が含まれる時、その path を返す。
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

/// MCP client を通さない生の `initialize`（接続元キーの header 付き）。応答の header の
/// `Mcp-Session-Id` を返す（本文は読まない）。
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
/// （S-1 の「別々に initialize した接続は別の MCP セッション」の前提の観測。
/// S-1 の MCP client 自身のセッション ID を読んだ物ではない。）
#[tokio::test]
async fn s2_each_initialize_with_the_same_key_gets_its_own_mcp_session() {
    let sb = Sandbox::new("cred_scope_137_s2");
    let (addr, _runs) = start_server(&sb).await;
    let (a, b) = tokio::task::spawn_blocking(move || {
        (
            raw_initialize_session_id(addr, KEY_1),
            raw_initialize_session_id(addr, KEY_1),
        )
    })
    .await
    .unwrap();
    assert!(!a.is_empty() && !b.is_empty(), "{a:?} {b:?}");
    assert_ne!(a, b, "同じキーの 2 回の initialize が同じ MCP セッション ID");
}

/// S-1・S-3・S-4・S-7（ADR 0001 D1・D2・D3）:
/// 同じ接続元キーと同じ command なら、別に initialize した接続でも同じ資格情報を使う。
/// 別のキーには渡らない。キーごとに登録した時は、それぞれ自分の token だけを送る。
#[tokio::test]
async fn same_key_and_command_share_one_credential_across_sessions_and_other_keys_get_none() {
    const T1: &str = "synthetic-token-137-k1-0001";
    const T2: &str = "synthetic-token-137-k2-0002";

    let sb = Sandbox::new("cred_scope_137_keys");
    let (addr, runs) = start_server(&sb).await;
    let (api, seen) = spawn_api();
    let url = mcp_url(addr);

    // 接続 1（キー K1）で登録する。結果は成否と終了 code だけ。
    let c1 = connect(&url, KEY_1).await;
    let r = submit(&c1, &api, T1).await;
    assert_eq!(
        r["structuredContent"],
        json!({ "ok": true, "exit_code": 0, "timed_out": false }),
        "{r}"
    );
    assert!(!r.to_string().contains(T1), "{r}");
    assert_eq!(count(&seen), 0, "登録は API を呼ばない");

    // S-1: 接続 1 を開いたまま、別に initialize した接続 2（同じ K1）から実行する。T1 が届く。
    let c2 = connect(&url, KEY_1).await;
    let from = count(&seen);
    let j = execute(&c2, &api).await;
    assert!(!j.contains("not_registered"), "{j}");
    assert!(!j.contains(T1), "道具の結果に token が出ている: {j}");
    let heads = since(&seen, from);
    assert!(
        any_has(&heads, &auth(T1)),
        "別の接続（同じキー）が登録済みの token を送っていない（request {} 件）: {j}",
        heads.len()
    );
    // 登録した接続 1 自身も同じ token を送る
    let from = count(&seen);
    let j = execute(&c1, &api).await;
    assert!(!j.contains(T1), "{j}");
    assert!(any_has(&since(&seen, from), &auth(T1)), "{j}");

    // S-3: 別のキー K2（未登録）は not_registered。API へ接続しない。K1 の token は出ない。
    let k2 = connect(&url, KEY_2).await;
    let from = count(&seen);
    let j = execute(&k2, &api).await;
    assert!(j.contains("not_registered"), "{j}");
    assert!(!j.contains(T1), "{j}");
    assert_eq!(count(&seen), from, "未登録のキーが API を呼んだ");

    // S-4: K2 に別の token を登録する。K2 は T2 だけ、K1 は T1 だけを送る。
    let r = submit(&k2, &api, T2).await;
    assert_eq!(r["structuredContent"]["ok"], json!(true), "{r}");
    assert!(!r.to_string().contains(T2), "{r}");

    let from = count(&seen);
    let j = execute(&k2, &api).await;
    assert!(!j.contains(T1) && !j.contains(T2), "{j}");
    let heads = since(&seen, from);
    assert!(any_has(&heads, &auth(T2)), "K2 が自分の token を送っていない: {j}");
    assert!(!any_has(&heads, T1), "K2 の実行に K1 の token が載った");

    // K1 は、K2 の登録の後に initialize した接続 3 でも T1 のまま
    let c3 = connect(&url, KEY_1).await;
    let from = count(&seen);
    let j = execute(&c3, &api).await;
    assert!(!j.contains(T1) && !j.contains(T2), "{j}");
    let heads = since(&seen, from);
    assert!(any_has(&heads, &auth(T1)), "K1 が自分の token を送っていない: {j}");
    assert!(!any_has(&heads, T2), "K1 の実行に K2 の token が載った");

    // S-7: 実行の記録の置き場に token を書かない
    assert_not_in_runs(&runs, &[T1, T2]);

    for c in [c1, c2, c3, k2] {
        let _ = c.cancel().await;
    }
}

/// S-5（個別種別の認可対象の検証を維持する確認。共通の保存キーの追加ではない）:
/// キー K1 に対象 A の token だけが在る時、同じ K1 から別の対象 B を実行しても、A の token は B へ届かない。
/// 失敗の code は個別仕様の範囲なので、期待に入れない。
#[tokio::test]
async fn s5_credential_registered_for_one_target_is_not_sent_to_another_target() {
    const T_A: &str = "synthetic-token-137-s5-000a";

    let sb = Sandbox::new("cred_scope_137_s5");
    let (addr, runs) = start_server(&sb).await;
    let (api_a, seen_a) = spawn_api();
    let (api_b, seen_b) = spawn_api();
    let url = mcp_url(addr);

    let c1 = connect(&url, KEY_1).await;
    let r = submit(&c1, &api_a, T_A).await;
    assert_eq!(r["structuredContent"]["ok"], json!(true), "{r}");

    // 別に initialize した接続（同じ K1）から B を実行する
    let c2 = connect(&url, KEY_1).await;
    let j = execute(&c2, &api_b).await;
    assert!(!j.contains(T_A), "道具の結果に token が出ている: {j}");
    assert!(
        !any_has(&since(&seen_b, 0), T_A),
        "A に登録した token が B へ届いた: {j}"
    );
    assert_eq!(count(&seen_a), 0, "B の実行で A へ request が届いた");

    assert_not_in_runs(&runs, &[T_A]);
    for c in [c1, c2] {
        let _ = c.cancel().await;
    }
}

/// S-6（ADR 0001 D3: 同じ接続元キーと同じ command の資格情報は一件。選択する仕様はない）:
/// K1 で対象 A へ T_A を登録した後、同じ K1 で対象 B へ T_B の登録を送る。
/// 「A の実行が T_A を送り、かつ B の実行が T_B を送る」状態（同じキー・同じ command に 2 件）にならない。
/// 2 回目の登録の成否（置換か拒否か）は未決定（Q-1）なので、期待に入れない。
/// 基点の実装に対する Red 実証を兼ねる（不合格の時は、そのまま記録する。期待を弱めない）。
#[tokio::test]
async fn s6_one_key_and_command_do_not_hold_two_credentials_selected_by_target() {
    const T_A: &str = "synthetic-token-137-s6-000a";
    const T_B: &str = "synthetic-token-137-s6-000b";

    let sb = Sandbox::new("cred_scope_137_s6");
    let (addr, runs) = start_server(&sb).await;
    let (api_a, seen_a) = spawn_api();
    let (api_b, seen_b) = spawn_api();
    let url = mcp_url(addr);

    let c1 = connect(&url, KEY_1).await;
    let r = submit(&c1, &api_a, T_A).await;
    assert_eq!(r["structuredContent"]["ok"], json!(true), "{r}");

    // 2 回目の登録（成否は問わない）。結果に値は出ない。
    let r = submit(&c1, &api_b, T_B).await.to_string();
    assert!(!r.contains(T_A) && !r.contains(T_B), "{r}");

    let c2 = connect(&url, KEY_1).await;
    let ja = execute(&c2, &api_a).await;
    let jb = execute(&c2, &api_b).await;
    for j in [&ja, &jb] {
        assert!(!j.contains(T_A) && !j.contains(T_B), "{j}");
    }
    let a_sent_a = any_has(&since(&seen_a, 0), &auth(T_A));
    let b_sent_b = any_has(&since(&seen_b, 0), &auth(T_B));
    assert_not_in_runs(&runs, &[T_A, T_B]);
    assert!(
        !(a_sent_a && b_sent_b),
        "同じキー・同じ command で、対象ごとに別の資格情報が選ばれた（A へ T_A、B へ T_B）"
    );

    for c in [c1, c2] {
        let _ = c.cancel().await;
    }
}
