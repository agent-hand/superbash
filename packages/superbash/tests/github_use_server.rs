//! #164（仕様 docs/specs/github-credential-use.md 第 4 版 `a29227d7`）: GU-15 (a)(b)・GU-16・GU-36〜GU-39。
//! 実際の MCP client → Server → 実物の wrapper → 実物の github の葉（packages/commands の dist）。
//! 登録済みのレコードは、登録の処理を起こさずに `CredentialManager::put` で置く。値は全て合成。
//!
//! 実物の GitHub へは 1 件も送らない。github の葉は宛先が `https://api.github.com` に固定なので、
//! 振り分けの file（dispatch/run.mjs）の前に置いた shim が、葉の process の `fetch` を合成の物に差し替える。
//! 合成の `fetch` は network を使わず、method・URL・`Authorization` の sha256・JSON の body を
//! `<pkg>/fetch-log.jsonl` に記録する（token の値は記録しない）。葉の argv と、env のキーの一覧・判定の結果（env の値は記録しない）は `<pkg>/leaf-log.jsonl` に記録する。
//!
//! 第 4 版（ADR 0001）の前提:
//! - 保存の軸は接続元キー（header `X-Superbash-Project`）と最上位 command 名 `github` だけ。owner はキーでない。
//! - owner と `credentials.account.login` の照合は葉だけが行う。違えば葉が終了 code 4（E-3）で拒否する。
//! - header が無ければ `scope_unbound`、型に合わなければ `scope_invalid`。葉は起きない。
//!
//! この file は #96（`superbash::credential`）と #52（github の葉）が入った木でだけ build・実行できる。
//! 流用元: #110 の `gitea_use_server.rs`（`34163db`）の起動・接続・shim の形。

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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

/// 合成の GitHub の access token（秘密 A）。
const A: &str = "synthetic-github-access-a-0001";
/// 合成の Gitea の access token（秘密 G。GU-39 で別の command の登録に使う）。
const G: &str = "synthetic-gitea-access-g-0001";
const ROOT_ENV: &str = "SUPERBASH_CREDENTIAL_ROOT";

