#![allow(dead_code)]

use std::ffi::OsStr;
use std::fs;
use std::net::SocketAddr;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use serde_json::Value;
use superbash::npm::Npm;

pub mod gitfix;

pub fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/example-tools")
}

/// test ごとの使い捨ての dir（target の下）。home・npm の cache・prefix をここに置く。
pub struct Sandbox {
    pub root: PathBuf,
}

impl Sandbox {
    pub fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::create_dir_all(root.join("home")).unwrap();
        Sandbox { root }
    }

    pub fn cache(&self) -> PathBuf {
        self.root.join("npm-cache")
    }

    pub fn env(&self) -> Vec<(&'static str, PathBuf)> {
        vec![
            ("HOME", self.root.join("home")),
            ("npm_config_cache", self.cache()),
            ("npm_config_prefix", self.root.join("prefix")),
            ("npm_config_userconfig", self.root.join("home/.npmrc")),
            ("npm_config_update_notifier", PathBuf::from("false")),
        ]
    }

    /// 環境を引き継がず、使い捨ての cache・prefix に向けた npm。
    pub fn npm(&self) -> Npm {
        Npm {
            clear_env: true,
            envs: self
                .env()
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
        }
    }

    pub fn dir(&self, name: &str) -> PathBuf {
        let d = self.root.join(name);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// `npx --yes --package=<tgz> -- <bin> <args...>` を shell を通さず起動する。
    pub fn npx(&self, tgz: &Path, bin: &str, args: &[&str]) -> std::process::Output {
        let mut c = Command::new("npx");
        c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
        for (k, v) in self.env() {
            c.env(k, v);
        }
        c.current_dir(&self.root)
            .arg("--yes")
            .arg(format!("--package={}", tgz.display()))
            .arg("--")
            .arg(bin)
            .args(args)
            .output()
            .unwrap()
    }

    /// 準備済みの実行 dir の wrapper を、本体と同じ形（`<node> <wrapper> <name> <args の JSON>`）で起動する。
    /// npx・npm は経ない（契約 5 章）。`prefix` は sandbox の prefix（`SUPERBASH_SANDBOX`）。
    pub fn wrapper(
        &self,
        p: &superbash::prepared::PreparedToolset,
        prefix: Option<&str>,
        args: &[&str],
    ) -> std::process::Output {
        let mut c = Command::new(&p.node);
        c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
        for (k, v) in self.env() {
            c.env(k, v);
        }
        if let Some(x) = prefix {
            c.env("SUPERBASH_SANDBOX", x);
        }
        c.current_dir(&self.root)
            .arg(&p.wrapper)
            .args(args)
            .output()
            .unwrap()
    }
}

/// fixture の定義（`.manifest/toolconfig.json`）にある tool の名前。
pub fn tool_names(dir: &Path) -> Vec<String> {
    let path = dir.join(".manifest/toolconfig.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture の定義を読めない: {}: {e}", path.display()));
    let def: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<String> = match &def["tools"] {
        Value::Object(m) => m.keys().cloned().collect(),
        Value::Array(a) => a
            .iter()
            .filter_map(|t| t["name"].as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    assert!(
        !names.is_empty(),
        "fixture に tool が無い: {}",
        path.display()
    );
    names
}

/// fixture の dir から、本体と同じ準備（`prepare_sources`）で実行 dir を作る。
/// fixture の全 tool を source に並べる（取得はしない。SHA は固定の値）。
pub fn prepared_fixture(sb: &Sandbox, dir: &Path) -> superbash::prepared::PreparedToolset {
    let sources: Vec<superbash::prepare::SourceDir> = tool_names(dir)
        .into_iter()
        .map(|name| superbash::prepare::SourceDir {
            source: superbash::consumer::ToolsetSource {
                name,
                owner: "acme".into(),
                repo: "tools".into(),
                path: None,
            },
            sha: "a".repeat(40),
            dir: dir.to_path_buf(),
        })
        .collect();
    superbash::prepare::prepare_sources(
        &sb.npm(),
        "consumer",
        "1.0.0",
        &sources,
        &sb.dir("root"),
        &sb.dir("work"),
    )
    .unwrap()
}

pub fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            fs::copy(e.path(), &to).unwrap(); // 実行の権限も写る
        }
    }
}

pub fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "init.defaultBranch=main",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 起動した superbash（HTTP の MCP server）。drop で止める。
pub struct Server {
    child: tokio::process::Child,
    /// 起動の 1 行を読んだ後も stdout を握っておく（閉じると出力が失敗する）
    _stdout: tokio::io::BufReader<tokio::process::ChildStdout>,
    pub addr: SocketAddr,
}

impl Server {
    pub fn url(&self) -> String {
        format!("http://{}/mcp?repo=acme@consumer", self.addr)
    }

