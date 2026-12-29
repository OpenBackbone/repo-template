//! Named constants used only by integration tests.

/// Cargo environment variable pointing at the crate manifest directory.
pub const CARGO_MANIFEST_DIR_ENV: &str = "CARGO_MANIFEST_DIR";

/// Directory containing synthetic test fixtures.
pub const TEST_DATA_DIRECTORY: &str = "tests/data";

/// Fixture holding a synthetic target name.
pub const SAMPLE_TARGET_FIXTURE: &str = "sample_target.txt";

/// Whitespace-only input used to test empty-target rejection.
pub const WHITESPACE_TARGET: &str = "   ";
