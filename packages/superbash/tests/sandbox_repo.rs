//! `--sandbox` を接続 URL の経路（`/mcp?repo=`）で確かめる（docs/exec-contract.md 6・7 章。#53）。
//! 本体の binary を起こし、利用側 repo の参照から実物の準備（#36）を通して、準備済みの toolset ごとの
//! Runner に sandbox が付く事を、実際の許可・拒否で見る。GitHub の URL は使い捨ての bare repo に向ける。
//! 実際に止まる事の test は、仕組みが使える時だけ走る（無ければ skip）。

mod common;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use common::{Sandbox, copy_dir, git, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use serde_json::{Value, json};
use superbash::sandbox::Mechanism;

type Client = RunningService<RoleClient, ()>;

fn gh(sb: &Sandbox) -> PathBuf {
    sb.root.join("gh")
}

fn home(sb: &Sandbox) -> PathBuf {
    sb.root.join("home")
}

/// `fill` で中身を置いた repo を `gh/acme/<repo>.git` に作る。
fn bare(sb: &Sandbox, repo: &str, fill: impl FnOnce(&Path)) {
    let work = sb.root.join(format!("git-{repo}"));
    fs::create_dir_all(&work).unwrap();
    fill(&work);
    git(&work, &["init", "-q"]);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "fixture"]);
    let dest = gh(sb).join("acme").join(format!("{repo}.git"));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    git(
        &sb.root,
        &[
            "clone",
            "-q",
            "--bare",
            work.to_str().unwrap(),
            dest.to_str().unwrap(),
        ],
    );
}

/// 供給側（sandbox-tools を `pkg/` に置いた repo）と、それを参照する利用側 repo を作る。
fn repos(sb: &Sandbox) {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sandbox-tools");
    bare(sb, "tools", |w| copy_dir(&fixture, &w.join("pkg")));
    let toolset: Vec<Value> = ["sbx-default", "sbx-net-off", "sbx-net-on"]
        .iter()
        .map(|n| json!({ "name": n, "source": "acme@tools", "path": "pkg" }))
        .collect();
    let manifest = json!([{ "version": "1.0.0", "toolset": toolset }]);
    bare(sb, "consumer", |w| {
        fs::write(
            w.join(".superbash.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
    });
}

/// 起動した本体の superbash。drop で止める。
struct Server {
    _child: tokio::process::Child,
    /// 起動の 1 行を読んだ後も stdout を握っておく（閉じると出力が失敗する）
    _stdout: tokio::io::BufReader<tokio::process::ChildStdout>,
    endpoint: String,
}

/// 本体の binary を引数の toolset 無しで起こす（契約 7 章）。toolset は接続 URL で選ぶ。
async fn start(sb: &Sandbox, extra: &[&str]) -> Server {
    use tokio::io::{AsyncBufReadExt, BufReader};

    let mut cmd = tokio::process::Command::new(env!("CARGO_BIN_EXE_superbash"));
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap());
    for (k, v) in sb.env() {
        cmd.env(k, v);
    }
    cmd.env("GIT_CONFIG_COUNT", "1")
        .env(
            "GIT_CONFIG_KEY_0",
            format!("url.file://{}/.insteadOf", gh(sb).display()),
        )
        .env("GIT_CONFIG_VALUE_0", "https://github.com/");
    cmd.current_dir(&sb.root)
        .args(["--host", "127.0.0.1", "--port", "0"])
        .args(extra)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    let mut child = cmd.spawn().expect("superbash を起動できない");
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let n = tokio::time::timeout(Duration::from_secs(120), stdout.read_line(&mut line))
        .await
        .expect("起動の 1 行が 120 秒で出ない")
        .unwrap();
    assert!(n > 0, "起動の 1 行が出ずに終了した");
    let endpoint = line
        .trim()
        .strip_prefix("superbash: listening on ")
        .unwrap_or_else(|| panic!("起動の 1 行が想定と違う: {line:?}"))
        .to_string();
    Server {
        _child: child,
        _stdout: stdout,
        endpoint,
    }
}

async fn connect(s: &Server) -> Client {
    let url = format!("{}?repo=acme@consumer", s.endpoint);
    ().serve(StreamableHttpClientTransport::from_uri(url))
        .await
        .expect("initialize")
}

async fn call(c: &Client, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new("superbash-command").with_arguments(m))
        .await
        .expect("tools/call")
}

fn exit_code(r: &CallToolResult) -> Option<i64> {
    r.structured_content.as_ref().unwrap()["exit_code"].as_i64()
}

fn write(tool: &str, p: &Path) -> Value {
    json!({"name": format!("{tool}-write"), "args": {"path": p.to_str().unwrap()}})
}

fn connect_to(tool: &str, port: u16) -> Value {
    json!({"name": format!("{tool}-connect"), "args": {"port": port}})
}

#[tokio::test]
async fn without_the_option_the_repo_route_restricts_nothing() {
    let sb = Sandbox::new("sbx-repo-off");
    repos(&sb);
    fs::create_dir_all(home(&sb).join("denied")).unwrap();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let s = start(&sb, &[]).await;
    let c = connect(&s).await;

    let f = home(&sb).join("denied/f");
    let r = call(&c, write("net-off", &f)).await;
    assert_eq!(exit_code(&r), Some(0), "{}", text(&r));
    assert!(f.is_file());
    let r = call(&c, connect_to("default", port)).await;
    assert_eq!(exit_code(&r), Some(0), "{}", text(&r));
    c.cancel().await.unwrap();
    drop(l);
}

#[tokio::test]
async fn sandbox_applies_per_tool_rules_on_the_repo_route() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe()) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let sb = Sandbox::new("sbx-repo-on");
    repos(&sb);
    let allowed = home(&sb).join("allowed");
    fs::create_dir_all(&allowed).unwrap();
    fs::create_dir_all(home(&sb).join("denied")).unwrap();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let s = start(&sb, &["--sandbox"]).await;
    let c = connect(&s).await;

    // 供給側の定義の sandbox.write の中は書ける
    for tool in ["net-off", "net-on"] {
        let f = allowed.join(format!("{tool}.txt"));
        let r = call(&c, write(tool, &f)).await;
        assert_eq!(exit_code(&r), Some(0), "{tool}: {}", text(&r));
        assert_eq!(fs::read_to_string(&f).unwrap(), "hello");
    }
    // write の外は書けない（項の無い tool は既定だけ）
    for tool in ["net-off", "net-on", "default"] {
        let f = home(&sb).join("denied").join(format!("{tool}.txt"));
        let r = call(&c, write(tool, &f)).await;
        assert_eq!(exit_code(&r), Some(3), "{tool}: {}", text(&r));
        assert!(text(&r).contains("write failed"), "{}", text(&r));
        assert!(!f.exists());
    }
    // network: true の tool だけが外へ繋げる
    for (tool, want) in [("net-on", 0), ("net-off", 3), ("default", 3)] {
        let r = call(&c, connect_to(tool, port)).await;
        assert_eq!(exit_code(&r), Some(want), "{tool}: {}", text(&r));
    }
    c.cancel().await.unwrap();
    drop(l);
}