    /// SIGTERM で止め、終わるのを待つ（test の中で止める）。
    pub async fn stop(mut self) {
        if let Some(pid) = self.child.id() {
            // SAFETY: 自分が起動した子の pid に SIGTERM を送るだけ。
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
        }
        tokio::time::timeout(Duration::from_secs(30), self.child.wait())
            .await
            .expect("superbash が SIGTERM で 30 秒以内に終わらない")
            .expect("superbash の終了を待てない");
    }
}

/// fixture の dir を、本体の binary が接続 URL で取れる形に置く（`gh/acme/tools.git` と、
/// その全 tool を参照する `gh/acme/consumer.git`）。`https://github.com/` の向け先にする dir を返す。
/// commit の日時を固定するので、中身が同じなら SHA も同じ（同じ key）。
fn publish_fixture(sb: &Sandbox, toolset: &OsStr) -> PathBuf {
    let src = sb.root.join(Path::new(toolset));
    let names = tool_names(&src);
    let gh = sb.root.join("gh");
    let publish = |repo: &str, fill: &dyn Fn(&Path)| {
        let work = sb.root.join(format!("gh-work-{repo}"));
        let dest = gh.join("acme").join(format!("{repo}.git"));
        for d in [&work, &dest] {
            if d.exists() {
                fs::remove_dir_all(d).unwrap();
            }
        }
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fill(&work);
        let dest_s = dest.to_str().unwrap().to_string();
        for args in [
            &["init", "-q"][..],
            &["add", "-A"][..],
            &["commit", "-q", "-m", "fixture"][..],
            &["clone", "-q", "--bare", ".", dest_s.as_str()][..],
        ] {
            let out = Command::new("git")
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap())
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
                .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z")
                .args([
                    "-c",
                    "user.name=test",
                    "-c",
                    "user.email=test@example.invalid",
                ])
                .args([
                    "-c",
                    "init.defaultBranch=main",
                    "-c",
                    "protocol.file.allow=always",
                ])
                .args(args)
                .current_dir(&work)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    };
    publish("tools", &|w| copy_dir(&src, w));
    let toolset: Vec<Value> = names
        .iter()
        .map(|n| serde_json::json!({ "name": n, "source": "acme@tools" }))
        .collect();
    let manifest = serde_json::json!([{ "version": "1.0.0", "toolset": toolset }]);
    publish("consumer", &|w| {
        fs::write(
            w.join(".superbash.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
    });
    gh
}

/// superbash を MCP の mode（空き port）で起動し、起動の 1 行から address を知る。
pub async fn start_server(sb: &Sandbox, toolset: impl AsRef<OsStr>, allow: Option<&str>) -> Server {
    start_server_with(sb, toolset, allow, &[]).await
}

/// `start_server` に、起動の option（例 `--sandbox`）を足す。
pub async fn start_server_with(
    sb: &Sandbox,
    toolset: impl AsRef<OsStr>,
    allow: Option<&str>,
    extra: &[&str],
) -> Server {
    start_server_inner(sb, toolset.as_ref(), allow, extra, None).await
}

/// `start_server_with` と `start_server_stderr_to` を合わせた物（起動の option を足し、stderr を file に向ける。Issue #240）。
#[allow(dead_code)]
pub async fn start_server_with_stderr_to(
    sb: &Sandbox,
    toolset: impl AsRef<OsStr>,
    extra: &[&str],
    stderr: &Path,
) -> Server {
    let file = fs::File::create(stderr).expect("stderr の file を作れない");
    start_server_inner(sb, toolset.as_ref(), None, extra, Some(file)).await
}

/// `start_server` と同じ起動で、本体の stderr だけを file に向ける（試験が本体の log を読む為。
/// 本体に口は足さない）。他の起動関数の動きは変えない。
pub async fn start_server_stderr_to(
    sb: &Sandbox,
    toolset: impl AsRef<OsStr>,
    stderr: &Path,
) -> Server {
    let file = fs::File::create(stderr).expect("stderr の file を作れない");
    start_server_inner(sb, toolset.as_ref(), None, &[], Some(file)).await
}

async fn start_server_inner(
    sb: &Sandbox,
    toolset: &OsStr,
    allow: Option<&str>,
    extra: &[&str],
    stderr: Option<fs::File>,
) -> Server {
    use tokio::io::{AsyncBufReadExt, BufReader};

    // 本体の binary は toolset を引数で受けない（契約 7 章）。fixture を使い捨ての bare repo に置き、
    // 接続 URL（`?repo=acme@consumer`）で選ぶ。取得・生成・実行は本体の経路（NpmPrepare → Runner）
    assert!(
        allow.is_none(),
        "--allow-cmd は廃止（契約 7 章）。本体の経路に command を絞る指定は無い"
    );
    let gh = publish_fixture(sb, toolset);
    let mut cmd = tokio::process::Command::new(env!("CARGO_BIN_EXE_superbash"));
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap());
    for (k, v) in sb.env() {
        cmd.env(k, v);
    }
    cmd.current_dir(&sb.root);
    // extra が --port を持つ時は、既定の port（0）を足さない（同じ option を 2 度は渡せない。#178 の固定 port の試験）
    if !extra.contains(&"--port") {
        cmd.args(["--port", "0"]);
    }
    // extra が --host を持つ時は、既定の host を足さない（同じ option を 2 度は渡せない）
    if !extra.contains(&"--host") {
        cmd.args(["--host", "127.0.0.1"]);
    }
    cmd.args(extra);
    cmd.env("GIT_CONFIG_COUNT", "1")
        .env(
            "GIT_CONFIG_KEY_0",
            format!("url.file://{}/.insteadOf", gh.display()),
        )
        .env("GIT_CONFIG_VALUE_0", "https://github.com/");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    if let Some(file) = stderr {
        cmd.stderr(Stdio::from(file));
    }
    let mut child = cmd.spawn().expect("superbash を起動できない");
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let n = tokio::time::timeout(Duration::from_secs(120), stdout.read_line(&mut line))
        .await
        .expect("起動の 1 行が 120 秒で出ない")
        .unwrap();
    assert!(n > 0, "起動の 1 行が出ずに終了した");
    let addr = line
        .trim()
        .strip_prefix("superbash: listening on http://")
        .and_then(|r| r.strip_suffix("/mcp"))
        .unwrap_or_else(|| panic!("起動の 1 行が想定と違う: {line:?}"))
        .parse()
        .unwrap();
    Server {
        child,
        _stdout: stdout,
        addr,
    }
}

type Inner = RunningService<RoleClient, ()>;

/// 起動した superbash と、それに HTTP で繋いだ MCP client。
pub struct Client {
    inner: Inner,
    server: Server,
}

impl Deref for Client {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.inner
    }
}

