//! 接続単位の toolset 選択（docs/exec-contract.md 6 章。#38）を、実際の MCP client と生の HTTP から確かめる。
//! 準備は試験用の `Prepare`（取得も依存の導入もしない）で作る。実行の中身（#35）は通さない。

mod common;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::bail;
use common::Sandbox;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use serde_json::{Value, json};
use superbash::config::ToolConfig;
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;

fn command(name: &str) -> Value {
    json!({
        "name": name,
        "description": format!("{name} の説明"),
        "tool": "demo-cli",
        "spec": { "subcommand": name, "usage": format!("demo-cli {name}") }
    })
}

fn config(name: &str, commands: &[&str]) -> ToolConfig {
    serde_json::from_value(json!({
        "name": name,
        "tools": { "demo-cli": { "entry": "main.js" } },
        "commands": commands.iter().map(|c| command(c)).collect::<Vec<_>>()
    }))
    .unwrap()
}

fn shown(t: &ToolsetRef) -> String {
    match &t.version {
        Some(v) => format!("{}@{}@{v}", t.owner, t.repo),
        None => format!("{}@{}", t.owner, t.repo),
    }
}

/// 試験用の準備。repo の名前で定義を選ぶ。`broken` は決めた回数だけ失敗する。
struct FakePrepare {
    root: PathBuf,
    calls: Mutex<Vec<String>>,
    broken_left: AtomicUsize,
}

impl FakePrepare {
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl Prepare for FakePrepare {
    fn prepare(&self, target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        self.calls.lock().unwrap().push(shown(target));
        let commands: &[&str] = match target.repo.as_str() {
            "one" => &["hello"],
            "two" => &["hello", "nap"],
            "broken" => {
                if self.broken_left.load(Ordering::SeqCst) > 0 {
                    self.broken_left.fetch_sub(1, Ordering::SeqCst);
                    bail!("試験用の失敗: 定義を取得できない");
                }
                &["fail"]
            }
            other => bail!("試験用の準備が知らない repo: {other}"),
        };
        // version が違っても同じ key（同じ中身に解けた、という場合）
        let key = format!("key-{}", target.repo);
        let package_root = self.root.join(&key);
        Ok(Arc::new(PreparedToolset {
            key,
            node: PathBuf::from("/usr/bin/node"),
            wrapper: package_root.join("run.js"),
            package_root,
            config: config(&target.repo, commands),
        }))
    }
}

struct Fixture {
    addr: SocketAddr,
    prepare: Arc<FakePrepare>,
    runners: Arc<AtomicUsize>,
}

async fn start(name: &str, broken: usize) -> Fixture {
    let sb = Sandbox::new(name);
    let prepare = Arc::new(FakePrepare {
        root: sb.dir("prepared"),
        calls: Mutex::new(Vec::new()),
        broken_left: AtomicUsize::new(broken),
    });
    let runners = Arc::new(AtomicUsize::new(0));
    let (runs, count) = (sb.dir("runs"), runners.clone());
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(Runner::new(p.clone(), runs.clone()))
    });
    let server = ConnectionServer::new(prepare.clone(), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    Fixture {
        addr,
        prepare,
        runners,
    }
}

async fn connect(addr: SocketAddr, repo: &str) -> Client {
    let url = format!("http://{addr}/mcp?repo={repo}");
    ().serve(StreamableHttpClientTransport::from_uri(url))
        .await
        .unwrap()
}

/// tools/list の結果（JSON の文字列）。失敗は Err に文面。
async fn list(c: &Client) -> Result<String, String> {
    match c.list_tools(None).await {
        Ok(r) => Ok(serde_json::to_string(&r).unwrap()),
        Err(e) => Err(format!("{e} / {e:?}")),
    }
}

/// command の実行を頼み、(拒まれたか, 文面) を返す。
async fn execute(c: &Client, name: &str) -> (bool, String) {
    let args = json!({ "action": "execute", "name": name, "args": {} });
    let params = CallToolRequestParams::new("superbash-command")
        .with_arguments(args.as_object().unwrap().clone());
    match c.call_tool(params).await {
        Err(e) => (true, format!("{e} / {e:?}")),
        Ok(r) => {
            let j = serde_json::to_value(&r).unwrap();
            (j["isError"] == json!(true), j.to_string())
        }
    }
}

struct Reply {
    status: u16,
    head: String,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<String> {
        self.head.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case(name)
                .then(|| v.trim().to_string())
        })
    }
}

