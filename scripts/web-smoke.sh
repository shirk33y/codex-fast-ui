#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

default_addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
default_port="${CODEX_FAST_UI_PORT:-10000}"
url="${CODEX_FAST_UI_URL:-http://${default_addr}:${default_port}/}"
log_file=".tmp/web-smoke.log"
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

if ! curl -fsS "$url" >/dev/null 2>&1; then
  scripts/dev.sh web >"$log_file" 2>&1 &
  server_pid="$!"
  started_server=1
fi

for _ in {1..180}; do
  page="$(curl -fsS "$url" 2>/dev/null || true)"
  if rg -q "Codex Fast UI" <<<"$page"; then
    if scripts/app-server.sh health >/dev/null 2>&1; then
      node scripts/browser-smoke.mjs
      printf 'web smoke ok: %s\n' "$url"
      exit 0
    fi
  fi
  if [[ "$started_server" -eq 1 ]] && ! kill -0 "$server_pid" 2>/dev/null; then
    cat "$log_file" >&2
    exit 1
  fi
  sleep 1
done

cat "$log_file" >&2
exit 1
