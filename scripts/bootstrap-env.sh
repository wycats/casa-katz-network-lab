#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/.env"

# Resolve NETWORK_LAB_DATA_DIR from env or an existing local .env if present.
DATA_DIR="${NETWORK_LAB_DATA_DIR:-}"
if [[ -z "$DATA_DIR" && -f "$OUT" ]]; then
  DATA_DIR="$(grep -E '^NETWORK_LAB_DATA_DIR=' "$OUT" | tail -n 1 | cut -d= -f2- || true)"
fi

if [[ -n "$DATA_DIR" && -f "$DATA_DIR/.env.tpl" ]]; then
  TPL="$DATA_DIR/.env.tpl"
else
  TPL="$ROOT/.env.tpl"
fi

if ! command -v op >/dev/null 2>&1; then
  echo "error: 1Password CLI ('op') not found on PATH" >&2
  exit 1
fi

if [[ ! -f "$TPL" ]]; then
  echo "error: template not found at $TPL" >&2
  exit 1
fi

# Single `op inject` call -> at most one Touch ID prompt (or zero with OP_SERVICE_ACCOUNT_TOKEN).
op inject -i "$TPL" -o "$OUT" --file-mode 0600 --force
chmod 600 "$OUT"

echo "Wrote $OUT (mode 0600) from $TPL"

missing=0
for var in OMADA_URL OMADA_OPENAPI_CLIENT_ID OMADA_OPENAPI_CLIENT_SECRET OMADA_SITE; do
  if ! grep -Eq "^${var}=.+" "$OUT"; then
    echo "warning: ${var} is missing or empty in $OUT" >&2
    missing=1
  fi
done

if [[ "$missing" -ne 0 ]]; then
  exit 1
fi
