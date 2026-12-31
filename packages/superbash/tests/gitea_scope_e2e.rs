//! 通しの確認（#43・#137・#197 の独立試験）: 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! - header `X-Superbash-Project` の有無・値で、gitea の資格情報の解決が変わる。拒否の時は API を呼ばない。
//! - 登録は承認済みの直接 PAT の経路（#45）だけで行う: `register_submit`（url）→ 追加入力（username・password・features）→
//!   登録の葉が Token 発行 API（`POST /api/v1/users/<name>/tokens`）を呼ぶ → server の共通の `CredentialManager` へ保存。
//!   OAuth（認可 URL・callback・code の交換・client の設定）は使わない。Token の手入力・直接の保存はしない。
//! - 利用: 登録した接続元（project）の `gitea repo create` だけが、保存した token で API を呼ぶ。
//!   別の接続元・別の top command には渡らない。秘密は結果・実行の記録に出ない。host の認証（git credential fill）へ進まない。
//! - 値は全て合成。Gitea の代わりは、この file の中の listener（実 provider・実秘密・実環境は使わない）。

mod common;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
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

/// 合成の Gitea が発行する PAT（応答の `sha1`）
const TOKEN: &str = "synthetic-pat-197-reg-use-7c2b5f3a9c1d";
/// 合成の Gitea の利用者名
const USERNAME: &str = "example-user";
/// 合成の password（登録の追加入力で送る）
const PASSWORD: &str = "synthetic-password-197-4c8e1f07a9d3";
/// 合成の git が返す password（host の認証の代わり）
const HOST_SECRET: &str = "synthetic-host-secret-137-reg-use-e90d";
const SCREEN: &str = "ui://superbash/register?command=gitea";

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// `Authorization: Basic` の値の照合に使う base64（標準の字種、padding 有り）。
fn base64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in input.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// この file の test が共有する、process の env の仕掛け（1 回だけ作る）。
/// - PATH の先頭に合成の git（呼ばれたら記録を残し、合成の password を返す）。
struct Shared {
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
        let mut paths = vec![bin];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        // 子 process を起こす前（各 test の先頭）に 1 回だけ変える。
        #[allow(unused_unsafe)]
        unsafe {
            std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
        }
        Shared { git_log }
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
}

/// 実物の commands の toolset で server を立てる。資格情報は server の共通の `CredentialManager`。
/// callback の route と登録の記録は、同じ `Events` を共有する（直接 PAT の登録は callback を使わない）。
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
    let events = Events::new(Some(format!("http://{addr}{CALLBACK_PATH}")));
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

/// 合成の Gitea へ届いた request。head は小文字にしてある。auth は `Authorization` の値（元の字のまま）。
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    head: String,
    auth: String,
    body: String,
}

