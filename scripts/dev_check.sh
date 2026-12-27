#!/usr/bin/env bash
set -euo pipefail

# Run code format check, clippy linting, and unit tests sequentially.
# Usage: ./scripts/dev_check.sh

cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
