//! 試験専用の server（配布しない。npm の package に入るのは `superbash` だけ）。
//!
//! `superbash` 本体は toolset を起動の引数で受けない（docs/exec-contract.md 7 章）。接続の URL で選べるのは
//! GitHub の `owner@repo[@version]` だけなので、local の fixture を使う既存の回帰試験（MCP の道具・
//! background・sandbox・`--host` の範囲）は、この binary で起こす。
//! 親 #34 の合流で、中身を `Prepare` の試験用の実装（契約 6 章）に置き換える。
//!
//! 引数: `[--host <host>] [--port <port>] [--sandbox] [--allow-cmd <names>] <toolset>`

use std::process::ExitCode;

use superbash::cli::{AllowCmd, ToolsetInput};
use superbash::modes;
use superbash::npm::Npm;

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

    let npm = Npm::default();
    match modes::mcp(
        &npm,
        &ToolsetInput::Spec(toolset),
        &allow,
        &host,
        port,
        sandbox,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("superbash: {e:#}");
            ExitCode::FAILURE
        }
    }
}
