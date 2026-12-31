//! #110 GU-20〜GU-27（仕様 docs/specs/gitea-credential-use.md 第 4 版 5.4）: Server を通す条件。
//! 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! 登録済みのレコードは、登録の処理を起こさずに `CredentialManager::put` で置く。値は全て合成。
//! network は 127.0.0.1 の合成の Gitea だけ。
//! 葉の env・argv は、振り分けの file（dispatch/run.mjs）の前に置いた記録用の shim で見る。
//!
//! 第 4 版（ADR 0001）の前提:
//! - 保存の軸は接続元キー（header `X-Superbash-Project`）と最上位 command 名 `gitea` だけ。対象（URL）はキーでない。
//! - `--url` と `credentials.url` の照合は葉だけが行う。違えば葉が `target_not_allowed`（終了 code 4）で拒否する。
//! - header が無ければ `scope_unbound`、型に合わなければ `scope_invalid`。葉は起きない。
//!
//! この file は #96（`superbash::credential`）と #112（葉の stdin の受取り）が入った木でだけ build できる。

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

/// 葉を起こす前に、argv と env のキーの一覧・判定の結果（保存の根の有無、合成の A・H を含むか）を
/// `<pkg>/leaf-log.jsonl` へ 1 行で記録する。env の値は記録しない。
/// `dispatch/stub-only` がある時は、stdin のレコードの url と token の sha256 だけを記録し、実物の葉を起こさずに終わる。
const SHIM: &str = r#"#!/usr/bin/env node
import fs from 'node:fs';
import crypto from 'node:crypto';
const here = new URL('.', import.meta.url);
const log = new URL('../leaf-log.jsonl', here);
// env の値は記録しない（試験と関係の無い host の値を log に残さない）。キーの一覧と判定の結果だけを残す。
// 合成の A・H（Rust 側と同じ値）は、この file に値がそのまま残らないよう、分けて書く。
const envHas = (s) => Object.entries(process.env).some(([k, v]) => k.includes(s) || String(v).includes(s));
const entry = {
  argv: process.argv.slice(2),
  envKeys: Object.keys(process.env).sort(),
  rootEnvPresent: 'SUPERBASH_CREDENTIAL_ROOT' in process.env,
  envHasA: envHas(['synthetic-access', 'a-0001'].join('-')),
  envHasH: envHas(['synthetic-hosttrap', 'h-0110'].join('-')),
};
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

    /// project と `gitea` に対する一件のレコード C0 を置く（登録の処理は起こさない）。
    /// 対象 `target` はキーではなく、C0 の `credentials.url` の値（第 4 版 GU-20）。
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
            .put(&ScopeId::Project(project.to_string()), "gitea", &c0)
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

/// MCP client として繋ぐ（1 回の呼出しが 1 つの MCP セッション）。
/// `project` は header `X-Superbash-Project` の値（None は header 無し）。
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
        .expect("initialize")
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

/// Server が `code` で断り、葉を起こしていない事（葉を起こした回数が `launches` のまま）。
fn assert_server_code(what: &str, r: &Value, code: &str, s: &Srv, launches: usize) {
    assert_eq!(r["isError"], json!(true), "{what}: {r}");
    assert_eq!(r["structuredContent"]["code"], json!(code), "{what}: {r}");
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
    let n = s.leaf_log().len();
    assert_eq!(n, launches, "{what}: 葉が起きた（{n} 回）");
}

/// 葉が起き、葉が `target_not_allowed`（終了 code 4）で拒否した事。Server の code ではない。
fn assert_leaf_target_not_allowed(what: &str, r: &Value) {
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
    assert!(
        r["structuredContent"]["code"].is_null(),
        "{what}: Server の code で断っている（葉の拒否でない）: {r}"
    );
    assert_eq!(r["structuredContent"]["exit_code"], json!(4), "{what}: {r}");
    let out: Value = serde_json::from_str(
        r["structuredContent"]["stdout"]
            .as_str()
            .unwrap_or_default()
            .trim(),
    )
    .unwrap_or_else(|e| panic!("{what}: stdout が JSON でない（{e}）: {r}"));
    assert_eq!(out["ok"], json!(false), "{what}: {r}");
    assert!(
        out["error"]
            .as_str()
            .is_some_and(|e| e.contains("（target_not_allowed）")),
        "{what}: error に （target_not_allowed） が無い: {r}"
    );
}

