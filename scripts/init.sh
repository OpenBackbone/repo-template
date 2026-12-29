#!/usr/bin/env bash
set -euo pipefail

# Rename placeholder package/crate names after creating a repo from this template.
# Usage: ./scripts/init.sh <kebab-case-repo-name>

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <kebab-case-repo-name>" >&2
  exit 2
fi

repo_name="$1"
if [[ ! "$repo_name" =~ ^[a-z][a-z0-9-]*$ ]]; then
  echo "error: repo name must be lowercase ASCII kebab-case (got '$repo_name')" >&2
  exit 2
fi

crate_name="${repo_name//-/_}"

# Reject Rust strict and reserved keywords so `use <crate_name>::...` compiles.
case "$crate_name" in
  as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|gen|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|static|struct|super|trait|true|type|unsafe|use|where|while|abstract|become|box|do|final|macro|override|priv|try|typeof|unsized|virtual|yield)
    echo "error: '${crate_name}' is a Rust keyword and cannot be used as a crate name" >&2
    exit 2
    ;;
esac

script_path="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

if [ ! -f Cargo.toml ] || ! grep -q '^name = "repo-template"$' Cargo.toml; then
  echo "error: ${repo_root}/Cargo.toml does not look like an uninitialized repo-template" >&2
  exit 1
fi

files=(
  Cargo.toml
  README.md
  AGENTS.md
  src/main.rs
  tests/it/cli.rs
  templates/Dockerfile.example
  templates/publish-container.yml.example
)

for file in "${files[@]}"; do
  if [ ! -f "$file" ]; then
    echo "error: expected template file missing: ${file}" >&2
    exit 1
  fi
done

for file in "${files[@]}"; do
  REPO_NAME="$repo_name" CRATE_NAME="$crate_name" python3 - "$file" <<'EOF'
import os, pathlib, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace("repo-template", os.environ["REPO_NAME"])
text = text.replace("repo_template", os.environ["CRATE_NAME"])
path.write_text(text, encoding="utf-8")
EOF
done

cargo generate-lockfile
cargo test --locked
rm -f "$script_path"
rmdir "$repo_root/scripts" 2>/dev/null || true
echo "Initialized ${repo_name} (crate ${crate_name})."
