#!/usr/bin/env bash
# Print the CHANGELOG.md section for a version ("0.2.0"); falls back to a stub.
set -euo pipefail
ver="${1:?usage: release-notes.sh <version>}"
file="${2:-CHANGELOG.md}"
notes=$(awk -v v="$ver" '
  $0 ~ "^## \\[?" v "\\]?([ ]|$)" { on=1; next }
  on && /^## / { exit }
  on { print }
' "$file" 2>/dev/null || true)
if [[ -z "${notes//[[:space:]]/}" ]]; then
  echo "Release ${ver}. See CHANGELOG.md for details."
else
  printf '%s\n' "$notes"
fi
