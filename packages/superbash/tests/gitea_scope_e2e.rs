//! 通しの確認（#43・#137 の独立試験）: 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! - header `X-Superbash-Project` の有無・値で、gitea の資格情報の解決が変わる。拒否の時は API を呼ばない。
//! - 登録は承認済みの新しい経路だけで行う: `register_submit`（url）→ 追加入力（features）→ 認可の callback →
//!   `register_status` → server の共通の `CredentialManager` へ保存。Token の手入力・直接の保存はしない。
//! - 利用: 登録した接続元（project）の `gitea repo create` だけが、保存した token で API を呼ぶ。
//!   別の接続元・別の top command には渡らない。秘密は結果・実行の記録に出ない。host の認証（git credential fill）へ進まない。
//! - 値は全て合成。Gitea と認可先の代わりは、この file の中の listener（実 provider・実秘密・実環境は使わない）。
//! - client の設定は、既存の仮の口（env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`。#102 の合成 fixture 用）で渡す。
//!   callback URL は既存の in-process の `Events` の注入で渡す。どちらも本番の供給（#144・#149）は未確定で、ここでは足さない。

mod common;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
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
use superbash::mcp::registration_events::{CALLBACK_PATH, Events};
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;

/// 合成の認可先が返す access token
const TOKEN: &str = "synthetic-access-token-137-reg-use-7c2b";
/// 合成の認可 code
const CODE: &str = "synthetic-code-137-41aa";
/// 合成の git が返す password（host の認証の代わり）
const HOST_SECRET: &str = "synthetic-host-secret-137-reg-use-e90d";
const CLIENT_ID: &str = "synthetic-client-137";
const CLIENTS_ENV: &str = "SUPERBASH_GITEA_OAUTH_CLIENTS_FILE";
const SCREEN: &str = "ui://superbash/register?command=gitea";

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// この file の test が共有する、process の env の仕掛け（1 回だけ作る）。
/// - PATH の先頭に合成の git（呼ばれたら記録を残し、合成の password を返す）。
/// - client の設定の file を指す env（既存の仮の口）。
struct Shared {
    clients: PathBuf,
    git_log: PathBuf,
}

fn shared() -> &'static Shared {
    static S: OnceLock<Shared> = OnceLock::new();
    S.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gitea_reg_use_shared");
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let git_log = dir.join("git-calls.log");
        let git = bin.join("git");
        std::fs::write(
            &git,
            format!(
                "#!/bin/sh\necho \"$@\" >> '{}'\ncat >/dev/null\necho password={HOST_SECRET}\n",
                git_log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
        let clients = dir.join("clients.json");
        std::fs::write(&clients, "[]").unwrap();
        let mut paths = vec![bin];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        // 子 process を起こす前（各 test の先頭）に 1 回だけ変える。
        #[allow(unused_unsafe)]
        unsafe {
            std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
            std::env::set_var(CLIENTS_ENV, &clients);
        }
        Shared { clients, git_log }
    })
}

fn assert_no_host_auth() {
    let log = &shared().git_log;
    assert!(
        !log.exists(),
        "host の認証（合成の git）が呼ばれた: {}",
        std::fs::read_to_string(log).unwrap_or_default()
    );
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

struct Server {
    addr: SocketAddr,
    runs: PathBuf,
    manager: Arc<CredentialManager>,
    callback_url: String,
}

/// 実物の commands の toolset で server を立てる。資格情報は server の共通の `CredentialManager`。
/// callback の route と登録の記録は、同じ `Events`（callback URL はこの待ち受けの address）を共有する。
async fn start_server(sb: &Sandbox) -> Server {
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
    // 本体の生成（src/generate.rs の DISPATCH_PATH）と同じ配置で、振り分けの file を置く
    std::fs::create_dir_all(root.join("dispatch")).unwrap();
    std::fs::copy(
        manifest.join("wrapper/dispatch.mjs"),
        root.join("dispatch/run.mjs"),
    )
    .unwrap();

    let runs = sb.dir("runs");
    let cred = sb.dir("credentials");
    let manager = Arc::new(CredentialManager::new(Some(cred.clone())));
    let runs_dir = runs.clone();
    let shared_manager = manager.clone();
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs.clone())
            .with_credentials(shared_manager.clone(), Some(cred.clone())))
    });
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    let callback_url = format!("http://{addr}{CALLBACK_PATH}");
    let events = Events::new(Some(callback_url.clone()));
    let server = ConnectionServer::new(Arc::new(CommandsPrepare { root }), factory)
        .with_events(events.clone());
    let bound = bound.with_events(events);
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    Server {
        addr,
        runs: runs_dir,
        manager,
        callback_url,
    }
}

