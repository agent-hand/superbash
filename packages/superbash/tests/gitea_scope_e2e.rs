//! 通しの確認（#43）: 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! header `X-Superbash-Project` の有無・値で、gitea の資格情報の解決が変わる事を確かめる。
//! 拒否の時は API を呼ばない事も、待ち受けだけの listener で確かめる。
//! 登録画面の送信（register_submit）から、登録した token で API を呼ぶまでも確かめる（値は合成）。

mod common;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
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

/// 実物の commands の toolset で server を立てる。返すのは server の address と、実行の記録の置き場。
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
    // 本体の生成（src/generate.rs の DISPATCH_PATH）と同じ配置で、振り分けの file を置く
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

#[tokio::test]
async fn project_header_decides_gitea_credential_scope_end_to_end() {
    let sb = Sandbox::new("gitea_scope_e2e");
    let (addr, _runs) = start_server(&sb).await;

    // gitea の API の代わり。待ち受けるだけで、接続が来ない事を確かめる。
    let api = TcpListener::bind("127.0.0.1:0").unwrap();
    api.set_nonblocking(true).unwrap();
    let api_url = format!("http://{}", api.local_addr().unwrap());

    let url = format!("http://{addr}/mcp?repo=acme@one");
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
        let _ = c.cancel().await;
    }

    // 拒否した時は API へ接続しない
    match api.accept() {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        other => panic!("拒否の時に API へ接続が来た: {other:?}"),
    }
}

/// 登録画面の送信（register_submit）で gitea の token を登録し、同じ project だけがその token で API を呼ぶ。
/// 値は合成。API の代わりは、届いた request の先頭を記録して 500 を返すだけの listener。
#[tokio::test]
async fn register_screen_submit_registers_gitea_token_for_project_end_to_end() {
    const TOKEN: &str = "synthetic-token-e2e-0001";
    const SCREEN: &str = "ui://superbash/register?command=gitea";

    let sb = Sandbox::new("gitea_register_e2e");
    let (addr, runs) = start_server(&sb).await;

    let api = TcpListener::bind("127.0.0.1:0").unwrap();
    let api_url = format!("http://{}", api.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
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
            // 本文が続く時に備えて、もう一度だけ読む（内容は使わない）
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

    let url = format!("http://{addr}/mcp?repo=acme@one");
    let values = json!({ "url": api_url, "token": TOKEN });
    let submit = json!({ "uri": SCREEN, "values": values });

    // project の header が無い送信は登録できない。結果に値は出ない。
    let c = connect(&url, None).await;
    let r = call_json(&c, "register_submit", submit.clone()).await;
    assert_eq!(r["isError"], json!(true), "{r}");
    assert_eq!(r["structuredContent"]["ok"], json!(false), "{r}");
    assert!(!r.to_string().contains(TOKEN), "{r}");
    let _ = c.cancel().await;

    let a = connect(&url, Some("proj-a")).await;
    // 必須の欄（token）が欠けた送信は error（command を動かさない）
    let r = call_json(
        &a,
        "register_submit",
        json!({ "uri": SCREEN, "values": { "url": api_url } }),
    )
    .await;
    assert_eq!(r["isError"], json!(true), "{r}");
    assert!(r.get("structuredContent").is_none_or(Value::is_null), "{r}");

    // proj-a で登録する。結果は成否と終了 code だけ。
    let r = call_json(&a, "register_submit", submit.clone()).await;
    assert_eq!(
        r["structuredContent"],
        json!({ "ok": true, "exit_code": 0, "timed_out": false }),
        "{r}"
    );
    assert!(!r.to_string().contains(TOKEN), "{r}");
    assert!(
        seen.lock().unwrap().is_empty(),
        "登録は API を呼ばない: {:?}",
        seen.lock().unwrap()
    );
    // 実行の記録の置き場に token を書かない
    if let Some(p) = find_in_files(&runs, TOKEN) {
        panic!("runs の file に token がある: {}", p.display());
    }

    let args = json!({
        "action": "execute",
        "name": "gitea repo create",
        "args": { "repo": "example-user/x", "url": api_url }
    });

    // 別の project は未登録のまま。API へ接続しない。
    let b = connect(&url, Some("proj-b")).await;
    let j = call_json(&b, "superbash-command", args.clone())
        .await
        .to_string();
    assert!(j.contains("not_registered"), "{j}");
    assert!(!j.contains(TOKEN), "{j}");
    assert!(
        seen.lock().unwrap().is_empty(),
        "別の project が API を呼んだ"
    );
    let _ = b.cancel().await;

    // 登録した project は、その token で API を呼ぶ（API は 500 を返すので command は失敗する）。
    let j = call_json(&a, "superbash-command", args).await.to_string();
    assert!(!j.contains("not_registered"), "{j}");
    assert!(!j.contains(TOKEN), "道具の結果に token が出ている: {j}");
    let heads = seen.lock().unwrap().clone();
    assert!(!heads.is_empty(), "API へ request が届いていない: {j}");
    let want = format!("authorization: token {TOKEN}");
    assert!(
        heads.iter().any(|h| h.contains(&want)),
        "登録した token が authorization に無い（request {} 件）",
        heads.len()
    );
    if let Some(p) = find_in_files(&runs, TOKEN) {
        panic!("runs の file に token がある: {}", p.display());
    }
    let _ = a.cancel().await;
}
