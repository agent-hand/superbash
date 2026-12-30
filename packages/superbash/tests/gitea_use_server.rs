//! #110 GU-20〜GU-25（仕様 docs/specs/gitea-credential-use.md 5.4）: Server を通す条件。
//! 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! 登録済みのレコードは、登録の処理を起こさずに `CredentialManager::put` で置く。値は全て合成。
//! network は 127.0.0.1 の合成の Gitea だけ。
//! 葉の env・argv は、振り分けの file（dispatch/run.mjs）の前に置いた記録用の shim で見る。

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
use sha2::{Digest, Sha256};
use superbash::config::ToolConfig;
use superbash::credential::{CredentialManager, ScopeId};
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;

/// 合成の access token（秘密 A）。合成の Gitea は request の先頭を小文字にして記録するので、小文字だけにする。
const A: &str = "synthetic-access-a-0001";
const ROOT_ENV: &str = "SUPERBASH_CREDENTIAL_ROOT";

/// 葉を起こす前に、argv と env を `<pkg>/leaf-log.jsonl` へ 1 行で記録する。
/// `dispatch/stub-only` がある時は、stdin のレコードの url と token の sha256 だけを記録し、実物の葉を起こさずに終わる。
const SHIM: &str = r#"#!/usr/bin/env node
import fs from 'node:fs';
import crypto from 'node:crypto';
const here = new URL('.', import.meta.url);
const log = new URL('../leaf-log.jsonl', here);
const entry = { argv: process.argv.slice(2), env: process.env };
if (fs.existsSync(new URL('stub-only', here))) {
  let text = '';
  try { text = fs.readFileSync(0, 'utf8'); } catch {}
  let c;
  try { c = JSON.parse(text).credentials; } catch {}
  entry.stdin = c
    ? { url: c.url, tokenSha256: crypto.createHash('sha256').update(String(c.access_token)).digest('hex') }
    : null;
  fs.appendFileSync(log, JSON.stringify(entry) + '\n');
  process.stdout.write('{"ok":true,"stub":true}\n');
  process.exit(0);
}
fs.appendFileSync(log, JSON.stringify(entry) + '\n');
await import('./real.mjs');
"#;

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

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

struct Srv {
    addr: SocketAddr,
    runs: PathBuf,
    pkg: PathBuf,
    manager: Arc<CredentialManager>,
}

impl Srv {
    fn url(&self) -> String {
        format!("http://{}/mcp?repo=acme@one", self.addr)
    }

    /// project の scope に (`gitea`, target) のレコード C0 を置く（登録の処理は起こさない）。
    fn put(&self, project: &str, target: &str) {
        let c0 = json!({
            "version": 1,
            "url": target,
            "login": "example-user",
            "scopes": ["read:user", "write:user", "write:repository"],
            "scopes_verified": true,
            "access_token": A,
        });
        self.manager
            .put(&ScopeId::Project(project.to_string()), "gitea", target, &c0)
            .expect("レコードを置けない");
    }

