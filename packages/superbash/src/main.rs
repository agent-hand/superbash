use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use superbash::cli::{self, Cli};
use superbash::mcp::exec::Runner;
use superbash::mcp::http;
use superbash::mcp::server::SuperbashServer;
use superbash::npm::Npm;
use superbash::sandbox::{Mechanism, PathEnv};

fn main() -> ExitCode {
    // 廃止した引数は、clap の「知らない引数」ではなく、名前を挙げて拒む（使い方の誤り = 2）
    if let Some(msg) = cli::removed_argument(std::env::args_os().skip(1)) {
        eprintln!("superbash: {msg}");
        return ExitCode::from(2);
    }
    let cli = Cli::parse();
    match serve(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("superbash: {e:#}");
            ExitCode::FAILURE
        }
    }
}

/// toolset の指定無しで待ち受ける（docs/exec-contract.md 6・7 章）。
/// 接続ごとの toolset の準備と振り分けは、ここには書かない（#38 の接続と、親の合流の接合が入れる）。
fn serve(cli: &Cli) -> Result<()> {
    if cli.sandbox {
        // HOME・TMPDIR が使えない値、または仕組みが無い時は、待ち受ける前に理由を出して終わる
        PathEnv::from_process()?;
        let mech = Mechanism::detect()?;
        mech.probe()?;
        eprintln!("superbash: sandbox: {}", mech.name());
    }
    let npm = Npm::default();
    let runs_dir = npm.cache_dir()?.join("_superbash").join("runs");
    let runner = Runner::new(npm, PathBuf::new(), runs_dir);
    let server = SuperbashServer::new(Vec::new(), runner);
    let rt = tokio::runtime::Runtime::new().context("tokio を起動できない")?;
    rt.block_on(http::serve(server, &cli.host, cli.port))
}