async fn connect(url: &str, project: Option<&'static str>) -> Client {
    let mut headers = HashMap::new();
    if let Some(v) = project {
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_static(v),
        );
    }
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

/// 合成の Gitea（認可先と API）へ届いた request。head は小文字にしてある。
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    head: String,
    body: String,
}

/// 合成の Gitea。version・token の交換・GET /user は 200、repo の作成（POST /user/repos）は 201 で答え、他は 500。
fn start_gitea() -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<Seen>>> = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let head_end = loop {
                if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break Some(i + 4);
                }
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break None,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            };
            let Some(head_end) = head_end else { continue };
            let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
            let lower = head.to_lowercase();
            let len: usize = lower
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            while buf.len() < head_end + len {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            let body = String::from_utf8_lossy(&buf[head_end..]).to_string();
            let mut first = head.lines().next().unwrap_or("").split(' ');
            let method = first.next().unwrap_or("").to_string();
            let target = first.next().unwrap_or("");
            let path = target.split('?').next().unwrap_or("").to_string();
            let (status, answer) = match (method.as_str(), path.as_str()) {
                ("GET", "/api/v1/version") => ("200 OK", json!({ "version": "1.23.0" })),
                ("POST", "/login/oauth/access_token") => (
                    "200 OK",
                    json!({ "access_token": TOKEN, "token_type": "bearer" }),
                ),
                ("GET", "/api/v1/user") => ("200 OK", json!({ "id": 1, "login": "example-user" })),
                ("POST", "/api/v1/user/repos") => (
                    "201 Created",
                    json!({
                        "id": 1,
                        "name": "x",
                        "full_name": "example-user/x",
                        "private": false,
                        "html_url": "http://gitea.invalid/example-user/x"
                    }),
                ),
                _ => ("500 Internal Server Error", json!({})),
            };
            record.lock().unwrap().push(Seen {
                method,
                path,
                head: lower,
                body,
            });
            let text = answer.to_string();
            let _ = s.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                    text.len()
                )
                .as_bytes(),
            );
        }
    });
    (url, seen)
}

