# Agent instructions for repo-template

## Layout

- One crate. `src/main.rs` only parses arguments and calls `repo_template::run_cli`;
  all logic lives in library modules.
- Constants: `src/constant.rs` (public module). Test-only values:
  `tests/it/common/constant.rs`.
- Tests: one binary, `tests/it/main.rs`, with one file per area under `tests/it/`.
  `src/` holds no `#[cfg(test)]` or `#[test]`; CI enforces this.

## Test data

- `tests/data/`: fixtures and golden files.
- Fixtures are synthetic: no real hosts, domains, names, or secrets.
