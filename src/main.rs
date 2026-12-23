use std::process::ExitCode;

use clap::Parser;
use superbash::cli::{Cli, Mode, ToolsetInput};
use superbash::modes;
use superbash::npm::Npm;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let npm = Npm::default();
    let allow = cli.allow();
    let result = match cli.input() {
        ToolsetInput::Spec(spec) => match cli.mode() {
            Mode::Mcp => modes::mcp(&npm, &spec, &allow, &cli.host, cli.port, cli.sandbox),
            Mode::Install => modes::install(&npm, &spec, &allow),
        },
        // 仮の枝（2.2 の接合で親が差し替える）
        ToolsetInput::File { .. } => Err(anyhow::anyhow!("--toolset-file は未接合")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("superbash: {e:#}");
            ExitCode::FAILURE
        }
    }
}
