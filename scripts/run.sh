#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-desktop}
if [[ $# -gt 0 ]]; then shift; fi
case "$mode" in
  desktop) exec bash scripts/cargo.sh run --locked --release -p portal-desktop -- "$@" ;;
  check|plan|conditions|aim|spacetime|simulate|render|replay|predict|benchmark|calibrate|calibration-demo|fluid-demo)
    exec bash scripts/cargo.sh run --locked --release -p portal-cli -- "$mode" "$@" ;;
  *) printf 'Uso: bash scripts/run.sh [desktop|check|plan|conditions|aim|spacetime|simulate|render|replay|predict|benchmark|calibrate|calibration-demo|fluid-demo] [opções]\n' >&2; exit 2 ;;
esac