/// 葉の env・argv・記録の file に、保存の根と A が無い事。
fn assert_leaf_clean(what: &str, s: &Srv, launches: usize) {
    let log = s.leaf_log();
    assert_eq!(log.len(), launches, "{what}: 葉を起こした回数");
    for e in &log {
        assert!(e.get("env").is_none(), "{what}: shim が env の値を記録している");
        let keys = e["envKeys"].as_array().expect("envKeys");
        assert!(
            !keys.contains(&json!(ROOT_ENV)) && e["rootEnvPresent"] == json!(false),
            "{what}: 葉の env に {ROOT_ENV} がある"
        );
        assert!(
            keys.contains(&json!("SUPERBASH_PROJECT_STATE")),
            "{what}: 葉の env に SUPERBASH_PROJECT_STATE が無い（shim が葉の env を見ていない）"
        );
        assert_eq!(e["envHasA"], json!(false), "{what}: 葉の env に A がある");
        assert_eq!(e["envHasH"], json!(false), "{what}: 葉の env に H がある");
        assert!(!e.to_string().contains(A), "{what}: 葉の記録に A がある");
        assert!(!e["argv"].to_string().contains(A), "{what}: 葉の argv に A がある");
    }
    if let Some(p) = find_in_files(&s.runs, A) {
        panic!("{what}: runs の file に A がある: {}", p.display());
    }
}

/// 合成の Gitea に、release の作成の要求がちょうど `n` 件、全て `Authorization: token A` で届いた事。
fn assert_release_requests(what: &str, g: &Gitea, n: usize) {
    let heads = g.heads();
    assert_eq!(heads.len(), n, "{what}: 要求の数: {heads:?}");
    for h in &heads {
        assert!(
            h.starts_with("post /api/v1/repos/example-org/app/releases "),
            "{what}: 要求の先頭: {:?}",
            h.lines().next()
        );
        assert!(
            h.contains(&format!("authorization: token {A}\r\n")),
            "{what}: Authorization: token A が無い"
        );
    }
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

/// GU-20: project a に `gitea` のレコード C0（url が t1）がある。project a で `--url t1` の release create。
#[tokio::test]
async fn gu20_registered_record_reaches_leaf_and_gitea() {
    let sb = Sandbox::new("gitea_use_gu20");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), Some("proj-a")).await;
    let r = call_json(&c, release_args(&g.url, false)).await;
    assert_foreground_ok("GU-20", &r);
    assert_release_requests("GU-20", &g, 1);
    assert_leaf_clean("GU-20", &s, 1);
    let _ = c.cancel().await;
}

/// GU-21: レコードが無い project a で repo create・release create。
#[tokio::test]
async fn gu21_no_record_is_not_registered_and_leaf_does_not_start() {
    // 合成の host credential（H。実在しない値）。この試験の sandbox の振り分けの file にだけ置く
    //（Board の指示 bb-db4i4f・bb-9tx6nn）。試験の process の env は変えない（他の試験へ伝わらない）。
    // 葉が起きれば、罠が H を葉の env に置き、shim が leaf-log へ envHasH（真）を記録する。葉が起きなければ H はどこにも出ない。
    // 小文字だけにする（合成の Gitea は request の先頭を小文字にして記録する）。
    const H: &str = "synthetic-hosttrap-h-0110";
    const H_ENVS: [&str; 3] = ["GITEA_TOKEN", "GITEA_ACCESS_TOKEN", "GIT_PASSWORD"];
    fn files_with(dir: &Path, needle: &str, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                files_with(&p, needle, out);
            } else if let Ok(bytes) = std::fs::read(&p)
                && String::from_utf8_lossy(&bytes).contains(needle)
            {
                out.push(p);
            }
        }
    }
    let sb = Sandbox::new("gitea_use_gu21");
    let s = start(&sb).await;
    // 罠: この sandbox の振り分けの file（dispatch/run.mjs）の先頭で、H を葉の env に置く。
    let shim_path = s.pkg.join("dispatch/run.mjs");
    let shebang = "#!/usr/bin/env node\n";
    let shim = std::fs::read_to_string(&shim_path).unwrap();
    assert!(shim.starts_with(shebang), "GU-21: shim の先頭が shebang でない");
    let trap = format!(
        "{shebang}for (const k of {}) process.env[k] = '{H}';\n",
        serde_json::to_string(&H_ENVS).unwrap()
    );
    std::fs::write(&shim_path, shim.replacen(shebang, &trap, 1)).unwrap();
    let g = gitea("127.0.0.1");
    let c = connect(&s.url(), Some("proj-a")).await;
    for (what, args) in [
        ("GU-21 repo create", repo_args(&g.url)),
        ("GU-21 release create", release_args(&g.url, false)),
    ] {
        // 罠が置かれている事（振り分けの file に H がある）。試験の process の env には H を置いていない。
        assert!(
            std::fs::read_to_string(&shim_path).unwrap().contains(H),
            "{what}: 罠の file に H が無い"
        );
        for k in H_ENVS {
            assert_ne!(std::env::var(k).as_deref(), Ok(H), "{what}: 試験の process の env {k} に H がある");
        }
        let r = call_json(&c, args).await;
        assert_server_code(what, &r, "not_registered", &s, 0);
        assert!(g.heads().is_empty(), "{what}: 要求が届いた: {:?}", g.heads());
        // H の非露出: tool の結果（content・structuredContent の全体）、合成の Gitea、sandbox の下の全ての file
        //（runs・pkg と leaf-log・保存の根・home）に H が無い。
        assert!(!r.to_string().contains(H), "{what}: 結果に H が出ている: {r}");
        assert!(
            !g.heads().iter().any(|h| h.contains(H)),
            "{what}: H が合成の Gitea に届いた"
        );
        // shim は env の値を記録しない。葉が起きて罠が効いていれば、leaf-log の行の envHasH が真になる。
        assert!(
            s.leaf_log().iter().all(|e| e["envHasH"] == json!(false)),
            "{what}: 葉の env に H がある"
        );
        // H を持つ file は罠の file だけ。
        let mut found = Vec::new();
        files_with(&sb.root, H, &mut found);
        assert_eq!(found, vec![shim_path.clone()], "{what}: 罠の file の他に H がある");
    }
    let _ = c.cancel().await;
}

