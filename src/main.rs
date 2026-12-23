use std::process::ExitCode;

use clap::Parser;
use superbash::cli::{Cli, Mode};
use superbash::modes;
use superbash::npm::Npm;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let npm = Npm::default();
    let allow = cli.allow();
    let input = cli.input();
    let result = match cli.mode() {
        Mode::Mcp => modes::mcp(&npm, &input, &allow, &cli.host, cli.port, cli.sandbox),
        Mode::Install => modes::install(&npm, &input, &allow),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("superbash: {e:#}");
            ExitCode::FAILURE
        }
    }
}
