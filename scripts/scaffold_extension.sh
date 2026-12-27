#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <extension-name>" >&2
  exit 1
fi

SCRIPT_DIR="$(cd -- "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
MODULE_NAME="$1"
TARGET_FILE="${ROOT_DIR}/src/extensions/${MODULE_NAME}.rs"
TEMPLATE_FILE="${ROOT_DIR}/templates/extension.rs"

if [[ ! -f "${TEMPLATE_FILE}" ]]; then
  echo "Template file not found at ${TEMPLATE_FILE}" >&2
  exit 1
fi

if [[ -e "${TARGET_FILE}" ]]; then
  echo "Target ${TARGET_FILE} already exists" >&2
  exit 1
fi

STRUCT_NAME=$(python <<'PY'
import re, sys
name = sys.argv[1]
parts = re.split(r"[-_]+", name)
print("".join(p.capitalize() for p in parts if p))
PY
"${MODULE_NAME}")

mkdir -p "$(dirname "${TARGET_FILE}")"
sed -e "s/__MODULE_NAME__/${MODULE_NAME}/g" \
    -e "s/__STRUCT_NAME__/${STRUCT_NAME}/g" \
    "${TEMPLATE_FILE}" > "${TARGET_FILE}"

if ! grep -q "pub mod ${MODULE_NAME};" "${ROOT_DIR}/src/extensions/mod.rs"; then
  perl -0pi -e "s/(pub mod sustainability_alert;\n)/\\1pub mod ${MODULE_NAME};\n/" "${ROOT_DIR}/src/extensions/mod.rs"
fi

echo "Created ${TARGET_FILE}"
echo "Remember to register ${STRUCT_NAME} in your runtime."