/// 合成の Gitea（直接 PAT）。version は 200、Token の発行（POST /users/<name>/tokens）は 201 で `sha1` と要求の scopes を返す。
/// GET /user は `Authorization: token <発行した値>` の時だけ 200、他は 401。repo の作成（POST /user/repos）は 201。他は 500。
/// `/login/oauth/` の経路は持たない（届いた要求は記録し、0 件である事を試験の側で確かめる）。
fn start_gitea() -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<Seen>>> = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let issue_path = format!("/api/v1/users/{USERNAME}/tokens");
    let token_auth = format!("token {TOKEN}");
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
            let auth = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.eq_ignore_ascii_case("authorization")
                        .then(|| v.trim().to_string())
                })
                .unwrap_or_default();
            let mut first = head.lines().next().unwrap_or("").split(' ');
            let method = first.next().unwrap_or("").to_string();
            let target = first.next().unwrap_or("");
            let path = target.split('?').next().unwrap_or("").to_string();
            let (status, answer) = match (method.as_str(), path.as_str()) {
                ("GET", "/api/v1/version") => ("200 OK", json!({ "version": "1.23.0" })),
                ("POST", p) if p == issue_path => {
                    let req: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                    (
                        "201 Created",
                        json!({
                            "id": 1,
                            "name": req["name"],
                            "sha1": TOKEN,
                            "token_last_eight": &TOKEN[TOKEN.len() - 8..],
                            "scopes": req["scopes"]
                        }),
                    )
                }
                ("GET", "/api/v1/user") if auth == token_auth => {
                    ("200 OK", json!({ "id": 1, "login": USERNAME }))
                }
                ("GET", "/api/v1/user") => {
                    ("401 Unauthorized", json!({ "message": "unauthorized" }))
                }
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
                auth,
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

/// 直接 PAT の登録の経路（画面の送信 → 追加入力（username・password・features）→ Token の発行 → 保存）で
/// gitea の資格情報を登録し、登録した接続元の実物の葉だけが、その token で API を呼ぶ。
#[tokio::test]
async fn registration_then_use_of_gitea_credential_end_to_end() {
    shared();
    let sb = Sandbox::new("gitea_register_use_e2e");
    let server = start_server(&sb).await;
    let (api_url, seen) = start_gitea();
    let basic = base64(format!("{USERNAME}:{PASSWORD}").as_bytes());
    let paths = |seen: &Arc<Mutex<Vec<Seen>>>| {
        seen.lock()
            .unwrap()
            .iter()
            .map(|s| format!("{} {}", s.method, s.path))
            .collect::<Vec<_>>()
    };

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

    // proj-a で登録を始める → 追加入力（ログインと、使う操作の選択）を求められる。
    let a = connect(&url, Some("proj-a")).await;
    let r = call_json(&a, "register_submit", begin).await;
    let sc = &r["structuredContent"];
    assert_eq!(sc["status"], json!("input_required"), "{r}");
    let id = sc["registrationId"]
        .as_str()
        .expect("registrationId")
        .to_string();
    let step = sc["stepId"].as_str().expect("stepId").to_string();

    // 追加入力の前は、保存されていない。Token の発行も呼ばれていない。別の接続から状態は見えない。
    assert!(
        server
            .manager
            .get(&ScopeId::Project("proj-a".into()), "gitea")
            .is_err(),
        "追加入力の前に保存されている"
    );
    assert!(
        seen.lock().unwrap().iter().all(|s| s.method != "POST"),
        "追加入力の前に POST が届いた: {:?}",
        paths(&seen)
    );
    let b = connect(&url, Some("proj-b")).await;
    let r = call_json(&b, "register_status", json!({ "registrationId": id })).await;
    assert_eq!(
        r["isError"],
        json!(true),
        "別の接続が登録の状態を見られる: {r}"
    );

    // username・password・features を送る → 葉が PAT を発行し、server が保存して completed に成る（callback・poll は無い）。
    let r = call_json(
        &a,
        "register_submit",
        json!({
            "registrationId": id,
            "stepId": step,
            "values": { "username": USERNAME, "password": PASSWORD, "features": ["repo_user"] }
        }),
    )
    .await;
    let j = r.to_string();
    assert!(!j.contains(TOKEN), "登録の結果に token が出ている: {j}");
    assert!(
        !j.contains(PASSWORD) && !j.contains(&basic),
        "登録の結果に password が出ている"
    );
    assert_eq!(
        r["structuredContent"]["status"],
        json!("completed"),
        "登録が completed に成らない: {j} / Gitea への request: {:?}",
        paths(&seen)
    );
    assert!(
        r["structuredContent"].get("action").is_none(),
        "直接 PAT の登録が認可の action を返した: {j}"
    );
    let last = call_json(&a, "register_status", json!({ "registrationId": id })).await;
    assert_eq!(
        last["structuredContent"]["status"],
        json!("completed"),
        "{last}"
    );
    assert!(!last.to_string().contains(TOKEN), "{last}");
    assert!(
        !last.to_string().contains(PASSWORD),
        "状態の結果に password が出ている"
    );

    // 登録の葉は、Basic の認証で Token を 1 回だけ発行し、発行した token の持ち主を確かめた。OAuth の経路は呼ばない。
    {
        let reqs = seen.lock().unwrap().clone();
        assert!(
            reqs.iter().all(|s| !s.path.starts_with("/login/oauth")),
            "OAuth の経路が呼ばれた: {:?}",
            paths(&seen)
        );
        let issues: Vec<&Seen> = reqs
            .iter()
            .filter(|s| s.method == "POST" && s.path == format!("/api/v1/users/{USERNAME}/tokens"))
            .collect();
        assert_eq!(
            issues.len(),
            1,
            "Token の発行が 1 回でない: {:?}",
            paths(&seen)
        );
        assert_eq!(
            issues[0].auth,
            format!("Basic {basic}"),
            "発行の認証が Basic（username:password）でない"
        );
        let sent: Value = serde_json::from_str(&issues[0].body).unwrap_or(Value::Null);
        assert_eq!(
            sent["scopes"],
            json!(["write:repository", "write:user"]),
            "発行で要求した scope が違う"
        );
        assert!(
            sent["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("superbash-")),
            "発行の name が違う"
        );
        assert!(
            !issues[0].body.contains(PASSWORD),
            "発行の body に password が在る"
        );
        assert!(
            reqs.iter().any(|s| s.method == "GET"
                && s.path == "/api/v1/user"
                && s.auth == format!("token {TOKEN}")),
            "登録の時の GET /user が発行した token で届いていない"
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
    assert!(
        !j.contains(PASSWORD) && !j.contains(&basic),
        "道具の結果に password が出ている"
    );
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
    // 利用の時に password・Basic の値は送られない。Token の発行も増えない。
    assert!(
        used.iter()
            .all(|s| !s.auth.starts_with("Basic") && !s.body.contains(PASSWORD)),
        "利用の request に password が載った"
    );
    assert!(
        used.iter().all(|s| !s.path.ends_with("/tokens")),
        "利用の時に Token の発行が呼ばれた"
    );
    let _ = a.cancel().await;

    // 秘密は実行の記録に残らず、host の認証の値はどの request にも載らない。host の認証は呼ばれていない。
    for secret in [TOKEN, HOST_SECRET, PASSWORD, basic.as_str()] {
        if let Some(p) = find_in_files(&server.runs, secret) {
            panic!("runs の file に秘密がある: {}", p.display());
        }
    }
    let host = HOST_SECRET.to_lowercase();
    assert!(
        seen.lock().unwrap().iter().all(|s| !s.head.contains(&host)),
        "host の認証の値が request に載った"
    );
    assert!(
        seen.lock()
            .unwrap()
            .iter()
            .all(|s| !s.path.starts_with("/login/oauth")),
        "OAuth の経路が呼ばれた"
    );
    assert_no_host_auth();
}
