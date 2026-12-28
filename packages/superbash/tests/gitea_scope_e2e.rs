//! 通しの確認（#43）: 実際の MCP client → server → 実物の wrapper → 実物の gitea（packages/commands の dist）。
//! header `X-Superbash-Project` の有無・値で、gitea の資格情報の解決が変わる事を確かめる。
//! 拒否の時は API を呼ばない事も、待ち受けだけの listener で確かめる。

mod common;

use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::Sandbox;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::json;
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

#[tokio::test]
async fn project_header_decides_gitea_credential_scope_end_to_end() {
    let sb = Sandbox::new("gitea_scope_e2e");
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
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        Ok(Runner::new(p.clone(), runs.clone()).with_credential_root(cred.clone()))
    });
    let server = ConnectionServer::new(Arc::new(CommandsPrepare { root }), factory);
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });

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
        let mut headers = HashMap::new();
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
