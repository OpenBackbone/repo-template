//! Integration tests covering the public library API.

use repo_template::constant::{EMPTY_TARGET_ERROR, GREETING_PREFIX, GREETING_SUFFIX};
use repo_template::{CliArguments, build_greeting, run_cli};

use crate::common::constant::{SAMPLE_TARGET_FIXTURE, WHITESPACE_TARGET};
use crate::common::read_test_fixture;

#[test]
fn build_greeting_uses_fixture_target() {
    let target = read_test_fixture(SAMPLE_TARGET_FIXTURE);
    let trimmed = target.trim();
    let expected = format!("{GREETING_PREFIX}{trimmed}{GREETING_SUFFIX}");

    let greeting = build_greeting(&target).expect("fixture target should succeed");
    assert_eq!(greeting, expected);
}

#[test]
fn build_greeting_rejects_blank_target() {
    let error = build_greeting(WHITESPACE_TARGET).expect_err("blank target should fail");
    assert_eq!(error, EMPTY_TARGET_ERROR);
}

#[test]
fn run_cli_writes_greeting_to_writer() {
    let target = read_test_fixture(SAMPLE_TARGET_FIXTURE);
    let trimmed = target.trim();
    let expected = format!("{GREETING_PREFIX}{trimmed}{GREETING_SUFFIX}");
    let arguments = CliArguments {
        target: trimmed.to_owned(),
    };
    let mut buffer = Vec::new();

    run_cli(&arguments, &mut buffer).expect("run_cli should succeed");
    let written = String::from_utf8(buffer).expect("output should be UTF-8");
    assert_eq!(written, expected);
}
