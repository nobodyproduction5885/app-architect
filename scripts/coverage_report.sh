#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd -- "${ROOT_DIR}"

if command -v python3 >/dev/null 2>&1; then
  PYTHON=python3
elif command -v python >/dev/null 2>&1; then
  PYTHON=python
else
  echo "Coverage BLOCKED: Python 3 is unavailable." >&2
  exit 2
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Coverage BLOCKED: cargo is unavailable." >&2
  exit 2
fi
COMMANDS="$(cargo --list)"
if ! grep -Eq '^[[:space:]]*llvm-cov([[:space:]]|$)' <<< "${COMMANDS}"; then
  echo "Coverage BLOCKED: cargo-llvm-cov is unavailable; tests are not coverage." >&2
  exit 2
fi

OUTPUT_DIR="${ROOT_DIR}/coverage"
mkdir -p -- "${OUTPUT_DIR}"
RUN_DIR="$(mktemp -d "${OUTPUT_DIR}/measurement.XXXXXXXX")"
# Only the directory exclusively allocated above is removed.
trap 'rm -rf -- "${RUN_DIR}"' EXIT
cargo llvm-cov --workspace --lcov --output-path "${RUN_DIR}/lcov.info"
"${PYTHON}" "${SCRIPT_DIR}/check_coverage.py" "${RUN_DIR}/lcov.info" > "${RUN_DIR}/summary.txt"

# Publish only the fresh, validated measurement. A failed command cannot reuse
# an earlier passing report or treat cargo test output as a percentage.
mv -- "${RUN_DIR}/lcov.info" "${OUTPUT_DIR}/lcov.info"
{
  printf '# Measured line coverage\n\n'
  cat "${RUN_DIR}/summary.txt"
  printf '\nSource: this invocation of cargo llvm-cov; not Windows/native acceptance.\n'
} > "${OUTPUT_DIR}/coverage-summary.md"
cat "${OUTPUT_DIR}/coverage-summary.md"
