//! Named constants shared across the crate and integration tests.

/// Default target name when the caller does not pass one.
pub const DEFAULT_TARGET_NAME: &str = "openbackbone";

/// Prefix written before the target name in greeting output.
pub const GREETING_PREFIX: &str = "hello, ";

/// Suffix written after the target name in greeting output.
pub const GREETING_SUFFIX: &str = "\n";

/// Error message returned when the target name is empty or whitespace.
pub const EMPTY_TARGET_ERROR: &str = "target name must not be empty";
