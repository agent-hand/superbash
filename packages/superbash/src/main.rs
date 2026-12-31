use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::Parser;
use superbash::cli::{self, Cli};
use superbash::mcp::exec::{Runner, credential_root_from};
use superbash::mcp::http;
use superbash::mcp::registration_events::Events;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::npm::Npm;
use superbash::prepare::NpmPrepare;
use superbash::prepared::{Prepare, PreparedToolset};
use superbash::sandbox::{Mechanism, PathEnv, Sandbox};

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
    // 読めない `--callback-base-url` では待ち受けない（推測で補わない）
    let callback_url = cli
        .callback_base_url
        .as_deref()
        .map(http::callback_url_from_base)
        .transpose()?;
    let sandbox = if cli.sandbox {
        // HOME・TMPDIR が使えない値、または仕組みが無い時は、待ち受ける前に理由を出して終わる
        let env = PathEnv::from_process()?;
        let mech = Mechanism::detect()?;
        mech.probe()?;
        eprintln!("superbash: sandbox: {}", mech.name());
        Some((mech, env))
    } else {
        None
    };
    let npm = Npm::default();
    let runs_dir = npm.cache_dir()?.join("_superbash").join("runs");
    // 資格情報の保存の根は server だけが決める（引数は無い。npm cache の下には置かない）
    let credential_root = credential_root_from(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    );
    if credential_root.is_none() {
        eprintln!(
            "superbash: 警告: 資格情報の保存の根が決まらない（XDG_STATE_HOME・HOME が絶対 path でない）。資格情報を使う tool は拒否する"
        );
    }
    let credentials = Arc::new(superbash::credential::CredentialManager::new(
        credential_root.clone(),
    ));
    // 準備は接続 URL の repo ごと（#36）。Runner は準備済みの toolset ごとに 1 つ（#35・#38）
    let prepare: Arc<dyn Prepare> = Arc::new(NpmPrepare::new(npm));
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        // 資格情報は server の共通の保存が持つ。保存の根は tool の process へ渡さない（Issue #96）
        let runner = Runner::new(p.clone(), runs_dir.clone())
            .with_credentials(credentials.clone(), credential_root.clone());
        // `--sandbox` の方針は準備済みの toolset ごとに作る（書ける場所が実行 dir ごとに違う）
        let Some((mech, env)) = &sandbox else {
            return Ok(runner);
        };
        let sb = Sandbox::new(
            mech.clone(),
            env.clone(),
            &p.package_root,
            &runs_dir,
            &p.config.tools,
        );
        for (tool, path) in sb.missing_write_paths() {
            eprintln!(
                "superbash: sandbox: 警告: tools.{tool}.sandbox.write の {} が無い（この path には書き込めない）",
                path.display()
            );
        }
        Ok(runner.with_sandbox(sb))
    });
    let server = ConnectionServer::new(prepare, factory);
    // 明示の基点が在る時は、全部の登録でその URL を使う。無い時は `serve_connections` が直接 HTTP の扱いにする
    let server = match callback_url {
        Some(url) => server.with_events(Events::new(Some(url))),
        None => server,
    };
    let rt = tokio::runtime::Runtime::new().context("tokio を起動できない")?;
    rt.block_on(http::serve_connections(server, &cli.host, cli.port))
}
