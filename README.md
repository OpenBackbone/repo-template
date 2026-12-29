# repo-template

Starter repository for new [OpenBackbone](https://github.com/OpenBackbone) Rust
projects.

## What is included

- Pinned Rust toolchain (`rust-toolchain.toml`), strict lints
  (`unsafe_code = "forbid"`, `missing_docs = "warn"`), and `deny.toml`.
- Library-first layout (`src/lib.rs`, `src/constant.rs`, thin `src/main.rs`)
  with integration tests only under `tests/it/` and fixtures under `tests/data/`.
- Thin GitHub Actions callers to `OpenBackbone/.github` (`rust-ci.yml`,
  `advisories.yml`), plus optional container templates under `templates/`.

## Create a new repository

```sh
gh repo create OpenBackbone/<name> --template OpenBackbone/repo-template --public --clone
cd <name>
./scripts/init.sh <name>
```

For container services, move `templates/Dockerfile.example` to `Dockerfile`,
`templates/publish-container.yml.example` to
`.github/workflows/publish-container.yml`, and run
`mkdir -p scripts && mv templates/container-smoke.sh.example scripts/container-smoke.sh`.