impl Client {
    /// client を閉じ、server を止める。
    pub async fn cancel(self) -> Result<(), String> {
        let r = self
            .inner
            .cancel()
            .await
            .map(|_| ())
            .map_err(|e| e.to_string());
        self.server.stop().await;
        r
    }
}

/// superbash を MCP の mode で起動し、Streamable HTTP の MCP client として繋ぐ（使い捨ての cache・prefix）。
pub async fn start(sb: &Sandbox, toolset: impl AsRef<OsStr>, allow: Option<&str>) -> Client {
    start_with(sb, toolset, allow, &[]).await
}

/// `start` に、起動の option を足す。
pub async fn start_with(
    sb: &Sandbox,
    toolset: impl AsRef<OsStr>,
    allow: Option<&str>,
    extra: &[&str],
) -> Client {
    let server = start_server_with(sb, toolset, allow, extra).await;
    let inner =
        ().serve(StreamableHttpClientTransport::from_uri(server.url()))
            .await
            .expect("initialize");
    Client { inner, server }
}

pub fn text(r: &CallToolResult) -> String {
    r.content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

pub async fn call(c: &Client, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new("superbash-command").with_arguments(m))
        .await
        .expect("tools/call")
}

pub async fn description(c: &Client) -> String {
    let tools = c.list_tools(None).await.expect("tools/list").tools;
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert_eq!(
        names,
        [
            "superbash-command",
            "tools_list",
            "register_tool",
            "register_submit",
            // Issue #219: 設定メニューの入口
            "open_settings"
        ]
    );
    tools[0].description.clone().unwrap().to_string()
}

pub fn is_error(r: &CallToolResult) -> bool {
    r.is_error == Some(true)
}

/// 状態を観測して待つ。`probe` が Some を返したらその値を返す。上限までに返らなければ panic。
pub async fn wait_for<T>(what: &str, limit: Duration, mut probe: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = probe() {
            return v;
        }
        assert!(
            start.elapsed() < limit,
            "{what} を {limit:?} 待ったが成らなかった"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

pub async fn wait_until(what: &str, limit: Duration, mut cond: impl FnMut() -> bool) {
    wait_for(what, limit, || cond().then_some(())).await;
}

/// process が居るか（zombie は居ない物として扱う）。
pub fn process_alive(pid: i32) -> bool {
    // SAFETY: signal 0 は存在の確認だけで、signal は送らない。
    let exists = unsafe { libc::kill(pid, 0) } == 0;
    if !exists {
        return false;
    }
    match fs::read_to_string(format!("/proc/{pid}/stat")) {
        // "pid (comm) S ..." の S が Z なら zombie
        Ok(s) => s.rsplit(')').next().and_then(|r| r.trim().chars().next()) != Some('Z'),
        Err(_) => true, // /proc が無い OS（mac）は kill の結果だけ
    }
}
