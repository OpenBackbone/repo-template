//! Template library for `OpenBackbone` Rust projects.

pub mod constant;

use std::io::Write;

use clap::Parser;

use crate::constant::{DEFAULT_TARGET_NAME, EMPTY_TARGET_ERROR, GREETING_PREFIX, GREETING_SUFFIX};

/// Command-line arguments accepted by the binary.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct CliArguments {
    /// Target name to greet.
    #[arg(long, default_value = DEFAULT_TARGET_NAME)]
    pub target: String,
}

/// Builds a greeting line for the given non-empty target name.
///
/// # Errors
///
/// Returns an error if `target` is empty after trimming whitespace.
pub fn build_greeting(target: &str) -> Result<String, String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(EMPTY_TARGET_ERROR.to_owned());
    }
    Ok(format!("{GREETING_PREFIX}{trimmed}{GREETING_SUFFIX}"))
}

/// Runs the CLI command and writes output into `writer`.
///
/// # Errors
///
/// Returns an error if the target is invalid or writing to `writer` fails.
pub fn run_cli(arguments: &CliArguments, writer: &mut dyn Write) -> Result<(), String> {
    let output = build_greeting(&arguments.target)?;
    writer
        .write_all(output.as_bytes())
        .map_err(|error| error.to_string())
}
