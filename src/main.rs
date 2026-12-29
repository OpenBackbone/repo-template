//! Binary entry point for `repo-template`.

use std::io;
use std::process::ExitCode;

use clap::Parser;
use repo_template::{CliArguments, run_cli};

fn main() -> ExitCode {
    let arguments = CliArguments::parse();
    let mut stdout = io::stdout().lock();
    if let Err(error) = run_cli(&arguments, &mut stdout) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
