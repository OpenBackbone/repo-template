//! Shared helpers for integration tests.

pub mod constant;

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::common::constant::{CARGO_MANIFEST_DIR_ENV, TEST_DATA_DIRECTORY};

/// Reads a fixture file relative to `tests/data/`.
pub fn read_test_fixture(relative_path: &str) -> String {
    let manifest_dir =
        PathBuf::from(env::var(CARGO_MANIFEST_DIR_ENV).expect("CARGO_MANIFEST_DIR should be set"));
    let fixture_path = manifest_dir.join(TEST_DATA_DIRECTORY).join(relative_path);
    fs::read_to_string(&fixture_path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", fixture_path.display()))
}
