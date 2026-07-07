#!/usr/bin/env bash
# DESCRIPTION: Headless UI smoke with real codex app-server and fake Responses API.
# USAGE: .agents/scripts/0081-real-app-server-fake-llm-e2e.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

artifact_dir=".agents/artifacts/0081-real-app-server-fake-llm-e2e"
codex_home="$artifact_dir/codex-home"
dx_session_cache="$artifact_dir/dx-session-cache"
dx_target_dir="target/dx-test/real-app-server-fake-llm-e2e"
llm_log="$artifact_dir/fake-responses-api.log"
app_log="$artifact_dir/app-server.log"
ui_log="$artifact_dir/dx-serve.log"
llm_port="${CODEX_FAST_UI_REAL_E2E_LLM_PORT:-}"
app_port="${CODEX_FAST_UI_REAL_E2E_APP_SERVER_PORT:-}"
ui_port="${CODEX_FAST_UI_REAL_E2E_UI_PORT:-}"
llm_pid=0
app_pid=0
ui_pid=0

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
  local used_a="${2:-}"
  local used_b="${3:-}"
  while (( port < 65535 )); do
    if [[ "$port" != "$used_a" && "$port" != "$used_b" ]] && is_port_free "$port"; then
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

cleanup() {
  if [[ "$ui_pid" -ne 0 ]] && kill -0 "$ui_pid" 2>/dev/null; then
    kill -- "-$ui_pid" 2>/dev/null || kill "$ui_pid" 2>/dev/null || true
    wait "$ui_pid" 2>/dev/null || true
  fi
  if [[ "$app_pid" -ne 0 ]] && kill -0 "$app_pid" 2>/dev/null; then
    kill -- "-$app_pid" 2>/dev/null || kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  if [[ "$llm_pid" -ne 0 ]] && kill -0 "$llm_pid" 2>/dev/null; then
    kill "$llm_pid" 2>/dev/null || true
    wait "$llm_pid" 2>/dev/null || true
  fi
}

wait_for_http() {
  local url="$1"
  local label="$2"
  local deadline=$((SECONDS + 120))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if (( SECONDS >= deadline )); then
      printf 'timed out waiting for %s at %s\n' "$label" "$url" >&2
      return 1
    fi
    sleep 1
  done
}

wait_for_app_server() {
  local url="http://127.0.0.1:${app_port}/readyz"
  local deadline=$((SECONDS + 120))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if [[ "$app_pid" -ne 0 ]] && ! kill -0 "$app_pid" 2>/dev/null; then
      printf 'app-server exited before ready; log follows\n' >&2
      tail -n 80 "$app_log" >&2 || true
      return 1
    fi
    if (( SECONDS >= deadline )); then
      printf 'timed out waiting for app-server at %s; log follows\n' "$url" >&2
      tail -n 80 "$app_log" >&2 || true
      return 1
    fi
    sleep 1
  done
}

wait_for_ui() {
  local url="http://127.0.0.1:${ui_port}/"
  local deadline=$((SECONDS + 120))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if [[ "$ui_pid" -ne 0 ]] && ! kill -0 "$ui_pid" 2>/dev/null; then
      printf 'Dioxus UI exited before ready; log follows\n' >&2
      tail -n 120 "$ui_log" >&2 || true
      return 1
    fi
    if (( SECONDS >= deadline )); then
      printf 'timed out waiting for Dioxus UI at %s; log follows\n' "$url" >&2
      tail -n 120 "$ui_log" >&2 || true
      return 1
    fi
    sleep 1
  done
  if [[ "$ui_pid" -ne 0 ]] && ! kill -0 "$ui_pid" 2>/dev/null; then
    printf 'Dioxus UI exited immediately after first response; log follows\n' >&2
    tail -n 120 "$ui_log" >&2 || true
    return 1
  fi
}

write_config() {
  mkdir -p "$codex_home"
  cat >"$codex_home/config.toml" <<EOF
model = "mock-model"
approval_policy = "never"
sandbox_mode = "read-only"
model_provider = "mock_provider"

[model_providers.mock_provider]
name = "Mock provider for fast-ui e2e"
base_url = "http://127.0.0.1:${llm_port}/v1"
wire_api = "responses"
request_max_retries = 0
stream_max_retries = 0
supports_websockets = false
EOF
}

start_app_server() {
  : >"$app_log"
  CODEX_HOME="$codex_home" \
    CODEX_APP_SERVER_MANAGED_CONFIG_PATH="$codex_home/managed_config.toml" \
    CODEX_APP_SERVER_DISABLE_MANAGED_CONFIG=1 \
    RUST_LOG="${RUST_LOG:-warn}" \
    setsid codex app-server \
      --listen "ws://127.0.0.1:${app_port}" >"$app_log" 2>&1 &
  app_pid="$!"
  wait_for_app_server
}

stop_app_server() {
  if [[ "$app_pid" -ne 0 ]] && kill -0 "$app_pid" 2>/dev/null; then
    kill -- "-$app_pid" 2>/dev/null || kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  app_pid=0
}

trap cleanup EXIT INT TERM

mkdir -p "$artifact_dir"
: >"$llm_log"
: >"$ui_log"
rm -rf "$codex_home" "$dx_session_cache" "$dx_target_dir"
mkdir -p "$dx_target_dir"

if [[ -z "$ui_port" ]]; then
  ui_port="$(pick_free_port 10110)"
else
  require_port_free "$ui_port"
fi
if [[ -z "$app_port" ]]; then
  app_port="$(pick_free_port 10111 "$ui_port")"
else
  require_port_free "$app_port"
fi
if [[ -z "$llm_port" ]]; then
  llm_port="$(pick_free_port 10120 "$ui_port" "$app_port")"
else
  require_port_free "$llm_port"
fi

write_config

.agents/scripts/0079-fake-responses-api.py 127.0.0.1 "$llm_port" >"$llm_log" 2>&1 &
llm_pid="$!"
wait_for_http "http://127.0.0.1:${llm_port}/healthz" "fake Responses API"

start_app_server

scripts/build-tailwind.sh >>"$ui_log" 2>&1
CODEX_APP_SERVER_WS="ws://127.0.0.1:${app_port}" \
  CARGO_TARGET_DIR="$dx_target_dir" \
  CARGO_BUILD_TARGET_DIR="$dx_target_dir" \
  RUST_LOG="${RUST_LOG:-codex_fast_ui=debug,warn}" \
  setsid dx serve \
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
wait_for_ui

create_json="$(node .agents/scripts/0080-real-app-server-fake-llm-e2e.mjs create "http://127.0.0.1:${ui_port}/")"
thread_id="$(jq -r '.threadId' <<<"$create_json")"
if [[ -z "$thread_id" || "$thread_id" == "null" ]]; then
  printf 'create phase did not return a thread id: %s\n' "$create_json" >&2
  exit 1
fi

stop_app_server
start_app_server

append_json="$(node .agents/scripts/0080-real-app-server-fake-llm-e2e.mjs append "http://127.0.0.1:${ui_port}/" "$thread_id")"
fail_json="$(node .agents/scripts/0080-real-app-server-fake-llm-e2e.mjs fail "http://127.0.0.1:${ui_port}/")"

printf '%s\n%s\n%s\n' "$create_json" "$append_json" "$fail_json" >"$artifact_dir/result.jsonl"
printf 'real app-server fake llm e2e passed thread=%s ui_port=%s app_server_port=%s llm_port=%s\n' \
  "$thread_id" "$ui_port" "$app_port" "$llm_port"
