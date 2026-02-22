#!/usr/bin/env bash
# crystalize_origin.sh — build hypercrystal outputs from the Origin bank.
#
# Usage:
#   ./scripts/crystalize_origin.sh [--config PATH]
#
# This script is a thin wrapper around `horizon crystalize`.
# It assumes the horizon binary is in PATH or can be built with cargo.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

CONFIG_FLAG=""
if [[ "${1:-}" == "--config" && -n "${2:-}" ]]; then
    CONFIG_FLAG="--config $2"
fi

# Try to find horizon binary
if command -v horizon &>/dev/null; then
    echo "Using installed horizon binary."
    # shellcheck disable=SC2086
    horizon crystalize $CONFIG_FLAG
else
    echo "horizon not in PATH; building from source..."
    cargo build --release -p horizon_cli
    # shellcheck disable=SC2086
    ./target/release/horizon crystalize $CONFIG_FLAG
fi
