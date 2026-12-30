//! #96 の対象キー解決の追加の独立試験（Issue #137）のうち、実物の gitea（packages/commands の dist）で確かめる分（T3）。
//! 組み立ては #43 の `gitea_scope_e2e.rs` と同じ（実際の MCP client → server → 実物の wrapper → 実物の gitea）。
//! 既存の試験は変えない。値は全て合成で、API の代わりは request の先頭を記録して 500 を返すだけの listener である。
//! - 登録した対象（URL）へだけ、登録した token で API を呼ぶ。同じ project でも別の対象は `not_registered` で、API へ接続しない。
//! - 登録と利用で URL の正規化が同じである（末尾の `/` の違いは同じ対象。#99 6.1）。
//! - sub path の違いは別の対象である（#99 6.1 の確定 Q3）。
//! - 秘密の値は、道具の結果と実行の記録の置き場に出ない。
//!
//! 登録の置き方（指示 bb-885rxp）: 登録の画面・登録の葉は通さない。server と同じ `CredentialManager` へ、既存の `put` で
//! 承認済みの型（version 1 の gitea の typed credential）の合成の credential を置く。scopeId は接続の project、
//! credentialRef は `gitea`、targetKey は #99 6.1 の正規化した URL（末尾の `/` を落とした値。sub path は含む）である。
//! 利用は、実物の通常の葉（`gitea repo create`）へ server が stdin の 1 行の JSON で渡す経路をそのまま通る。
//! 端からの登録 → 利用の通しは、この file では見ない（#80 の統合で見る）。
//!
//! 前提: `Runner::with_credentials` と `targetBinding` を使うので、#96 候補 `e7f7c5d` 以降の src と、
//! #112 `f822b62` 以降の gitea の葉（dist）が要る。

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
use superbash::credential::{CredentialManager, ScopeId};
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Client = RunningService<RoleClient, ()>;

/// 接続の project（header `x-superbash-project` の値）。資格情報の scopeId になる。
const PROJECT: &str = "proj-a";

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

