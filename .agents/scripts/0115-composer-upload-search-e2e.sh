#!/usr/bin/env bash
# DESCRIPTION: Start test UI/fake app-server and run composer upload/search browser e2e.
# USAGE: .agents/scripts/0115-composer-upload-search-e2e.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

app_server_port="${CODEX_FAST_UI_COMPOSER_E2E_APP_SERVER_PORT:-}"
ui_port="${CODEX_FAST_UI_COMPOSER_E2E_UI_PORT:-}"
artifact_dir=".agents/artifacts/0115-composer-upload-search-e2e"
fake_log="$artifact_dir/fake-app-server.log"
ui_log="$artifact_dir/dx-serve.log"
dx_session_cache="$artifact_dir/dx-session-cache"
dx_target_dir="target/dx-test/composer-upload-search-e2e"

fake_pid=0
ui_pid=0

cleanup() {
  if [[ "$ui_pid" -ne 0 ]] && kill -0 "$ui_pid" 2>/dev/null; then
    kill -- "-$ui_pid" 2>/dev/null || kill "$ui_pid" 2>/dev/null || true
    wait "$ui_pid" 2>/dev/null || true
  fi
  if [[ "$fake_pid" -ne 0 ]] && kill -0 "$fake_pid" 2>/dev/null; then
    kill "$fake_pid" 2>/dev/null || true
    wait "$fake_pid" 2>/dev/null || true
  fi
}

port_listeners() {
  local port="$1"
  ss -ltnp "sport = :$port" 2>/dev/null |
    sed -n 's/.*pid=\([0-9]\+\).*/\1/p' |
    sort -u
}

is_port_free() {
  [[ -z "$(port_listeners "$1")" ]]
}

pick_free_port() {
  local port="$1"
  local used_port="${2:-}"
  while ((port < 65535)); do
    if [[ "$port" != "$used_port" ]] && is_port_free "$port"; then
      printf '%s\n' "$port"
      return 0
    fi
    port="$((port + 1))"
  done
  printf 'no free port found starting at %s\n' "$1" >&2
  exit 75
}

require_port_free() {
  local port="$1"
  local listeners
  listeners="$(port_listeners "$port" | tr '\n' ' ')"
  if [[ -n "$listeners" ]]; then
    printf 'port %s is already in use by pid(s): %s\n' "$port" "$listeners" >&2
    exit 75
  fi
}

wait_for_http() {
  local url="$1"
  local pid="$2"
  local log_path="$3"
  local deadline=$((SECONDS + 90))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if ! kill -0 "$pid" 2>/dev/null; then
      printf 'server exited before %s became ready\n' "$url" >&2
      tail -n 160 "$log_path" >&2
      return 1
    fi
    if rg -q "Build failed|could not compile|error\\[[A-Z0-9]+\\]" "$log_path"; then
      printf 'server build failed before %s became ready\n' "$url" >&2
      tail -n 160 "$log_path" >&2
      return 1
    fi
    if ((SECONDS >= deadline)); then
      printf 'timed out waiting for %s\n' "$url" >&2
      tail -n 160 "$log_path" >&2
      return 1
    fi
    sleep 1
  done
}

trap cleanup EXIT

mkdir -p "$artifact_dir"
: >"$fake_log"
: >"$ui_log"

if [[ -z "$ui_port" ]]; then
  ui_port="$(pick_free_port 10110)"
else
  require_port_free "$ui_port"
fi
if [[ -z "$app_server_port" ]]; then
  app_server_port="$(pick_free_port 10111 "$ui_port")"
else
  require_port_free "$app_server_port"
fi
rm -rf "$dx_session_cache" "$dx_target_dir"
mkdir -p "$dx_target_dir"

scripts/e2e/fake-live-submit-app-server.py 127.0.0.1 "$app_server_port" >"$fake_log" 2>&1 &
fake_pid="$!"
sleep 1

scripts/build-tailwind.sh >>"$ui_log" 2>&1
CODEX_APP_SERVER_WS="ws://127.0.0.1:$app_server_port" \
  CARGO_TARGET_DIR="$dx_target_dir" \
  CARGO_BUILD_TARGET_DIR="$dx_target_dir" \
  setsid \
  dx serve \
    --web \
    --port "$ui_port" \
    --addr 127.0.0.1 \
    --open false \
    --hot-reload false \
    --hot-patch false \
    --interactive false \
    --fullstack true \
    --force-sequential true \
    --watch true \
    --session-cache-dir "$dx_session_cache" \
    --no-default-features >"$ui_log" 2>&1 &
ui_pid="$!"

wait_for_http "http://127.0.0.1:$ui_port/" "$ui_pid" "$ui_log"
node .agents/scripts/0114-composer-upload-search-e2e.mjs \
  "http://127.0.0.1:$ui_port/" \
  "$artifact_dir"
