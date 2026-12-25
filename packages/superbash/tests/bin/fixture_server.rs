//! 試験専用の server（配布しない。npm の package に入るのは `superbash` だけ）。
//!
//! `superbash` 本体は toolset を起動の引数で受けない（docs/exec-contract.md 7 章）。接続の URL で選べるのは
//! GitHub の `owner@repo[@version]` だけなので、local の fixture を使う回帰試験（MCP の道具・
//! background・sandbox・`--host` の範囲）は、この binary で起こす。
//! 供給側の定義（`.manifest/toolconfig.json`）を読み、共通の取得・生成・実行だけを使う。
//!
//! 引数: `[--host <host>] [--port <port>] [--sandbox] [--allow-cmd <names>] <toolset>`

use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::fetch::fetch_toolset;
use superbash::generate::{GenerateInput, Generated, generate};
use superbash::mcp::exec::Runner;
use superbash::mcp::http;
use superbash::mcp::server::SuperbashServer;
use superbash::npm::Npm;
use superbash::prepared::PreparedToolset;
use superbash::sandbox::{Mechanism, PathEnv, Sandbox};

fn main() -> ExitCode {
    let mut host = String::from("127.0.0.1");
    let mut port: u16 = 0;
    let mut sandbox = false;
    let mut allow = AllowCmd::All;
    let mut toolset: Option<String> = None;

    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--host" => host = it.next().expect("--host の値が無い"),
            "--port" => {
                port = it
                    .next()
                    .expect("--port の値が無い")
                    .parse()
                    .expect("--port が数でない");
            }
            "--sandbox" => sandbox = true,
            "--allow-cmd" => {
                let v = it.next().expect("--allow-cmd の値が無い");
                allow = AllowCmd::parse(Some(&v));
            }
            _ => toolset = Some(a),
        }
    }
    let Some(toolset) = toolset else {
        eprintln!("fixture-server: toolset が無い");
        return ExitCode::from(2);
    };

    match serve(&Npm::default(), &toolset, &allow, &host, port, sandbox) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("superbash: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn serve(
    npm: &Npm,
    toolset: &str,
    allow: &AllowCmd,
    host: &str,
    port: u16,
    sandbox: bool,
) -> Result<()> {
    // HOME・TMPDIR が使えない値、または仕組みが無い時は、待ち受ける前に理由を出して終わる
    let mech = if sandbox {
        let env = PathEnv::from_process()?;
        let m = Mechanism::detect()?;
        m.probe()?;
        eprintln!("superbash: sandbox: {}", m.name());
        Some((m, env))
    } else {
        None
    };
    let root = npm.cache_dir()?.join("_superbash");
    let generated = build(npm, toolset, allow, &root)?;
    let config = ToolConfig::load(&generated.package_dir)?;
    let commands = allow.select(&config.commands);
    let runs_dir = root.join("runs");
    let mut policy = None;
    if let Some((mech, env)) = mech {
        let sb = Sandbox::new(mech, env, &generated.package_dir, &runs_dir, &config.tools);
        for (tool, p) in sb.missing_write_paths() {
            eprintln!(
                "superbash: sandbox: 警告: tools.{tool}.sandbox.write の {} が無い（この path には書き込めない）",
                p.display()
            );
        }
        policy = Some(sb);
    }
    let prepared = Arc::new(prepared(&generated.package_dir, config)?);
    let runner = Runner::new(prepared, runs_dir);
    let runner = match policy {
        Some(sb) => runner.with_sandbox(sb),
        None => runner,
    };
    let server = SuperbashServer::new(commands, runner);
    let rt = tokio::runtime::Runtime::new().context("tokio を起動できない")?;
    rt.block_on(http::serve(server, host, port))
}

/// 取得 → 供給側の定義の読み込み → package の生成。作業 dir は成否に関わらず消す。
fn build(npm: &Npm, toolset: &str, allow: &AllowCmd, root: &Path) -> Result<Generated> {
    fs::create_dir_all(root)?;
    let work = root.join(format!(".fetch-{}", std::process::id()));
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    fs::create_dir_all(&work)?;
    let result = (|| {
        let fetched = fetch_toolset(npm, toolset, &work)?;
        let config = ToolConfig::load(&fetched.dir)?;
        for name in allow.unknown_names(&config.commands) {
            eprintln!("superbash: 警告: --allow-cmd の {name:?} は toolset に無い");
        }
        generate(
            npm,
            &GenerateInput {
                toolset_dir: &fetched.dir,
                name: &fetched.name,
                version: &fetched.version,
                config: &config,
                allow,
                with_wrapper: true,
                root,
                tool_dirs: &Default::default(),
                toolconfig: None,
                selected: None,
            },
        )
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

/// 生成した package の dir から `PreparedToolset` を組む。依存の導入はしない。
/// node が PATH に無い時は誤りで返す（npx・npm へは落とさない）。
fn prepared(package_dir: &Path, config: ToolConfig) -> Result<PreparedToolset> {
    let package_root = std::path::absolute(package_dir)
        .with_context(|| format!("{} を絶対 path にできない", package_dir.display()))?;
    let path = std::env::var_os("PATH").context("PATH が無い（node を探せない）")?;
    let node = std::env::split_paths(&path)
        .filter(|d| d.is_absolute())
        .map(|d| d.join("node"))
        .find(|p| p.is_file())
        .context("node が PATH に無い")?;
    Ok(PreparedToolset {
        key: package_root.to_string_lossy().into_owned(),
        wrapper: package_root.join("wrapper/run.js"),
        package_root,
        node,
        config,
    })
}
