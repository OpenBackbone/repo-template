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
  [ -f "$file" ] || continue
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
rm -f "$0"
rmdir scripts 2>/dev/null || true
echo "Initialized ${repo_name} (crate ${crate_name})."
