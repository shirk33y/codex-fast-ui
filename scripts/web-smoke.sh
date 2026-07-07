#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

default_addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
default_port="${CODEX_FAST_UI_TEST_PORT:-10110}"
url="${CODEX_FAST_UI_URL:-http://${default_addr}:${default_port}/}"
log_file=".tmp/web-smoke.log"
dx_session_cache=".tmp/web-smoke-dx-session-cache"
dx_target_dir=".tmp/dx-targets/web-smoke"
started_server=0
server_pid=""
started_app_server=0

cleanup() {
  if [[ "$started_server" -eq 1 && -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
    kill -- "-$server_pid" 2>/dev/null || kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  if [[ "$started_app_server" -eq 1 ]]; then
    scripts/app-server.sh stop >/dev/null 2>&1 || true
  fi
}

trap cleanup EXIT INT TERM

mkdir -p .tmp
export CODEX_FAST_UI_TEST_PORT="$default_port"

if ! curl -fsS "$url" >/dev/null 2>&1; then
  if ! scripts/app-server.sh health >/dev/null 2>&1; then
    scripts/app-server.sh start
    started_app_server=1
  fi
  rm -rf "$dx_session_cache" "$dx_target_dir"
  mkdir -p "$dx_target_dir"
  CODEX_FAST_UI_PORT="$default_port" \
    CARGO_TARGET_DIR="$dx_target_dir" \
    CARGO_BUILD_TARGET_DIR="$dx_target_dir" \
    setsid dx serve \
      --web \
      --port "$default_port" \
      --addr "$default_addr" \
      --open false \
      --hot-reload false \
      --hot-patch false \
      --interactive false \
      --fullstack true \
      --force-sequential true \
      --watch true \
      --session-cache-dir "$dx_session_cache" \
      --no-default-features >"$log_file" 2>&1 &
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