/// 葉を起こす前に argv と env のキーの一覧（値は記録しない）を記録し、`fetch` を合成の物に差し替えてから実物の振り分けを読み込む。
/// github 以外の葉では stdin を読み切り、長さと sha256 だけを記録する（資格情報が渡っていない事を見る）。
const SHIM: &str = r#"#!/usr/bin/env node
import fs from 'node:fs';
import crypto from 'node:crypto';
const here = new URL('.', import.meta.url);
const leafLog = new URL('../leaf-log.jsonl', here);
const fetchLog = new URL('../fetch-log.jsonl', here);
const sha = (s) => crypto.createHash('sha256').update(String(s)).digest('hex');
const argv = process.argv.slice(2);
// 合成の秘密（Rust 側の A・G と同じ値）。この file に値がそのまま残らないよう、分けて書く。
const SECRET_A = ['synthetic-github-access', 'a-0001'].join('-');
const SECRET_G = ['synthetic-gitea-access', 'g-0001'].join('-');
const envHas = (s) => Object.entries(process.env).some(([k, v]) => k.includes(s) || String(v).includes(s));
// env の値は記録しない（試験と関係の無い host の値を log に残さない）。キーの一覧と判定の結果だけを残す。
const entry = {
  argv,
  envKeys: Object.keys(process.env).sort(),
  rootEnvPresent: 'SUPERBASH_CREDENTIAL_ROOT' in process.env,
  envHasA: envHas(SECRET_A),
  envHasG: envHas(SECRET_G),
};
if (argv[0] !== 'github') {
  let text = '';
  try { text = fs.readFileSync(0, 'utf8'); } catch {}
  entry.stdinBytes = Buffer.byteLength(text);
  entry.stdinSha256 = sha(text);
}
fs.appendFileSync(leafLog, JSON.stringify(entry) + '\n');
globalThis.fetch = async (input, init = {}) => {
  const href = typeof input === 'string' ? input : (input && input.href) || String((input && input.url) || input);
  const method = String(init.method || 'GET').toUpperCase();
  const auth = new Headers(init.headers || {}).get('authorization');
  let body = null;
  if (typeof init.body === 'string') { try { body = JSON.parse(init.body); } catch {} }
  fs.appendFileSync(fetchLog, JSON.stringify({ tool: argv[0], method, url: href, authSha256: auth === null ? null : sha(auth), body }) + '\n');
  let status = 500;
  let payload = {};
  let u = null;
  try { u = new URL(href); } catch {}
  if (u && u.origin === 'https://api.github.com' && method === 'POST' && body) {
    let m;
    if (u.pathname === '/user/repos') {
      status = 201;
      payload = { html_url: `https://github.com/example-user/${body.name}` };
    } else if ((m = u.pathname.match(/^\/orgs\/([^/]+)\/repos$/))) {
      status = 201;
      payload = { html_url: `https://github.com/${m[1]}/${body.name}` };
    } else if ((m = u.pathname.match(/^\/repos\/([^/]+)\/([^/]+)\/releases$/))) {
      status = 201;
      payload = { id: 1, html_url: `https://github.com/${m[1]}/${m[2]}/releases/tag/${body.tag_name}` };
    }
  }
  return new Response(JSON.stringify(payload), { status, headers: { 'content-type': 'application/json' } });
};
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

    /// project と `github` に対する一件のレコードを置く（登録の処理は起こさない）。
    /// `login`・`account_type` はキーではなく、レコードの `account` の値。
    fn put_github(&self, project: &str, login: &str, account_type: &str) {
        let c = json!({
            "kind": "github-app-user-token",
            "accessToken": A,
            "accessTokenExpiresAt": "2099-01-01T00:00:00Z",
            "account": { "login": login, "type": account_type },
            "features": ["repo.create", "release.create"],
        });
        self.manager
            .put(&ScopeId::Project(project.to_string()), "github", &c)
            .expect("github のレコードを置けない");
    }

    /// project と `gitea`（別のトップレベルの command）に対する一件のレコードを置く。
    fn put_gitea(&self, project: &str) {
        let c = json!({
            "version": 1,
            "url": "http://127.0.0.1:9",
            "login": "example-user",
            "scopes": ["write:repository"],
            "scopes_verified": true,
            "access_token": G,
        });
        self.manager
            .put(&ScopeId::Project(project.to_string()), "gitea", &c)
            .expect("gitea のレコードを置けない");
    }

    fn jsonl(&self, name: &str) -> Vec<Value> {
        match std::fs::read_to_string(self.pkg.join(name)) {
            Ok(t) => t
                .lines()
                .map(|l| {
                    serde_json::from_str(l).unwrap_or_else(|_| panic!("{name} の行が JSON でない"))
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// shim の記録（葉を起こした回数ぶんの行）。
    fn leaf_log(&self) -> Vec<Value> {
        self.jsonl("leaf-log.jsonl")
    }

    /// 合成の `fetch` の記録（葉が API を呼んだ回数ぶんの行）。
    fn fetch_log(&self) -> Vec<Value> {
        self.jsonl("fetch-log.jsonl")
    }
}

async fn start(sb: &Sandbox) -> Srv {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commands = manifest.join("../commands");
    assert!(
        commands.join("tools/github/dist/main.mjs").is_file(),
        "github の dist が無い。packages/commands を build してから実行する"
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

/// 葉が A を使った時の `Authorization`（`Bearer <A>`）の sha256。
fn bearer_sha() -> String {
    Sha256::digest(format!("Bearer {A}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn repo_args(repo: &str) -> Value {
    json!({
        "action": "execute",
        "name": "github repo create",
        "args": { "repo": repo }
    })
}

fn release_args(repo: &str) -> Value {
    json!({
        "action": "execute",
        "name": "github release create",
        "args": { "repo": repo, "tag": "v1.0.0" }
    })
}

fn gitea_repo_args() -> Value {
    json!({
        "action": "execute",
        "name": "gitea repo create",
        "args": { "repo": "example-user/x", "url": "http://127.0.0.1:9" }
    })
}

/// Server が `code` で断り、葉を起こしていない事（葉を起こした回数が `launches` のまま）。秘密は結果に出ない。
fn assert_server_code(what: &str, r: &Value, code: &str, s: &Srv, launches: usize) {
    assert_eq!(r["isError"], json!(true), "{what}: {r}");
    assert_eq!(r["structuredContent"]["code"], json!(code), "{what}: {r}");
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
    assert!(!r.to_string().contains(G), "{what}: 結果に G が出ている");
    let n = s.leaf_log().len();
    assert_eq!(n, launches, "{what}: 葉が起きた（{n} 回）");
}

/// 葉が起き、owner の不一致（E-3、終了 code 4）で葉が拒否した事。Server の code ではない。
fn assert_leaf_owner_mismatch(what: &str, r: &Value) {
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
            .is_some_and(|e| e.contains("account が引数の owner と一致しない")),
        "{what}: error が owner の不一致でない: {r}"
    );
}

/// 葉が終了 code 0 で成功し、結果に A が出ていない事。
fn assert_foreground_ok(what: &str, r: &Value) {
    assert!(!r.to_string().contains(A), "{what}: 結果に A が出ている");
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

/// 葉を起こした回数が `launches` で、argv・env・runs の下の file に A が無く、保存の根が葉へ渡っていない事。
fn assert_leaf_clean(what: &str, s: &Srv, launches: usize) {
    let log = s.leaf_log();
    assert_eq!(log.len(), launches, "{what}: 葉を起こした回数が違う");
    for e in &log {
        assert!(
            !e.to_string().contains(A) && e["envHasA"] == json!(false),
            "{what}: 葉の argv・env に A がある"
        );
        assert!(
            e["rootEnvPresent"] == json!(false)
                && e["envKeys"]
                    .as_array()
                    .is_some_and(|ks| !ks.contains(&json!(ROOT_ENV))),
            "{what}: 保存の根が葉の env に渡っている"
        );
    }
    assert_eq!(
        find_in_files(&s.runs, A),
        None,
        "{what}: runs の下の file に A がある"
    );
}

/// 合成の `fetch` の記録が `expected`（method と URL の列）と同じで、全て A の `Authorization` で呼ばれた事。
fn assert_fetches(what: &str, s: &Srv, expected: &[(&str, &str)]) {
    let log = s.fetch_log();
    let got: Vec<(String, String)> = log
        .iter()
        .map(|e| {
            (
                e["method"].as_str().unwrap_or_default().to_string(),
                e["url"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let want: Vec<(String, String)> = expected
        .iter()
        .map(|(m, u)| (m.to_string(), u.to_string()))
        .collect();
    assert_eq!(got, want, "{what}: API の呼出しが期待と違う");
    for e in &log {
        assert_eq!(
            e["authSha256"],
            json!(bearer_sha()),
            "{what}: 登録した一件（A）以外の Authorization で呼んでいる: {e}"
        );
        assert!(
            !e.to_string().contains(A),
            "{what}: fetch の記録に A がある"
        );
    }
}

const USER_REPOS: &str = "https://api.github.com/user/repos";

/// 成功の経路（Issue #164 の「正しい対象 API 合成成功」）: 個人の account の登録で repo create と release create。
/// 葉は登録した一件を stdin で受け取り、固定の host の正しい API を 1 回ずつ呼ぶ。
#[tokio::test]
async fn ok_registered_user_record_reaches_leaf_and_the_right_api() {
    let sb = Sandbox::new("github_use_ok_user");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-a")).await;

    let r = call_json(&c, repo_args("example-user/x")).await;
    assert_foreground_ok("成功 repo create", &r);
    assert_leaf_clean("成功 repo create", &s, 1);
    assert_fetches("成功 repo create", &s, &[("POST", USER_REPOS)]);

    let r = call_json(&c, release_args("example-user/app")).await;
    assert_foreground_ok("成功 release create", &r);
    assert_leaf_clean("成功 release create", &s, 2);
    assert_fetches(
        "成功 release create",
        &s,
        &[
            ("POST", USER_REPOS),
            (
                "POST",
                "https://api.github.com/repos/example-user/app/releases",
            ),
        ],
    );
    let _ = c.cancel().await;
}

/// 成功の経路: organization の account の登録では、repo create は `/orgs/<owner>/repos` を呼ぶ。
#[tokio::test]
async fn ok_registered_org_record_calls_the_org_api() {
    let sb = Sandbox::new("github_use_ok_org");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-org", "Organization");
    let c = connect(&s.url(), Some("proj-a")).await;
    let r = call_json(&c, repo_args("example-org/x")).await;
    assert_foreground_ok("成功 org repo create", &r);
    assert_leaf_clean("成功 org repo create", &s, 1);
    assert_fetches(
        "成功 org repo create",
        &s,
        &[("POST", "https://api.github.com/orgs/example-org/repos")],
    );
    let _ = c.cancel().await;
}

/// GU-15 (a): 接続元キーと `github` に登録が無い。`not_registered`。葉は起きない。request は 0 回。
#[tokio::test]
async fn gu15a_no_record_is_not_registered_and_leaf_does_not_start() {
    let sb = Sandbox::new("github_use_gu15a");
    let s = start(&sb).await;
    let c = connect(&s.url(), Some("proj-a")).await;
    for (what, args) in [
        ("GU-15(a) repo create", repo_args("example-user/x")),
        ("GU-15(a) release create", release_args("example-user/app")),
    ] {
        let r = call_json(&c, args).await;
        assert_server_code(what, &r, "not_registered", &s, 0);
        assert!(
            s.fetch_log().is_empty(),
            "{what}: API が呼ばれた: {:?}",
            s.fetch_log()
        );
    }
    let _ = c.cancel().await;
}

/// GU-15 (b): 登録した account と違う owner。葉が起きて E-3（終了 code 4）。request は 0 回。
/// Server の `not_registered` ではない。
#[tokio::test]
async fn gu15b_other_owner_is_rejected_by_the_leaf_with_exit_4() {
    let sb = Sandbox::new("github_use_gu15b");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-a")).await;
    for (i, (what, args)) in [
        ("GU-15(b) repo create", repo_args("other-owner/x")),
        ("GU-15(b) release create", release_args("other-owner/app")),
    ]
    .into_iter()
    .enumerate()
    {
        let r = call_json(&c, args).await;
        assert_leaf_owner_mismatch(what, &r);
        assert_leaf_clean(what, &s, i + 1);
        assert!(
            s.fetch_log().is_empty(),
            "{what}: API が呼ばれた: {:?}",
            s.fetch_log()
        );
    }
    let _ = c.cancel().await;
}

/// GU-16: 同じ接続元キーで、登録した owner の別の repository 名で 2 つの葉を実行。どちらも同じ一件を受け取る。
#[tokio::test]
async fn gu16_two_repositories_of_the_same_owner_get_the_same_record() {
    let sb = Sandbox::new("github_use_gu16");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-a")).await;

    let r = call_json(&c, release_args("example-user/one")).await;
    assert_foreground_ok("GU-16 one", &r);
    let r = call_json(&c, release_args("example-user/two")).await;
    assert_foreground_ok("GU-16 two", &r);
    assert_leaf_clean("GU-16", &s, 2);
    // 2 回とも A の Authorization（同じ一件）で、それぞれの repository の API を呼ぶ。
    assert_fetches(
        "GU-16",
        &s,
        &[
            (
                "POST",
                "https://api.github.com/repos/example-user/one/releases",
            ),
            (
                "POST",
                "https://api.github.com/repos/example-user/two/releases",
            ),
        ],
    );
    let _ = c.cancel().await;
}

/// GU-36: 同じ `X-Superbash-Project` の値の、別の MCP セッション。同じ資格情報を受け取る。
#[tokio::test]
async fn gu36_other_session_with_the_same_header_gets_the_same_record() {
    let sb = Sandbox::new("github_use_gu36");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c1 = connect(&s.url(), Some("proj-a")).await;
    let c2 = connect(&s.url(), Some("proj-a")).await;
    for (n, (what, c)) in [("GU-36 session 1", &c1), ("GU-36 session 2", &c2)]
        .into_iter()
        .enumerate()
    {
        let r = call_json(c, repo_args("example-user/x")).await;
        assert_foreground_ok(what, &r);
        assert_leaf_clean(what, &s, n + 1);
        assert_fetches(what, &s, &vec![("POST", USER_REPOS); n + 1]);
    }
    let _ = c1.cancel().await;
    let _ = c2.cancel().await;
}

/// GU-37: 登録の在る接続元キー A と、登録の無い接続元キー B。B で葉を実行。
/// `not_registered`。葉は起きない。A の資格情報を受け取らない。
#[tokio::test]
async fn gu37_other_connection_key_is_not_registered() {
    let sb = Sandbox::new("github_use_gu37");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-b")).await;
    for (what, args) in [
        ("GU-37 repo create", repo_args("example-user/x")),
        ("GU-37 release create", release_args("example-user/app")),
    ] {
        let r = call_json(&c, args).await;
        assert_server_code(what, &r, "not_registered", &s, 0);
        assert!(
            s.fetch_log().is_empty(),
            "{what}: API が呼ばれた: {:?}",
            s.fetch_log()
        );
    }
    let _ = c.cancel().await;
}

/// GU-38: header が無い／型に合わない。`scope_unbound`／`scope_invalid`。葉は起きない。
/// 登録は project a に在る（セッション単位の scope へ fallback して拾わない事）。
#[tokio::test]
async fn gu38_missing_or_malformed_header_is_rejected_before_the_leaf() {
    let sb = Sandbox::new("github_use_gu38");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    for (label, project, code) in [
        ("header 無し", None, "scope_unbound"),
        ("型に合わない header", Some("a/b"), "scope_invalid"),
    ] {
        let c = connect(&s.url(), project).await;
        for (leaf, args) in [
            ("repo create", repo_args("example-user/x")),
            ("release create", release_args("example-user/app")),
        ] {
            let what = format!("GU-38 {label} {leaf}");
            let r = call_json(&c, args).await;
            assert_server_code(&what, &r, code, &s, 0);
            assert!(
                s.fetch_log().is_empty(),
                "{what}: API が呼ばれた: {:?}",
                s.fetch_log()
            );
        }
        let _ = c.cancel().await;
    }
}

/// GU-39（順方向）: 同じ接続元キーに `gitea` の登録だけが在る状態で `github` の葉を実行。
/// `not_registered`。葉は起きない。`gitea` の資格情報（G）を受け取らない。
#[tokio::test]
async fn gu39a_gitea_record_only_then_github_leaf_is_not_registered() {
    let sb = Sandbox::new("github_use_gu39a");
    let s = start(&sb).await;
    s.put_gitea("proj-a");
    let c = connect(&s.url(), Some("proj-a")).await;
    for (what, args) in [
        ("GU-39 順 repo create", repo_args("example-user/x")),
        ("GU-39 順 release create", release_args("example-user/app")),
    ] {
        let r = call_json(&c, args).await;
        assert_server_code(what, &r, "not_registered", &s, 0);
        assert!(
            s.fetch_log().is_empty(),
            "{what}: API が呼ばれた: {:?}",
            s.fetch_log()
        );
    }
    assert_eq!(
        find_in_files(&s.runs, G),
        None,
        "GU-39 順: runs の下に G がある"
    );
    let _ = c.cancel().await;
}

/// GU-39（逆方向・受取り）: `github` の登録だけが在る状態で、別の command（実物の `gitea`）の葉を実行。
/// `gitea` の葉は `github` の資格情報（A）を受け取らない: 結果・argv・env・stdin・API の呼出しのどこにも A が無い。
/// 結果の形（S-1）は下の `gu39b_..._shape_is_not_registered` で別に見る。
#[tokio::test]
async fn gu39b_github_record_only_then_gitea_leaf_does_not_receive_it() {
    let sb = Sandbox::new("github_use_gu39b_recv");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-a")).await;
    let r = call_json(&c, gitea_repo_args()).await;
    assert!(
        !r.to_string().contains(A),
        "GU-39 逆: 結果に A が出ている: {r}"
    );
    assert_ne!(
        r["structuredContent"]["exit_code"],
        json!(0),
        "GU-39 逆: 別の command の葉が成功している: {r}"
    );
    for e in s.leaf_log() {
        assert!(
            !e.to_string().contains(A) && e["envHasA"] == json!(false),
            "GU-39 逆: 葉の argv・env に A がある"
        );
        assert!(
            e["rootEnvPresent"] == json!(false)
                && e["envKeys"]
                    .as_array()
                    .is_some_and(|ks| !ks.contains(&json!(ROOT_ENV))),
            "GU-39 逆: 保存の根が葉の env に渡っている"
        );
        assert_eq!(
            e["stdinBytes"],
            json!(0),
            "GU-39 逆: 別の command の葉の stdin に何かが渡っている: argv {}",
            e["argv"]
        );
    }
    for e in s.fetch_log() {
        assert_ne!(
            e["authSha256"],
            json!(bearer_sha()),
            "GU-39 逆: 別の command の葉が A の Authorization で呼んでいる: {e}"
        );
        assert!(
            !e.to_string().contains(A),
            "GU-39 逆: fetch の記録に A がある"
        );
    }
    assert_eq!(
        find_in_files(&s.runs, A),
        None,
        "GU-39 逆: runs の下に A がある"
    );
    let _ = c.cancel().await;
}

/// GU-39（逆方向・結果の形）: 仕様の期待は S-1（`not_registered`）で、葉は起きない。
/// 実物の `gitea` の葉と Server の結合での観測。期待と違う時は、この試験を Red のまま残す（期待を弱めない）。
#[tokio::test]
async fn gu39b_github_record_only_then_gitea_leaf_shape_is_not_registered() {
    let sb = Sandbox::new("github_use_gu39b_shape");
    let s = start(&sb).await;
    s.put_github("proj-a", "example-user", "User");
    let c = connect(&s.url(), Some("proj-a")).await;
    let r = call_json(&c, gitea_repo_args()).await;
    assert_server_code("GU-39 逆（形）", &r, "not_registered", &s, 0);
    assert!(
        s.fetch_log().is_empty(),
        "GU-39 逆（形）: API が呼ばれた: {:?}",
        s.fetch_log()
    );
    let _ = c.cancel().await;
}
