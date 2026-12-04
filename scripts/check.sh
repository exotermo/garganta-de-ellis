#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/cargo.sh fmt --all -- --check
bash scripts/cargo.sh clippy --locked "$@" --workspace --all-targets -- -D warnings
bash scripts/cargo.sh test --locked "$@" --workspace