/// GU-22（第 4 版）: t1 のレコードがある時、project a で `--url t2`。
/// C0 は葉へ渡り、葉が `target_not_allowed`（終了 code 4）で拒否する。t1・t2 のどちらへも要求は 0。
#[tokio::test]
async fn gu22_other_target_is_rejected_by_the_leaf() {
    let sb = Sandbox::new("gitea_use_gu22");
    let s = start(&sb).await;
    let (t1, t2) = (gitea("127.0.0.1"), gitea("127.0.0.1"));
    s.put("proj-a", &t1.url);
    let c = connect(&s.url(), Some("proj-a")).await;
    for (i, (what, args)) in [
        ("GU-22 repo create", repo_args(&t2.url)),
        ("GU-22 release create", release_args(&t2.url, false)),
    ]
    .into_iter()
    .enumerate()
    {
        let r = call_json(&c, args).await;
        assert_leaf_target_not_allowed(what, &r);
        assert_leaf_clean(what, &s, i + 1);
        assert!(t2.heads().is_empty(), "{what}: t2 に要求が届いた: {:?}", t2.heads());
        assert!(t1.heads().is_empty(), "{what}: t1 に要求が届いた: {:?}", t1.heads());
    }
    let _ = c.cancel().await;
}

/// GU-23: レコードが project a にある時、project b（別の接続元キー）の接続で `--url t1`。
#[tokio::test]
async fn gu23_other_project_is_not_registered() {
    let sb = Sandbox::new("gitea_use_gu23");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), Some("proj-b")).await;
    for (what, args) in [
        ("GU-23 repo create", repo_args(&g.url)),
        ("GU-23 release create", release_args(&g.url, false)),
    ] {
        let r = call_json(&c, args).await;
        assert_server_code(what, &r, "not_registered", &s, 0);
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
    let c = connect(&s.url(), Some("proj-a")).await;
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
    assert_release_requests("GU-24", &g, 1);
    assert_leaf_clean("GU-24", &s, 1);
    let _ = c.cancel().await;
}

/// GU-25 (a) host の大文字: 葉の正規化で t1 と同じ値になる `--url` は、同じレコードを受け取り成功する。
#[tokio::test]
async fn gu25a_host_uppercase_gets_the_record() {
    let sb = Sandbox::new("gitea_use_gu25a_host");
    let s = start(&sb).await;
    let g = gitea("localhost");
    s.put("proj-a", &g.url);
    let c = connect(&s.url(), Some("proj-a")).await;
    let variant = format!("http://LOCALHOST:{}", g.port);
    let r = call_json(&c, release_args(&variant, false)).await;
    assert_foreground_ok("GU-25a host の大文字", &r);
    assert_release_requests("GU-25a host の大文字", &g, 1);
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
    let c = connect(&s.url(), Some("proj-a")).await;
    let r = call_json(&c, release_args(&format!("{}/", g.url), false)).await;
    assert_foreground_ok("GU-25a 末尾の /", &r);
    assert_release_requests("GU-25a 末尾の /", &g, 1);
    assert_leaf_clean("GU-25a 末尾の /", &s, 1);
    let _ = c.cancel().await;
}

