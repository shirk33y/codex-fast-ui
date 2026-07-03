#!/usr/bin/env bash
# DESCRIPTION: Browser e2e for submit-time thread refresh without page reload.
# USAGE: .agents/scripts/0063-live-submit-refresh-e2e.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

app_server_port="${CODEX_FAST_UI_E2E_APP_SERVER_PORT:-4567}"
ui_port="${CODEX_FAST_UI_E2E_UI_PORT:-8876}"
artifact_dir=".agents/artifacts/0063-live-submit-refresh-e2e"
fake_log="$artifact_dir/fake-app-server.log"
ui_log="$artifact_dir/dx-serve.log"

fake_pid=0
ui_pid=0

cleanup() {
  agent-browser close >/dev/null 2>&1 || true
  if [[ "$ui_pid" -ne 0 ]] && kill -0 "$ui_pid" 2>/dev/null; then
    kill "$ui_pid" 2>/dev/null || true
    wait "$ui_pid" 2>/dev/null || true
  fi
  if [[ "$fake_pid" -ne 0 ]] && kill -0 "$fake_pid" 2>/dev/null; then
    kill "$fake_pid" 2>/dev/null || true
    wait "$fake_pid" 2>/dev/null || true
  fi
  .agents/scripts/0042-stop-stale-dioxus.sh >/dev/null 2>&1 || true
  while read -r pid; do
    [[ -n "${pid:-}" ]] || continue
    is_self_or_parent "$pid" && continue
    kill "$pid" >/dev/null 2>&1 || true
  done < <(find_generated_dioxus_servers)
  rm -f .tmp/dev.pid .tmp/dev.lock
}

is_self_or_parent() {
  local pid="$1"
  while [[ -n "${pid:-}" && "$pid" != "0" ]]; do
    [[ "$pid" == "$$" ]] && return 0
    pid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
  done
  return 1
}

find_generated_dioxus_servers() {
  ps -eo pid=,args= |
    awk -v root="$repo_root" '$0 ~ root "/target/dx/codex-fast-ui/debug/web/server-" {print $1}'
}

wait_for_http() {
  local url="$1"
  local deadline=$((SECONDS + 90))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if (( SECONDS >= deadline )); then
      printf 'timed out waiting for %s\n' "$url" >&2
      return 1
    fi
    sleep 1
  done
}

mkdir -p "$artifact_dir"
: >"$fake_log"
: >"$ui_log"

.agents/scripts/0042-stop-stale-dioxus.sh >/dev/null 2>&1 || true

.agents/scripts/0062-fake-live-submit-app-server.py 127.0.0.1 "$app_server_port" >"$fake_log" 2>&1 &
fake_pid="$!"
sleep 1

scripts/build-tailwind.sh >/dev/null
CODEX_APP_SERVER_WS="ws://127.0.0.1:$app_server_port" \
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
    --no-default-features >"$ui_log" 2>&1 &
ui_pid="$!"

wait_for_http "http://127.0.0.1:$ui_port/"

agent-browser open "http://127.0.0.1:$ui_port/" >/dev/null
agent-browser wait 3000 >/dev/null
agent-browser fill '#composer-prompt' 'live submit e2e prompt' >/dev/null
agent-browser press Enter >/dev/null

deadline=$((SECONDS + 30))
while true; do
  body_text="$(agent-browser get text body || true)"
  if grep -q 'LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE' <<<"$body_text"; then
    printf 'live submit refresh e2e passed\n'
    exit 0
  fi
  if (( SECONDS >= deadline )); then
    printf '%s\n' "$body_text" >"$artifact_dir/final-body.txt"
    agent-browser screenshot "$artifact_dir/failure.png" >/dev/null 2>&1 || true
    printf 'live submit refresh e2e failed; artifacts in %s\n' "$artifact_dir" >&2
    exit 1
  fi
  sleep 1
done