/// 実物の commands の toolset で server を立てる。返すのは server の address、実行の記録の置き場、
/// server と同じ共通の保存（合成の credential を置くのに使う）。
async fn start_server(sb: &Sandbox) -> (SocketAddr, PathBuf, Arc<CredentialManager>) {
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
    // 共通の資格情報の保存（Issue #96）。保存の根は tool の process へ渡さない
    let manager = Arc::new(superbash::credential::CredentialManager::new(Some(
        cred.clone(),
    )));
    let shared = manager.clone();
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs.clone())
            .with_credentials(manager.clone(), Some(cred.clone())))
    });
    let server = ConnectionServer::new(Arc::new(CommandsPrepare { root }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    (addr, runs_dir, shared)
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

/// 合成の API。届いた request の先頭（小文字）を記録し、500 を返す。
struct Api {
    /// `http://127.0.0.1:<port>`（末尾の `/` 無し）
    url: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Api {
    fn start() -> Api {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        std::thread::spawn(move || {
            for stream in l.incoming() {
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
        Api { url, seen }
    }

    fn heads(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    fn clear(&self) {
        self.seen.lock().unwrap().clear();
    }
}

/// `url` の対象に `token` を登録した状態を作る（登録の画面・登録の葉は通さない）。
/// 共通の保存へ、既存の `put` で承認済みの型の合成の credential を置く。
/// scopeId は接続の project、credentialRef は `gitea`、targetKey と `credentials.url` は
/// #99 6.1 の正規化した URL（末尾の `/` を落とした値。sub path は含む）。
async fn register(manager: &CredentialManager, url: &str, token: &str, what: &str) {
    let target = url.trim_end_matches('/');
    let credentials = json!({
        "version": 1,
        "url": target,
        "login": "example-user",
        "scopes": ["read:user", "write:repository", "write:user", "write:organization"],
        "scopes_verified": true,
        "access_token": token,
    });
    manager
        .put(
            &ScopeId::Project(PROJECT.to_string()),
            "gitea",
            target,
            &credentials,
        )
        .unwrap_or_else(|e| panic!("{what}: 合成の credential を置けない: {e}"));
}

/// `gitea repo create --url <url>` を実行し、結果の全体を文字列で返す。
async fn repo_create(c: &Client, url: &str) -> String {
    call_json(
        c,
        "superbash-command",
        json!({
            "action": "execute",
            "name": "gitea repo create",
            "args": { "repo": "example-user/x", "url": url }
        }),
    )
    .await
    .to_string()
}

/// `j`（道具の結果）が `not_registered` で、token が出ておらず、`api` へ request が届いていない。
fn assert_not_registered(j: &str, api: &Api, token: &str, what: &str) {
    assert!(!j.contains(token), "{what}: 道具の結果に token が出ている");
    assert!(
        api.heads().is_empty(),
        "{what}: 未登録の対象なのに API へ request が届いた（{} 件）。結果: {j}",
        api.heads().len()
    );
    assert!(
        j.contains("not_registered"),
        "{what}: not_registered でない: {j}"
    );
}

/// `j`（道具の結果）に token が出ておらず、`api` へ `token` の authorization の request が届いている。
fn assert_called_with(j: &str, api: &Api, token: &str, what: &str) -> Vec<String> {
    assert!(!j.contains(token), "{what}: 道具の結果に token が出ている");
    assert!(
        !j.contains("not_registered"),
        "{what}: not_registered になった: {j}"
    );
    let heads = api.heads();
    assert!(
        !heads.is_empty(),
        "{what}: API へ request が届いていない: {j}"
    );
    let want = format!("authorization: token {token}");
    assert!(
        heads.iter().all(|h| h.contains(&want)),
        "{what}: 登録した token でない request がある（request {} 件）",
        heads.len()
    );
    heads
}

/// T3（N-4・N-5）: 同じ project で対象 A だけを登録した時、対象 B（別の port）は `not_registered` で
/// API へ接続しない。対象 A へは A の token で呼ぶ。B を別の token で登録した後も、A へは A の token、
/// B へは B の token だけが届く。token は道具の結果と実行の記録の置き場に出ない。
#[tokio::test]
async fn t3_real_gitea_uses_only_the_token_registered_for_the_same_target() {
    const TOKEN_A: &str = "synthetic-token-137-a-71c4";
    const TOKEN_B: &str = "synthetic-token-137-b-e902";
    let sb = Sandbox::new("gitea_target_137_match");
    let (addr, runs, manager) = start_server(&sb).await;
    let a = Api::start();
    let b = Api::start();
    assert_ne!(a.url, b.url);
    let c = connect(&format!("http://{addr}/mcp?repo=acme@one"), PROJECT).await;

    register(&manager, &a.url, TOKEN_A, "A の登録").await;
    assert!(
        a.heads().is_empty() && b.heads().is_empty(),
        "登録は API を呼ばない"
    );

    let j = repo_create(&c, &b.url).await;
    assert_not_registered(&j, &b, TOKEN_A, "A だけ登録・B を利用");
    assert!(
        a.heads().is_empty(),
        "B の利用で A の API へ request が届いた"
    );

    let j = repo_create(&c, &a.url).await;
    assert_called_with(&j, &a, TOKEN_A, "A を登録・A を利用");
    assert!(
        b.heads().is_empty(),
        "A の利用で B の API へ request が届いた"
    );

    register(&manager, &b.url, TOKEN_B, "B の登録").await;
    a.clear();
    let j = repo_create(&c, &b.url).await;
    assert_called_with(&j, &b, TOKEN_B, "B を登録・B を利用");
    assert!(
        !j.contains(TOKEN_A),
        "B の利用の結果に A の token が出ている"
    );
    assert!(
        a.heads().is_empty(),
        "B の利用で A の API へ request が届いた"
    );
    b.clear();
    let j = repo_create(&c, &a.url).await;
    assert_called_with(&j, &a, TOKEN_A, "B の登録の後・A を利用");
    assert!(
        !j.contains(TOKEN_B),
        "A の利用の結果に B の token が出ている"
    );
    assert!(
        b.heads().is_empty(),
        "A の利用で B の API へ request が届いた"
    );

    for t in [TOKEN_A, TOKEN_B] {
        if let Some(p) = find_in_files(&runs, t) {
            panic!("runs の file に token がある: {}", p.display());
        }
    }
    let _ = c.cancel().await;
}

/// T3（#99 6.1）: 登録と利用で URL の正規化が同じ。末尾の `/` の有無だけが違う URL は同じ対象である。
#[tokio::test]
async fn t3_real_gitea_trailing_slash_is_the_same_target_in_register_and_use() {
    const TOKEN: &str = "synthetic-token-137-n-4ab8";
    let sb = Sandbox::new("gitea_target_137_norm");
    let (addr, runs, manager) = start_server(&sb).await;
    let c = connect(&format!("http://{addr}/mcp?repo=acme@one"), PROJECT).await;

    // 末尾の / 付きで登録し、無しで利用する
    let a = Api::start();
    register(&manager, &format!("{}/", a.url), TOKEN, "/ 付きの登録").await;
    let j = repo_create(&c, &a.url).await;
    assert_called_with(&j, &a, TOKEN, "/ 付きで登録・/ 無しで利用");

    // 末尾の / 無しで登録し、付きで利用する
    let b = Api::start();
    register(&manager, &b.url, TOKEN, "/ 無しの登録").await;
    let j = repo_create(&c, &format!("{}/", b.url)).await;
    let heads = assert_called_with(&j, &b, TOKEN, "/ 無しで登録・/ 付きで利用");
    assert!(
        heads.iter().all(|h| h.contains(" /api/v1/")),
        "API の path が <base>/api/v1/… でない: {:?}",
        heads
            .iter()
            .map(|h| h.lines().next().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    );

    if let Some(p) = find_in_files(&runs, TOKEN) {
        panic!("runs の file に token がある: {}", p.display());
    }
    let _ = c.cancel().await;
}

/// T3（#99 6.1 の確定 Q3）: 正規化した URL は sub path を含む。同じ host・port でも sub path が違えば
/// 別の対象で、`not_registered` になり API へ接続しない。登録した sub path へは `<base>/api/v1/…` で呼ぶ。
///
/// 未達（Red）: #96 の実装 `0a170c1` では失敗する。実物の gitea は record の名前を `protocol://host` だけから
/// 作り（`packages/commands/src/gitea/lib/credential.ts` の `giteaProvider`）、sub path を対象に含めない。
/// そのため sub-a で登録した token が sub-b への request に使われる。この試験は弱めず、失敗のまま残す。
#[tokio::test]
async fn t3_real_gitea_sub_path_is_a_separate_target() {
    const TOKEN: &str = "synthetic-token-137-p-c35e";
    let sb = Sandbox::new("gitea_target_137_path");
    let (addr, runs, manager) = start_server(&sb).await;
    let c = connect(&format!("http://{addr}/mcp?repo=acme@one"), PROJECT).await;
    let api = Api::start();

    register(
        &manager,
        &format!("{}/sub-a", api.url),
        TOKEN,
        "sub-a の登録",
    )
    .await;

    let j = repo_create(&c, &format!("{}/sub-b", api.url)).await;
    assert_not_registered(&j, &api, TOKEN, "sub-a を登録・sub-b を利用");
    let j = repo_create(&c, &api.url).await;
    assert_not_registered(&j, &api, TOKEN, "sub-a を登録・path 無しを利用");

    let j = repo_create(&c, &format!("{}/sub-a/", api.url)).await;
    let heads = assert_called_with(&j, &api, TOKEN, "sub-a を登録・sub-a/ を利用");
    assert!(
        heads.iter().all(|h| h.contains(" /sub-a/api/v1/")),
        "API の path が <base>/api/v1/… でない: {:?}",
        heads
            .iter()
            .map(|h| h.lines().next().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    );

    if let Some(p) = find_in_files(&runs, TOKEN) {
        panic!("runs の file に token がある: {}", p.display());
    }
    let _ = c.cancel().await;
}