/// GU-25 (a) 既定の port。port 80 は試験で待ち受けられないので、葉を stub にして network へ出さない。
/// 確かめるのは Server の側（`--url` を正規化せずに葉を起こし、project a のレコードが stdin で渡る事）まで。
/// 葉の正規化による成功までは、この条件では確かめない。
#[tokio::test]
async fn gu25a_default_port_gets_the_record_server_side_only() {
    let sb = Sandbox::new("gitea_use_gu25a_port");
    let s = start(&sb).await;
    s.stub_only();
    let t1 = "http://localhost";
    s.put("proj-a", t1);
    let c = connect(&s.url(), Some("proj-a")).await;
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
    // Server は --url を書き換えずに葉へ渡す
    assert!(
        log[0]["argv"].to_string().contains("http://localhost:80"),
        "GU-25a 既定の port: 葉の argv に元の --url が無い: {}",
        log[0]["argv"]
    );
    let _ = c.cancel().await;
}

/// GU-25 (b)（第 4 版）: 正規化した値の scheme・host・port・path のどれかが t1 と違う `--url` は、
/// 葉が起き、葉が `target_not_allowed`（終了 code 4）で拒否する。どの server への要求も 0。
#[tokio::test]
async fn gu25b_different_target_is_rejected_by_the_leaf() {
    let sb = Sandbox::new("gitea_use_gu25b");
    let s = start(&sb).await;
    let (t1, other) = (gitea("127.0.0.1"), gitea("127.0.0.1"));
    s.put("proj-a", &t1.url);
    let c = connect(&s.url(), Some("proj-a")).await;
    for (i, (what, url)) in [
        ("GU-25b scheme", format!("https://127.0.0.1:{}", t1.port)),
        ("GU-25b host", format!("http://localhost:{}", t1.port)),
        ("GU-25b port", other.url.clone()),
        ("GU-25b path", format!("{}/sub", t1.url)),
    ]
    .into_iter()
    .enumerate()
    {
        let r = call_json(&c, release_args(&url, false)).await;
        assert_leaf_target_not_allowed(what, &r);
        assert_leaf_clean(what, &s, i + 1);
        assert!(t1.heads().is_empty(), "{what}: t1 に要求が届いた: {:?}", t1.heads());
        assert!(other.heads().is_empty(), "{what}: 別の server に要求が届いた");
    }
    let _ = c.cancel().await;
}

/// GU-26: header `X-Superbash-Project` が無い接続は `scope_unbound`、型に合わない header の接続は `scope_invalid`。
/// project a に GU-20 のレコードがあっても、葉は起きず、合成の Gitea への要求は 0。
/// MCP セッションは在る（セッション単位の scope へ fallback しない事を見る）。
#[tokio::test]
async fn gu26_missing_or_malformed_header_is_rejected_before_the_leaf() {
    let sb = Sandbox::new("gitea_use_gu26");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    for (label, project, code) in [
        ("header 無し", None, "scope_unbound"),
        ("型に合わない header", Some("a/b"), "scope_invalid"),
    ] {
        let c = connect(&s.url(), project).await;
        for (leaf, args) in [
            ("repo create", repo_args(&g.url)),
            ("release create", release_args(&g.url, false)),
        ] {
            let what = format!("GU-26 {label} {leaf}");
            let r = call_json(&c, args).await;
            assert_server_code(&what, &r, code, &s, 0);
            assert!(g.heads().is_empty(), "{what}: 要求が届いた: {:?}", g.heads());
        }
        let _ = c.cancel().await;
    }
}

/// GU-27: GU-20 のレコードがある時、同じ header（project a）の別の MCP セッションでも同じ資格情報を受け取る。
#[tokio::test]
async fn gu27_other_session_with_the_same_header_gets_the_same_record() {
    let sb = Sandbox::new("gitea_use_gu27");
    let s = start(&sb).await;
    let g = gitea("127.0.0.1");
    s.put("proj-a", &g.url);
    let c1 = connect(&s.url(), Some("proj-a")).await;
    let c2 = connect(&s.url(), Some("proj-a")).await;
    assert_ne!(
        c1.peer_info().is_some(),
        false,
        "GU-27: 1 つ目の接続が initialize されていない"
    );
    for (n, (what, c)) in [("GU-27 session 1", &c1), ("GU-27 session 2", &c2)]
        .into_iter()
        .enumerate()
    {
        let r = call_json(c, release_args(&g.url, false)).await;
        assert_foreground_ok(what, &r);
        assert_release_requests(what, &g, n + 1);
        assert_leaf_clean(what, &s, n + 1);
    }
    let _ = c1.cancel().await;
    let _ = c2.cancel().await;
}
