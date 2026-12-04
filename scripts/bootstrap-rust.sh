#!/usr/bin/env bash
# Toolchain oficial local ao projeto, sem modificar o perfil do usuário.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
  printf 'Este bootstrap local atende Linux x86_64. Outros sistemas: https://rust-lang.org/tools/install/\n' >&2
  exit 1
fi
export RUSTUP_HOME="$PWD/.tools/rustup"
export CARGO_HOME="$PWD/.tools/cargo"
if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
  installer_dir=$(mktemp -d)
  trap 'rm -f "$installer_dir/rustup-init"; rmdir "$installer_dir"' EXIT
  curl --proto '=https' --tlsv1.2 --fail --location https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init --output "$installer_dir/rustup-init"
  chmod +x "$installer_dir/rustup-init"
  "$installer_dir/rustup-init" -y --no-modify-path --profile minimal --default-toolchain none
fi
if [[ -f rust-toolchain.toml ]]; then
  "$CARGO_HOME/bin/rustup" show active-toolchain
else
  "$CARGO_HOME/bin/rustup" toolchain install stable --profile minimal --component rustfmt,clippy
fi
printf '\nToolchain local preparada. Use bash scripts/cargo.sh e bash scripts/run.sh.\n'
