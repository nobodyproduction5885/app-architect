#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd -- "${ROOT_DIR}"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Quality gate BLOCKED: cargo is unavailable." >&2
  exit 2
fi
if ! cargo audit --version >/dev/null 2>&1; then
  echo "Quality gate BLOCKED: cargo-audit is unavailable." >&2
  exit 2
fi

# A called script's nonzero status is never converted to a successful skip.
bash "${SCRIPT_DIR}/dev_check.sh"
cargo audit
bash "${SCRIPT_DIR}/coverage_report.sh"
echo "Quality gate passed: formatting, Clippy, tests, audit and measured coverage."