/// MCP client を通さない生の POST（URL・session を自由に組む）。
fn post_blocking(
    addr: SocketAddr,
    target: &str,
    extra: &[(String, String)],
    body: &Value,
) -> Reply {
    let body = body.to_string();
    let mut req = format!(
        "POST {target} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (k, v) in extra {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(&body);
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
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Reply {
        status,
        head: head.to_string(),
        body: body.to_string(),
    }
}

async fn post(addr: SocketAddr, target: &str, extra: &[(String, String)], body: Value) -> Reply {
    let (target, extra) = (target.to_string(), extra.to_vec());
    tokio::task::spawn_blocking(move || post_blocking(addr, &target, &extra, &body))
        .await
        .unwrap()
}

fn initialize() -> Value {
    json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "connection-test", "version": "0" }
        }
    })
}

#[tokio::test]
async fn two_connections_select_their_own_toolset() {
    let f = start("conn-two", 0).await;
    let one = connect(f.addr, "acme@one").await;
    let two = connect(f.addr, "acme@two").await;
    // 接続しただけでは準備しない
    assert!(f.prepare.calls().is_empty(), "{:?}", f.prepare.calls());

    let l1 = list(&one).await.unwrap();
    let l2 = list(&two).await.unwrap();
    assert!(
        l1.contains("name: hello") && !l1.contains("name: nap"),
        "{l1}"
    );
    assert!(
        l2.contains("name: hello") && l2.contains("name: nap"),
        "{l2}"
    );

    // 選んだ toolset に無い command は、他の接続の toolset にあっても実行できない
    let (rejected, msg) = execute(&one, "nap").await;
    eprintln!("one で nap: {msg}");
    assert!(rejected, "拒まれていない: {msg}");
    assert!(msg.contains("nap"), "{msg}");

    // 別の指定でも同じ key に解ければ、実行の器（Runner）は 1 つ
    let pinned = connect(f.addr, "acme@one@1.0.0").await;
    let l3 = list(&pinned).await.unwrap();
    assert!(
        l3.contains("name: hello") && !l3.contains("name: nap"),
        "{l3}"
    );
    assert_eq!(
        f.prepare.calls(),
        ["acme@one", "acme@two", "acme@one@1.0.0"]
    );
    assert_eq!(f.runners.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn reconnect_reuses_the_prepared_toolset() {
    let f = start("conn-reconnect", 0).await;
    let c = connect(f.addr, "acme@one").await;
    assert!(list(&c).await.unwrap().contains("name: hello"));
    c.cancel().await.unwrap();

    let c = connect(f.addr, "acme@one").await;
    assert!(list(&c).await.unwrap().contains("name: hello"));
    assert_eq!(f.prepare.calls(), ["acme@one"]);
    assert_eq!(f.runners.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn prepare_failure_is_reported_and_not_remembered() {
    let f = start("conn-broken", 1).await;
    let broken = connect(f.addr, "acme@broken").await;
    let e = list(&broken).await.unwrap_err();
    assert!(
        e.contains("試験用の失敗") && e.contains("acme@broken"),
        "{e}"
    );

    // 待ち受けは続き、他の指定に波及しない
    let one = connect(f.addr, "acme@one").await;
    assert!(list(&one).await.unwrap().contains("name: hello"));

    // 失敗は覚えない（同じ接続の次の request で準備し直す）
    let l = list(&broken).await.unwrap();
    assert!(l.contains("name: fail"), "{l}");
    assert_eq!(
        f.prepare.calls(),
        ["acme@broken", "acme@one", "acme@broken"]
    );
}

#[tokio::test]
async fn missing_or_bad_selection_is_rejected() {
    let f = start("conn-bad", 0).await;
    for target in [
        "/mcp",
        "/mcp?repo=",
        "/mcp?repo=acme/tools",
        "/mcp?repo=acme@one&repo=acme@two",
        "/mcp?repo=acme@one&token=SECRETVALUE",
        "/mcp?token=SECRETVALUE",
    ] {
        let r = post(f.addr, target, &[], initialize()).await;
        assert_eq!(r.status, 400, "{target}: {}\n{}", r.head, r.body);
        assert!(!r.body.contains("SECRETVALUE"), "{target}: {}", r.body);
    }
    assert!(f.prepare.calls().is_empty(), "{:?}", f.prepare.calls());

    // 正しい指定は通る
    let r = post(f.addr, "/mcp?repo=acme@one", &[], initialize()).await;
    assert_eq!(r.status, 200, "{}\n{}", r.head, r.body);
}

#[tokio::test]
async fn session_cannot_switch_selection() {
    let f = start("conn-switch", 0).await;
    let r = post(f.addr, "/mcp?repo=acme@one", &[], initialize()).await;
    assert_eq!(r.status, 200, "{}\n{}", r.head, r.body);
    let sid = r.header("mcp-session-id").expect("session の id が無い");
    let version = r
        .body
        .split_once("\"protocolVersion\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(v, _)| v.to_string())
        .expect("protocolVersion が無い");
    let extra = vec![
        ("Mcp-Session-Id".to_string(), sid),
        ("MCP-Protocol-Version".to_string(), version),
    ];
    let r = post(
        f.addr,
        "/mcp?repo=acme@one",
        &extra,
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    )
    .await;
    assert!(r.status == 202 || r.status == 200, "{}\n{}", r.head, r.body);

    let tools = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
    let r = post(f.addr, "/mcp?repo=acme@one", &extra, tools.clone()).await;
    assert!(r.body.contains("name: hello"), "{}\n{}", r.head, r.body);

    // 同じ session を別の指定の URL で使う
    let r = post(f.addr, "/mcp?repo=acme@two", &extra, tools.clone()).await;
    assert!(r.body.contains("別の指定"), "{}\n{}", r.head, r.body);
    assert!(!r.body.contains("name: nap"), "{}", r.body);
    assert_eq!(f.prepare.calls(), ["acme@one"]);

    // 元の指定では使い続けられる
    let r = post(f.addr, "/mcp?repo=acme@one", &extra, tools).await;
    assert!(r.body.contains("name: hello"), "{}\n{}", r.head, r.body);
}

/// session の指定は `initialize` の URL で決まる（最初の tools/list を別の指定で送っても替わらない）。
#[tokio::test]
async fn session_is_pinned_at_initialize() {
    let f = start("conn-pin-init", 0).await;
    let r = post(f.addr, "/mcp?repo=acme@one", &[], initialize()).await;
    assert_eq!(r.status, 200, "{}\n{}", r.head, r.body);
    let sid = r.header("mcp-session-id").expect("session の id が無い");
    let version = r
        .body
        .split_once("\"protocolVersion\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(v, _)| v.to_string())
        .expect("protocolVersion が無い");
    let extra = vec![
        ("Mcp-Session-Id".to_string(), sid),
        ("MCP-Protocol-Version".to_string(), version),
    ];
    let r = post(
        f.addr,
        "/mcp?repo=acme@one",
        &extra,
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    )
    .await;
    assert!(r.status == 202 || r.status == 200, "{}\n{}", r.head, r.body);
    // initialize では準備しない
    assert!(f.prepare.calls().is_empty(), "{:?}", f.prepare.calls());

    // 最初の tools/list を別の指定の URL で送る
    let tools = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
    let r = post(f.addr, "/mcp?repo=acme@two", &extra, tools.clone()).await;
    assert!(r.body.contains("別の指定"), "{}\n{}", r.head, r.body);
    assert!(!r.body.contains("name: nap"), "{}", r.body);
    assert!(f.prepare.calls().is_empty(), "{:?}", f.prepare.calls());

    // initialize の指定では正常に使える
    let r = post(f.addr, "/mcp?repo=acme@one", &extra, tools).await;
    assert!(r.body.contains("name: hello"), "{}\n{}", r.head, r.body);
    assert_eq!(f.prepare.calls(), ["acme@one"]);
}

// ---- #43: header `X-Superbash-Project` が tool の process まで届く（契約草案 15 章） ----

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// 実物の wrapper と node で動く準備。tool の本体は env を出す物に差し替えてある。
struct EnvPrepare {
    root: PathBuf,
}

impl Prepare for EnvPrepare {
    fn prepare(&self, _target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        Ok(Arc::new(PreparedToolset {
            key: "key-env".into(),
            node: real_node(),
            wrapper: self.root.join("wrapper/run.js"),
            package_root: self.root.clone(),
            config: ToolConfig::load(&self.root).unwrap(),
        }))
    }
}

async fn start_env(name: &str) -> SocketAddr {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new(name);
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = sb.root.join("pkg");
    common::copy_dir(&manifest.join("tests/fixtures/demo-tools"), &root);
    std::fs::create_dir_all(root.join("wrapper")).unwrap();
    std::fs::copy(manifest.join("wrapper/run.js"), root.join("wrapper/run.js")).unwrap();
    let main = root.join("tools/demo-cli/main.js");
    std::fs::write(
        &main,
        "#!/usr/bin/env node\n'use strict';\nconst e = process.env;\n\
         console.log(`project=${e.SUPERBASH_PROJECT ?? '<unset>'} state=${e.SUPERBASH_PROJECT_STATE ?? '<unset>'}`);\n",
    )
    .unwrap();
    std::fs::set_permissions(&main, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runs = sb.dir("runs");
    let factory: RunnerFactory =
        Arc::new(move |p: &Arc<PreparedToolset>| Ok(Runner::new(p.clone(), runs.clone())));
    let server = ConnectionServer::new(Arc::new(EnvPrepare { root }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    addr
}

#[tokio::test]
async fn project_header_reaches_the_tool_per_request() {
    let addr = start_env("connection_project_header").await;
    let target = "/mcp?repo=acme@one";
    let init = post(addr, target, &[], initialize()).await;
    assert_eq!(init.status, 200, "{}\n{}", init.head, init.body);
    let sid = init.header("mcp-session-id").expect("session id が無い");
    let base = vec![
        ("Mcp-Session-Id".to_string(), sid),
        ("MCP-Protocol-Version".to_string(), "2025-06-18".to_string()),
    ];
    let ready = post(
        addr,
        target,
        &base,
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    )
    .await;
    assert!(
        ready.status == 200 || ready.status == 202,
        "{}\n{}",
        ready.head,
        ready.body
    );

    // 同じ session で、header を request ごとに変える（session には覚えない）
    const H: &str = "X-Superbash-Project";
    let cases: Vec<(Vec<(&str, &str)>, &str)> = vec![
        (vec![(H, "Proj-Name.1")], "project=Proj-Name.1 state=valid"),
        (vec![], "project=<unset> state=missing"),
        (
            vec![("x-superbash-project", "other_2")],
            "project=other_2 state=valid",
        ),
        (vec![(H, "a/b")], "project=<unset> state=invalid"),
        (vec![(H, "a"), (H, "a")], "project=<unset> state=invalid"),
        (vec![(H, "")], "project=<unset> state=invalid"),
        (vec![], "project=<unset> state=missing"),
    ];
    for (i, (extra, want)) in cases.iter().enumerate() {
        let mut headers = base.clone();
        headers.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let r = post(
            addr,
            target,
            &headers,
            json!({
                "jsonrpc": "2.0", "id": i + 2, "method": "tools/call",
                "params": {
                    "name": "superbash-command",
                    "arguments": { "action": "execute", "name": "hello", "args": { "who": "x" } }
                }
            }),
        )
        .await;
        assert_eq!(r.status, 200, "case {i}: {}\n{}", r.head, r.body);
        assert!(r.body.contains(want), "case {i}: want {want}: {}", r.body);
        // header が無い・不正でも実行は止めない
        assert!(!r.body.contains("\"isError\":true"), "case {i}: {}", r.body);
    }
}

/// 実際の MCP client（rmcp）が header を付けた時も、tool の process まで届く（#43）。
#[tokio::test]
async fn project_header_from_a_real_mcp_client_reaches_the_tool() {
    use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
    let addr = start_env("connection_project_header_client").await;
    let url = format!("http://{addr}/mcp?repo=acme@one");
    let args = json!({ "action": "execute", "name": "hello", "args": { "who": "x" } });
    for (value, want) in [
        (Some("Proj-1"), "project=Proj-1 state=valid"),
        (None, "project=<unset> state=missing"),
        (Some("a/b"), "project=<unset> state=invalid"),
    ] {
        let mut headers = std::collections::HashMap::new();
        if let Some(v) = value {
            headers.insert(
                http::HeaderName::from_static("x-superbash-project"),
                http::HeaderValue::from_static(v),
            );
        }
        let config =
            StreamableHttpClientTransportConfig::with_uri(url.clone()).custom_headers(headers);
        let c: Client = ().serve(StreamableHttpClientTransport::from_config(config)).await.unwrap();
        let params = CallToolRequestParams::new("superbash-command")
            .with_arguments(args.as_object().unwrap().clone());
        let r = c.call_tool(params).await.expect("tools/call");
        let j = serde_json::to_value(&r).unwrap().to_string();
        assert!(j.contains(want), "{value:?}: want {want}: {j}");
        assert!(!j.contains("\"isError\":true"), "{value:?}: {j}");
        let _ = c.cancel().await;
    }
}