    /// shim の記録（葉を起こした回数ぶんの行）。
    fn leaf_log(&self) -> Vec<Value> {
        match std::fs::read_to_string(self.pkg.join("leaf-log.jsonl")) {
            Ok(t) => t
                .lines()
                .map(|l| serde_json::from_str(l).expect("leaf-log の行が JSON でない"))
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    fn stub_only(&self) {
        std::fs::write(self.pkg.join("dispatch/stub-only"), "").unwrap();
    }
}

async fn start(sb: &Sandbox) -> Srv {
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
        root.join("dispatch/real.mjs"),
    )
    .unwrap();
    std::fs::write(root.join("dispatch/run.mjs"), SHIM).unwrap();
    // wrapper は振り分けの file を直接起こす（shebang と実行権限が要る）
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            root.join("dispatch/run.mjs"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
    }

    let runs = sb.dir("runs");
    let cred = sb.dir("credentials");
    let manager = Arc::new(CredentialManager::new(Some(cred.clone())));
    let (runs_f, m) = (runs.clone(), manager.clone());
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs_f.clone()).with_credentials(m.clone(), Some(cred.clone())))
    });
    let server = ConnectionServer::new(Arc::new(CommandsPrepare { root: root.clone() }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    Srv {
        addr,
        runs,
        pkg: root,
        manager,
    }
}

async fn connect(url: &str, project: &'static str) -> Client {
    let mut headers = HashMap::new();
    headers.insert(
        http::HeaderName::from_static("x-superbash-project"),
        http::HeaderValue::from_static(project),
    );
    let config =
        StreamableHttpClientTransportConfig::with_uri(url.to_string()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .unwrap()
}

async fn call_json(c: &Client, args: Value) -> Value {
    let params = CallToolRequestParams::new("superbash-command")
        .with_arguments(args.as_object().unwrap().clone());
    let r = c.call_tool(params).await.expect("tools/call");
    serde_json::to_value(&r).unwrap()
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

/// 合成の Gitea（127.0.0.1 だけで待ち受ける）。届いた接続ごとに、request の先頭（小文字）を 1 件記録する。
/// release の作成の POST には 201、他は 500 を返す。request として読めない接続も 1 件として記録する。
struct Gitea {
    url: String,
    port: u16,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Gitea {
    fn heads(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

fn gitea(host: &str) -> Gitea {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let url = format!("http://{host}:{port}");
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let html = format!("{url}/example-org/app/releases/tag/v1.0.0");
    std::thread::spawn(move || {
        for stream in l.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let end = loop {
                if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break Some(i + 4);
                }
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break None,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            };
            let Some(end) = end else {
                record.lock().unwrap().push("<incomplete>".to_string());
                continue;
            };
            let head = String::from_utf8_lossy(&buf[..end]).to_lowercase();
            let len: usize = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            while buf.len() < end + len {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            let created = head.starts_with("post ")
                && head
                    .split_whitespace()
                    .nth(1)
                    .is_some_and(|p| p.ends_with("/releases"));
            record.lock().unwrap().push(head);
            let (status, body) = if created {
                ("201 Created", json!({ "id": 1, "html_url": html }).to_string())
            } else {
                ("500 Internal Server Error", "{}".to_string())
            };
            let _ = s.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    Gitea { url, port, seen }
}

fn release_args(url: &str, background: bool) -> Value {
    let mut v = json!({
        "action": "execute",
        "name": "gitea release create",
        "args": { "repo": "example-org/app", "tag": "v1.0.0", "url": url }
    });
    if background {
        v["run_in_background"] = json!(true);
    }
    v
}

fn repo_args(url: &str) -> Value {
    json!({
        "action": "execute",
        "name": "gitea repo create",
        "args": { "repo": "example-user/x", "url": url }
    })
}

/// Server が `not_registered` で断り、葉を起こしていない事。
fn assert_not_registered(what: &str, r: &Value, s: &Srv) {
    assert_eq!(r["isError"], json!(true), "{what}: {r}");
    assert_eq!(
        r["structuredContent"]["code"],
        json!("not_registered"),
        "{what}: {r}"
    );
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
    let log = s.leaf_log();
    assert!(log.is_empty(), "{what}: 葉が起きた（{} 回）", log.len());
}

/// 葉の env・argv・記録の file に、保存の根と A が無い事。
fn assert_leaf_clean(what: &str, s: &Srv, launches: usize) {
    let log = s.leaf_log();
    assert_eq!(log.len(), launches, "{what}: 葉を起こした回数");
    for e in &log {
        let env = e["env"].as_object().expect("env");
        assert!(!env.contains_key(ROOT_ENV), "{what}: 葉の env に {ROOT_ENV} がある");
        assert!(
            env.contains_key("SUPERBASH_PROJECT_STATE"),
            "{what}: 葉の env に SUPERBASH_PROJECT_STATE が無い（shim が葉の env を見ていない）"
        );
        assert!(!e["env"].to_string().contains(A), "{what}: 葉の env に A がある");
        assert!(!e["argv"].to_string().contains(A), "{what}: 葉の argv に A がある");
    }
    if let Some(p) = find_in_files(&s.runs, A) {
        panic!("{what}: runs の file に A がある: {}", p.display());
    }
}

/// 合成の Gitea に、release の作成の要求が 1 件だけ、`Authorization: token A` で届いた事。
fn assert_one_release_request(what: &str, g: &Gitea) {
    let heads = g.heads();
    assert_eq!(heads.len(), 1, "{what}: 要求の数: {heads:?}");
    assert!(
        heads[0].starts_with("post /api/v1/repos/example-org/app/releases "),
        "{what}: 要求の先頭: {:?}",
        heads[0].lines().next()
    );
    assert!(
        heads[0].contains(&format!("authorization: token {A}\r\n")),
        "{what}: Authorization: token A が無い"
    );
}

/// 前景の実行が成功した事（終了 code 0、葉の結果の ok が真）。
fn assert_foreground_ok(what: &str, r: &Value) {
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
    assert_ne!(r["isError"], json!(true), "{what}: {r}");
    assert_eq!(r["structuredContent"]["exit_code"], json!(0), "{what}: {r}");
    let out: Value = serde_json::from_str(
        r["structuredContent"]["stdout"]
            .as_str()
            .unwrap_or_default()
            .trim(),
    )
    .unwrap_or_else(|e| panic!("{what}: stdout が JSON でない（{e}）: {r}"));
    assert_eq!(out["ok"], json!(true), "{what}: {r}");
}

/// GU-20: project a に (gitea, t1) のレコードがある。project a で `--url t1` の release create。
#[tokio::test]
async fn gu20_registered_record_reaches_leaf_and_gitea() {
    let sb = Sandbox::new("gitea_use_gu20");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), "proj-a").await;
    let r = call_json(&c, release_args(&g.url, false)).await;
    assert_foreground_ok("GU-20", &r);
    assert_one_release_request("GU-20", &g);
    assert_leaf_clean("GU-20", &s, 1);
    let _ = c.cancel().await;
}

/// GU-21: レコードが無い project a で repo create・release create。
#[tokio::test]
async fn gu21_no_record_is_not_registered_and_leaf_does_not_start() {
    let sb = Sandbox::new("gitea_use_gu21");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    let c = connect(&s.url(), "proj-a").await;
    for (what, args) in [
        ("GU-21 repo create", repo_args(&g.url)),
        ("GU-21 release create", release_args(&g.url, false)),
    ] {
        let r = call_json(&c, args).await;
        assert_not_registered(what, &r, &s);
        assert!(g.heads().is_empty(), "{what}: 要求が届いた: {:?}", g.heads());
    }
    let _ = c.cancel().await;
}

/// GU-22: t1 のレコードがある時、project a で `--url t2`。
#[tokio::test]
async fn gu22_other_target_is_not_registered() {
    let sb = Sandbox::new("gitea_use_gu22");
    let s = start(&sb).await;
    let (t1, t2) = (gitea("127.0.0.1"), gitea("127.0.0.1"));
    s.put("proj-a", &t1.url);
    let c = connect(&s.url(), "proj-a").await;
    for (what, args) in [
        ("GU-22 repo create", repo_args(&t2.url)),
        ("GU-22 release create", release_args(&t2.url, false)),
    ] {
        let r = call_json(&c, args).await;
        assert_not_registered(what, &r, &s);
        assert!(t2.heads().is_empty(), "{what}: t2 に要求が届いた");
        assert!(t1.heads().is_empty(), "{what}: t1 に要求が届いた");
    }
    let _ = c.cancel().await;
}

/// GU-23: t1 のレコードが project a にある時、project b の接続で `--url t1`。
#[tokio::test]
async fn gu23_other_project_is_not_registered() {
    let sb = Sandbox::new("gitea_use_gu23");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), "proj-b").await;
    for (what, args) in [
        ("GU-23 repo create", repo_args(&g.url)),
        ("GU-23 release create", release_args(&g.url, false)),
    ] {
        let r = call_json(&c, args).await;
        assert_not_registered(what, &r, &s);
        assert!(g.heads().is_empty(), "{what}: 要求が届いた");
    }
    let _ = c.cancel().await;
}

/// GU-24: GU-20 を background の実行で行う。
#[tokio::test]
async fn gu24_background_gets_the_same_record() {
    let sb = Sandbox::new("gitea_use_gu24");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), "proj-a").await;
    let r = call_json(&c, release_args(&g.url, true)).await;
    assert!(!r.to_string().contains(A), "GU-24: 結果に A が出ている");
    assert_ne!(r["isError"], json!(true), "GU-24: {r}");
    let status_path = PathBuf::from(
        r["structuredContent"]["status_path"]
            .as_str()
            .unwrap_or_else(|| panic!("GU-24: status_path が無い: {r}")),
    );
    let output_path = PathBuf::from(r["structuredContent"]["output_path"].as_str().unwrap());
    let status = common::wait_for("GU-24 の background の終了", Duration::from_secs(60), || {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&status_path).ok()?).ok()?;
        (v["state"] == "exited").then_some(v)
    })
    .await;
    let output = std::fs::read_to_string(&output_path).unwrap_or_default();
    assert_eq!(
        status["exit_code"],
        json!(0),
        "GU-24: status {status} / output {output}"
    );
    assert!(!output.contains(A), "GU-24: 出力の file に A がある");
    assert_one_release_request("GU-24", &g);
    assert_leaf_clean("GU-24", &s, 1);
    let _ = c.cancel().await;
}

