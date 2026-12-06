#!/usr/bin/env bash
# scripts/lat-check.sh — the lat.md knowledge-graph gate.
#
# What it runs: `lat check` over lat.md/ — wiki links, @lat: code references,
# directory index files, section leading paragraphs, and Mermaid diagram readability.
#
# Why the wrapper exists:
#
#   1. `lat check` validates Mermaid diagrams in a separate runtime that calls
#      `worker_threads.markAsUncloneable` — a Node >= 22.10 API. On an older
#      Node the runtime throws
#      `TypeError: Ld.util.markAsUncloneable is not a function`
#      and the whole check dies BEFORE it prints a single diagnostic, so a real
#      graph with broken links looks like "no output". This script picks a Node
#      that satisfies the API; if none is available it runs the sub-commands
#      that do not need the diagram runtime and says so.
#
# Usage:
#   scripts/lat-check.sh              # the gate; exit 1 on any error
#   scripts/lat-check.sh --report     # print the report, always exit 0
#
# Requires:
#   - Node >= 22.10 for the diagram runtime
#   - the repo's lat.md devDependency (npm install), or a `lat` on PATH

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

if [ "${SKIP_LAT_CHECK:-0}" = "1" ]; then
  echo "SKIP_LAT_CHECK=1 — the lat.md graph gate is skipped."
  exit 0
fi

REPORT_ONLY=0
case "${1:-}" in
  --report) REPORT_ONLY=1 ;;
  -h|--help) sed -n '2,26p' "${BASH_SOURCE[0]}"; exit 0 ;;
esac

# ---------- resolve the lat binary ----------
LAT_BIN=""
if [ -x "node_modules/.bin/lat" ]; then
  LAT_BIN="node_modules/.bin/lat"
elif command -v lat >/dev/null 2>&1; then
  LAT_BIN="$(command -v lat)"
else
  echo "error: lat CLI not found." >&2
  echo "  run 'npm install' (lat.md is a devDependency), or install the CLI." >&2
  exit 1
fi

# ---------- resolve a Node that can run the diagram runtime ----------
node_supports_mermaid() {
  local bin="$1"
  [ -x "$bin" ] || return 1
  "$bin" -e "process.exit(typeof require('node:worker_threads').markAsUncloneable === 'function' ? 0 : 1)" >/dev/null 2>&1
}

pick_node() {
  local candidate
  candidate="$(command -v node 2>/dev/null || true)"
  if [ -n "$candidate" ] && node_supports_mermaid "$candidate"; then
    echo "$candidate"
    return 0
  fi
  for candidate in \
    "$HOME"/.nvm/versions/node/*/bin/node \
    "$HOME"/.local/share/fnm/node-versions/*/installation/bin/node \
    "$HOME"/.asdf/installs/nodejs/*/bin/node \
    /usr/local/bin/node \
    /usr/bin/node; do
    [ -x "$candidate" ] || continue
    if node_supports_mermaid "$candidate"; then
      echo "$candidate"
      return 0
    fi
  done
  return 1
}

NODE_BIN="$(pick_node || true)"

# ---------- run ----------
EXIT_CODE=0
LOG_FILE="$(mktemp "${TMPDIR:-/tmp}/lat-check.XXXXXX")"
trap 'rm -f "$LOG_FILE"' EXIT

if [ -n "$NODE_BIN" ]; then
  echo "==> lat check (node $("$NODE_BIN" --version))"
  PATH="$(dirname "$NODE_BIN"):$PATH" "$LAT_BIN" check 2>&1 | tee "$LOG_FILE"
  EXIT_CODE=${PIPESTATUS[0]}
else
  echo "warning: no Node >= 22.10 found — the Mermaid runtime needs" >&2
  echo "         worker_threads.markAsUncloneable. Running every sub-command" >&2
  echo "         except 'diagrams'." >&2
  echo ""
  echo "==> lat check (diagrams skipped)"
  : > "$LOG_FILE"
  for sub in md links code-refs index sections; do
    "$LAT_BIN" check "$sub" 2>&1 | tee -a "$LOG_FILE"
    rc=${PIPESTATUS[0]}
    if [ $rc -ne 0 ]; then
      EXIT_CODE=$rc
    fi
  done
fi

if [ "$REPORT_ONLY" = 1 ]; then
  exit 0
fi

if [ "$EXIT_CODE" -ne 0 ]; then
  echo ""
  echo "==> FAIL"
  exit 1
fi

echo ""
echo "==> OK"
