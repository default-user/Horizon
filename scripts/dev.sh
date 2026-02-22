#!/usr/bin/env bash
# dev.sh — development helper for the Horizon Runtime
#
# Usage:
#   ./scripts/dev.sh build    # cargo build --workspace
#   ./scripts/dev.sh test     # cargo test --workspace
#   ./scripts/dev.sh lint     # cargo fmt --check + clippy -D warnings
#   ./scripts/dev.sh fmt      # cargo fmt --all
#   ./scripts/dev.sh check    # all of the above

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

cmd="${1:-check}"

run_build() {
    echo "==> cargo build --workspace"
    cargo build --workspace
}

run_test() {
    echo "==> cargo test --workspace"
    cargo test --workspace
}

run_lint() {
    echo "==> cargo fmt --check"
    cargo fmt --check
    echo "==> cargo clippy --all-targets -- -D warnings"
    cargo clippy --all-targets -- -D warnings
}

run_fmt() {
    echo "==> cargo fmt --all"
    cargo fmt --all
}

case "$cmd" in
    build)  run_build ;;
    test)   run_test ;;
    lint)   run_lint ;;
    fmt)    run_fmt ;;
    check)
        run_lint
        run_build
        run_test
        echo ""
        echo "All checks passed."
        ;;
    *)
        echo "Usage: $0 {build|test|lint|fmt|check}"
        exit 1
        ;;
esac