/// GU-25 (a) host の大文字: t1 と同じ値に正規化される `--url` は、同じレコードを受け取り成功する。
#[tokio::test]
async fn gu25a_host_uppercase_gets_the_record() {
    let sb = Sandbox::new("gitea_use_gu25a_host");
    let s = start(&sb).await;
    let g = gitea("localhost");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), "proj-a").await;
    let variant = format!("http://LOCALHOST:{}", g.port);
    let r = call_json(&c, release_args(&variant, false)).await;
    assert_foreground_ok("GU-25a host の大文字", &r);
    assert_one_release_request("GU-25a host の大文字", &g);
    assert_leaf_clean("GU-25a host の大文字", &s, 1);
    let _ = c.cancel().await;
}

/// GU-25 (a) 末尾の `/`。
#[tokio::test]
async fn gu25a_trailing_slash_gets_the_record() {
    let sb = Sandbox::new("gitea_use_gu25a_slash");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), "proj-a").await;
    let r = call_json(&c, release_args(&format!("{}/", g.url), false)).await;
    assert_foreground_ok("GU-25a 末尾の /", &r);
    assert_one_release_request("GU-25a 末尾の /", &g);
    assert_leaf_clean("GU-25a 末尾の /", &s, 1);
    let _ = c.cancel().await;
}

