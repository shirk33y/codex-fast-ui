#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

default_addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
default_port="${CODEX_FAST_UI_PORT:-10000}"
url="${CODEX_FAST_UI_URL:-http://${default_addr}:${default_port}/}"
log_file=".tmp/web-layout-smoke.log"
started_server=0
server_pid=""

cleanup() {
  if [[ "$started_server" -eq 1 && -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
}

trap cleanup EXIT INT TERM

mkdir -p .tmp

if curl -fsS "$url" >/dev/null 2>&1; then
  node scripts/browser-layout-smoke.mjs
  exit 0
fi

scripts/dev.sh web >"$log_file" 2>&1 &
server_pid="$!"
started_server=1

for _ in {1..180}; do
  if curl -fsS "$url" >/dev/null 2>&1; then
    node scripts/browser-layout-smoke.mjs
    exit 0
  fi
  if ! kill -0 "$server_pid" 2>/dev/null; then
    cat "$log_file" >&2
    exit 1
  fi
  sleep 1
done

cat "$log_file" >&2
exit 1