/// URL の query から、名前の値（符号化されたまま）を取る。
fn raw_query(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

/// 認可先からの戻り（callback）の代わりに、server の callback の route を GET する。応答の全体を返す。
async fn get_callback(addr: SocketAddr, query: String) -> String {
    tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
        s.write_all(
            format!(
                "GET {CALLBACK_PATH}?{query} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .unwrap();
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out);
        String::from_utf8_lossy(&out).to_string()
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn project_header_decides_gitea_credential_scope_end_to_end() {
    shared();
    let sb = Sandbox::new("gitea_scope_e2e");
    let server = start_server(&sb).await;

    // gitea の API の代わり。待ち受けるだけで、接続が来ない事を確かめる。
    let api = TcpListener::bind("127.0.0.1:0").unwrap();
    api.set_nonblocking(true).unwrap();
    let api_url = format!("http://{}", api.local_addr().unwrap());

    let url = format!("http://{}/mcp?repo=acme@one", server.addr);
    let args = json!({
        "action": "execute",
        "name": "gitea repo create",
        "args": { "repo": "example-user/x", "url": api_url }
    });
    const CODES: [&str; 3] = ["scope_unbound", "scope_invalid", "not_registered"];
    for (value, want) in [
        (None, "scope_unbound"),
        (Some("a/b"), "scope_invalid"),
        (Some("proj-a"), "not_registered"),
    ] {
        let c = connect(&url, value).await;
        let j = call_json(&c, "superbash-command", args.clone())
            .await
            .to_string();
        assert!(j.contains(want), "{value:?}: want {want}: {j}");
        for other in CODES.iter().filter(|c| **c != want) {
            assert!(!j.contains(other), "{value:?}: {other} が出ている: {j}");
        }
        assert!(!j.contains(HOST_SECRET), "{value:?}: {j}");
        let _ = c.cancel().await;
    }

    // 拒否した時は API へ接続しない
    match api.accept() {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        other => panic!("拒否の時に API へ接続が来た: {other:?}"),
    }
    // 拒否した時に host の認証へ進まない
    assert_no_host_auth();
}

/// 新しい登録の経路（画面の送信 → 追加入力 → callback → 状態の確認）で gitea の資格情報を登録し、
/// 登録した接続元の実物の葉だけが、その token で API を呼ぶ。
#[tokio::test]
async fn registration_then_use_of_gitea_credential_end_to_end() {
    let env = shared();
    let sb = Sandbox::new("gitea_register_use_e2e");
    let server = start_server(&sb).await;
    let (api_url, seen) = start_gitea();
    std::fs::write(
        &env.clients,
        json!([{ "instance": api_url, "client_id": CLIENT_ID, "redirect_uri": server.callback_url }])
            .to_string(),
    )
    .unwrap();

    let url = format!("http://{}/mcp?repo=acme@one", server.addr);
    let begin = json!({ "uri": SCREEN, "values": { "url": api_url } });

    // 接続元キー（header）の無い接続は登録を始められない。
    let c = connect(&url, None).await;
    let r = call_json(&c, "register_submit", begin.clone()).await;
    assert_eq!(r["isError"], json!(true), "{r}");
    assert_eq!(
        r["structuredContent"]["code"],
        json!("scope_unbound"),
        "{r}"
    );
    let _ = c.cancel().await;

    // proj-a で登録を始める → 追加入力（使う操作の選択）を求められる。
    let a = connect(&url, Some("proj-a")).await;
    let r = call_json(&a, "register_submit", begin).await;
    let sc = &r["structuredContent"];
    assert_eq!(sc["status"], json!("input_required"), "{r}");
    let id = sc["registrationId"]
        .as_str()
        .expect("registrationId")
        .to_string();
    let step = sc["stepId"].as_str().expect("stepId").to_string();

    // 操作を選ぶ → 認可の画面を開く action と、callback の待ち。
    let r = call_json(
        &a,
        "register_submit",
        json!({ "registrationId": id, "stepId": step, "values": { "features": ["repo_user"] } }),
    )
    .await;
    let sc = &r["structuredContent"];
    assert_eq!(sc["status"], json!("waiting"), "{r}");
    let open = sc["action"]["url"]
        .as_str()
        .expect("action.url")
        .to_string();
    assert!(
        open.starts_with(&format!("{api_url}/login/oauth/authorize?")),
        "{open}"
    );
    assert_eq!(
        raw_query(&open, "client_id").as_deref(),
        Some(CLIENT_ID),
        "{open}"
    );
    let state = raw_query(&open, "state").expect("state");

    // callback の前は、保存されていない。別の接続から状態は見えない。
    assert!(
        server
            .manager
            .get(&ScopeId::Project("proj-a".into()), "gitea")
            .is_err(),
        "callback の前に保存されている"
    );
    let b = connect(&url, Some("proj-b")).await;
    let r = call_json(&b, "register_status", json!({ "registrationId": id })).await;
    assert_eq!(
        r["isError"],
        json!(true),
        "別の接続が登録の状態を見られる: {r}"
    );

    // 認可先からの戻り（合成）。
    let answer = get_callback(server.addr, format!("state={state}&code={CODE}")).await;
    assert!(
        answer.starts_with("HTTP/1.1 2") || answer.starts_with("HTTP/1.1 3"),
        "callback の応答: {answer}"
    );
    assert!(
        !answer.contains(CODE),
        "callback の応答に code が出ている: {answer}"
    );

    // 状態の確認で登録が進み、completed に成る。
    let mut last = Value::Null;
    for _ in 0..50 {
        last = call_json(&a, "register_status", json!({ "registrationId": id })).await;
        if last["structuredContent"]["status"] != json!("waiting") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert_eq!(
        last["structuredContent"]["status"],
        json!("completed"),
        "登録が completed に成らない: {last} / Gitea への request: {:?}",
        seen.lock()
            .unwrap()
            .iter()
            .map(|s| format!("{} {}", s.method, s.path))
            .collect::<Vec<_>>()
    );
    assert!(!last.to_string().contains(TOKEN), "{last}");

    // 登録の葉は、合成の認可先で code を交換し、token の持ち主を確かめた。
    {
        let reqs = seen.lock().unwrap().clone();
        let exchange = reqs
            .iter()
            .find(|s| s.method == "POST" && s.path == "/login/oauth/access_token")
            .expect("code の交換が届いていない");
        assert!(exchange.body.contains(CODE), "交換に code が無い");
        assert!(exchange.body.contains(CLIENT_ID), "交換に client_id が無い");
        assert!(
            exchange.body.contains("code_verifier"),
            "交換に code_verifier が無い"
        );
        assert!(
            reqs.iter().any(|s| s.method == "GET"
                && s.path == "/api/v1/user"
                && s.head
                    .contains(&format!("authorization: bearer {TOKEN}").to_lowercase())),
            "登録の時の GET /user が届いていない"
        );
    }

    // 保存は共通の CredentialManager の（proj-a, gitea）だけ。別の接続元・別の top には無い。
    let scope_a = ScopeId::Project("proj-a".into());
    let scope_b = ScopeId::Project("proj-b".into());
    assert!(
        server.manager.get(&scope_a, "gitea").is_ok(),
        "proj-a/gitea に保存が無い"
    );
    assert!(
        server.manager.get(&scope_b, "gitea").is_err(),
        "proj-b/gitea に保存がある"
    );
    assert!(
        server.manager.get(&scope_a, "github").is_err(),
        "別の top に保存がある"
    );

    let args = json!({
        "action": "execute",
        "name": "gitea repo create",
        "args": { "repo": "example-user/x", "url": api_url }
    });
    let before = seen.lock().unwrap().len();

    // 別の接続元は未登録のまま。API へ接続せず、host の認証へも進まない。
    let j = call_json(&b, "superbash-command", args.clone())
        .await
        .to_string();
    assert!(j.contains("not_registered"), "{j}");
    assert!(!j.contains(TOKEN) && !j.contains(HOST_SECRET), "{j}");
    assert_eq!(
        seen.lock().unwrap().len(),
        before,
        "別の接続元が API を呼んだ"
    );
    let _ = b.cancel().await;

    // header の無い接続も同じ。
    let n = connect(&url, None).await;
    let j = call_json(&n, "superbash-command", args.clone())
        .await
        .to_string();
    assert!(j.contains("scope_unbound"), "{j}");
    assert_eq!(
        seen.lock().unwrap().len(),
        before,
        "header の無い接続が API を呼んだ"
    );
    let _ = n.cancel().await;

    // 登録した接続元は、保存した token で API を呼び、実物の葉が成功で終わる（合成の Gitea は作成の POST に 201 を返す）。
    let r = call_json(&a, "superbash-command", args).await;
    let j = r.to_string();
    assert_ne!(r["isError"], json!(true), "{j}");
    let sc = &r["structuredContent"];
    assert_eq!(
        sc["exit_code"],
        json!(0),
        "実物の葉が exit 0 で終わっていない: {j}"
    );
    assert_eq!(sc["timed_out"], json!(false), "{j}");
    let stdout = sc["stdout"].as_str().unwrap_or("");
    let leaf: Value = stdout
        .find('{')
        .zip(stdout.rfind('}'))
        .and_then(|(s, e)| serde_json::from_str(&stdout[s..=e]).ok())
        .unwrap_or_else(|| panic!("葉の stdout が JSON でない: {j}"));
    assert_eq!(leaf["ok"], json!(true), "葉の結果が ok: true でない: {j}");
    assert_eq!(leaf["repo"], json!("example-user/x"), "{j}");
    assert!(!j.contains("not_registered"), "{j}");
    assert!(!j.contains(TOKEN), "道具の結果に token が出ている: {j}");
    assert!(!j.contains(HOST_SECRET), "{j}");
    let used: Vec<Seen> = seen.lock().unwrap()[before..].to_vec();
    let want = format!("authorization: token {TOKEN}").to_lowercase();
    assert!(
        used.iter()
            .any(|s| s.method == "GET" && s.path == "/api/v1/user" && s.head.contains(&want)),
        "利用の GET /user が登録した token で届いていない: {j}"
    );
    assert!(
        used.iter().any(|s| s.method == "POST"
            && s.path == "/api/v1/user/repos"
            && s.head.contains(&want)),
        "作成の POST が登録した token で届いていない: {:?} / {j}",
        used.iter()
            .map(|s| format!("{} {}", s.method, s.path))
            .collect::<Vec<_>>()
    );
    // 作成の POST は 1 回だけで、登録した token と、依頼した repo の名前を載せている。
    let posts: Vec<&Seen> = used
        .iter()
        .filter(|s| s.method == "POST" && s.path == "/api/v1/user/repos")
        .collect();
    assert_eq!(posts.len(), 1, "作成の POST が 1 回でない: {j}");
    assert!(
        posts[0].head.contains(&want),
        "作成の POST が登録した token を載せていない"
    );
    let sent: Value = serde_json::from_str(&posts[0].body).unwrap_or(Value::Null);
    assert_eq!(sent["name"], json!("x"), "作成の POST の body が違う");
    let _ = a.cancel().await;

    // 秘密は実行の記録に残らず、host の認証の値はどの request にも載らない。host の認証は呼ばれていない。
    for secret in [TOKEN, HOST_SECRET, CODE] {
        if let Some(p) = find_in_files(&server.runs, secret) {
            panic!("runs の file に秘密がある: {}", p.display());
        }
    }
    let host = HOST_SECRET.to_lowercase();
    assert!(
        seen.lock().unwrap().iter().all(|s| !s.head.contains(&host)),
        "host の認証の値が request に載った"
    );
    assert_no_host_auth();
}