/// GU-25 (a) 既定の port。port 80 は試験で待ち受けられないので、葉を stub にして network へ出さない。
/// 確かめるのは Server の側（葉が起き、t1 のレコードが stdin で渡る事）まで。葉の成功までは確かめない。
#[tokio::test]
async fn gu25a_default_port_gets_the_record_server_side_only() {
    let sb = Sandbox::new("gitea_use_gu25a_port");
    let s = start(&sb).await;
    s.stub_only();
    let t1 = "http://localhost";
    s.put("proj-a", t1);
    let c = connect(&s.url(), "proj-a").await;
    let r = call_json(&c, release_args("http://localhost:80", false)).await;
    assert_foreground_ok("GU-25a 既定の port", &r);
    assert_leaf_clean("GU-25a 既定の port", &s, 1);
    let log = s.leaf_log();
    let want: String = Sha256::digest(A.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        log[0]["stdin"],
        json!({ "url": t1, "tokenSha256": want }),
        "GU-25a 既定の port: 葉が受けたレコード"
    );
    let _ = c.cancel().await;
}

/// GU-25 (b): 正規化した値の scheme・host・port・path のどれかが t1 と違う `--url` は拒否する。
#[tokio::test]
async fn gu25b_different_target_is_rejected() {
    let sb = Sandbox::new("gitea_use_gu25b");
    let s = start(&sb).await;
    let (t1, other) = (gitea("127.0.0.1"), gitea("127.0.0.1"));
    s.put("proj-a", &t1.url);
    let c = connect(&s.url(), "proj-a").await;
    for (what, url) in [
        ("GU-25b scheme", format!("https://127.0.0.1:{}", t1.port)),
        ("GU-25b host", format!("http://localhost:{}", t1.port)),
        ("GU-25b port", other.url.clone()),
        ("GU-25b path", format!("{}/sub", t1.url)),
    ] {
        let r = call_json(&c, release_args(&url, false)).await;
        assert_not_registered(what, &r, &s);
        assert!(t1.heads().is_empty(), "{what}: t1 に要求が届いた: {:?}", t1.heads());
        assert!(other.heads().is_empty(), "{what}: 別の server に要求が届いた");
    }
    let _ = c.cancel().await;
}
