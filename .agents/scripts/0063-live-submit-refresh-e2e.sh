#!/usr/bin/env bash
# DESCRIPTION: Browser e2e for conversation UI, submit refresh, and autoscroll.
# USAGE: .agents/scripts/0063-live-submit-refresh-e2e.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

app_server_port="${CODEX_FAST_UI_E2E_APP_SERVER_PORT:-4567}"
ui_port="${CODEX_FAST_UI_E2E_UI_PORT:-10000}"
artifact_dir=".agents/artifacts/0063-live-submit-refresh-e2e"
fake_log="$artifact_dir/fake-app-server.log"
ui_log="$artifact_dir/dx-serve.log"
browser_log="$artifact_dir/agent-browser.log"

fake_pid=0
ui_pid=0

cleanup() {
  agent-browser close >>"$browser_log" 2>&1 || true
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

find_port_listeners() {
  local port="$1"
  ss -ltnp "sport = :$port" 2>/dev/null |
    sed -n 's/.*pid=\([0-9]\+\).*/\1/p' |
    sort -u
}

kill_port_listeners() {
  local port="$1"
  while read -r pid; do
    [[ -n "${pid:-}" ]] || continue
    is_self_or_parent "$pid" && continue
    kill "$pid" >/dev/null 2>&1 || true
  done < <(find_port_listeners "$port")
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

fail_with_artifacts() {
  local message="$1"
  body_text="$(agent-browser get text body 2>>"$browser_log" || true)"
  printf '%s\n' "$body_text" >"$artifact_dir/final-body.txt"
  browser_eval "JSON.stringify({url: location.href, selectedThread: document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id'), title: document.querySelector('header')?.innerText, rows: [...document.querySelectorAll('[data-testid=\"sidebar-thread-row\"]')].map((row)=>({text: row.innerText, threadId: row.getAttribute('data-thread-id'), hasSelect: Boolean(row.querySelector('[data-testid=\"sidebar-thread-select\"]'))}))})" >"$artifact_dir/final-dom-state.txt" 2>/dev/null || true
  agent-browser screenshot "$artifact_dir/failure.png" >/dev/null 2>&1 || true
  printf '%s; artifacts in %s\n' "$message" "$artifact_dir" >&2
  exit 1
}

wait_for_body_text() {
  local expected="$1"
  local deadline=$((SECONDS + 30))
  while true; do
    body_text="$(agent-browser get text body 2>>"$browser_log" || true)"
    if grep -q "$expected" <<<"$body_text"; then
      return 0
    fi
    if (( SECONDS >= deadline )); then
      fail_with_artifacts "timed out waiting for body text: $expected"
    fi
    sleep 1
  done
}

browser_eval() {
  agent-browser eval "$1" 2>>"$browser_log" || true
}

strict_browser_eval() {
  agent-browser eval "$1" 2>>"$browser_log"
}

click_thread_row() {
  local thread_id="$1"
  if ! strict_browser_eval "(() => { const row=document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"$thread_id\"]'); if (!row) throw new Error('missing thread row: $thread_id'); const button=row.querySelector('[data-testid=\"sidebar-thread-select\"]'); if (!button) throw new Error('missing thread select: $thread_id'); button.click(); return true; })()" >/dev/null; then
    fail_with_artifacts "failed to click thread row: $thread_id"
  fi
}

wait_for_selected_thread() {
  local thread_id="$1"
  local deadline=$((SECONDS + 10))
  while true; do
    selected="$(browser_eval "document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id') || ''")"
    if grep -q "$thread_id" <<<"$selected"; then
      return 0
    fi
    if (( SECONDS >= deadline )); then
      fail_with_artifacts "timed out waiting for selected thread: $thread_id"
    fi
    sleep 1
  done
}

assert_js_true() {
  local label="$1"
  local expression="$2"
  local output
  output="$(browser_eval "Boolean($expression)")"
  if ! grep -q "true" <<<"$output"; then
    fail_with_artifacts "assertion failed: $label"
  fi
}

trap cleanup EXIT

mkdir -p "$artifact_dir"
: >"$fake_log"
: >"$ui_log"
: >"$browser_log"

agent-browser close >>"$browser_log" 2>&1 || true
.agents/scripts/0042-stop-stale-dioxus.sh >/dev/null 2>&1 || true
kill_port_listeners "$app_server_port"
kill_port_listeners "$ui_port"
rm -f .tmp/dev.pid .tmp/dev.lock

.agents/scripts/0062-fake-live-submit-app-server.py 127.0.0.1 "$app_server_port" >"$fake_log" 2>&1 &
fake_pid="$!"
sleep 1

scripts/build-tailwind.sh >>"$ui_log" 2>&1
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

agent-browser open "http://127.0.0.1:$ui_port/" >>"$browser_log" 2>&1
agent-browser wait 3000 >>"$browser_log" 2>&1

wait_for_body_text 'Alpha long scroll'
wait_for_body_text 'Beta prompt target'
wait_for_body_text 'Alpha history assistant line 33'

assert_js_true "new chat button is visible" "document.querySelector('[data-testid=\"new-chat-button\"]')"
assert_js_true "sidebar thread menu exists" "document.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]')"
assert_js_true "sidebar initially limits long project rows" "document.querySelectorAll('[data-testid=\"sidebar-thread-row\"]').length === 5"
assert_js_true "hidden sidebar thread is not rendered before show more" "!document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')"
strict_browser_eval "(() => { const button=document.querySelector('[data-testid=\"sidebar-show-more\"]'); if (!button) throw new Error('missing show more button'); button.click(); return true; })()" >/dev/null
assert_js_true "show more reveals hidden sidebar thread" "document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')"
assert_js_true "conversation scroll behavior is instant" "getComputedStyle(document.getElementById('thread-scroll')).scrollBehavior !== 'smooth'"
assert_js_true "conversation starts near bottom" "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()"

browser_eval "document.getElementById('thread-scroll').scrollTop = 0; true;" >/dev/null
strict_browser_eval "(() => { for (const id of ['thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e']) { const row=document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"'+id+'\"]'); if (!row) throw new Error('missing row during rapid switch: '+id); row.querySelector('[data-testid=\"sidebar-thread-select\"]').click(); } return true; })()" >/dev/null
wait_for_selected_thread "thread-beta-e2e"
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_for_body_text 'BETA_THREAD_VISIBLE'

agent-browser fill '#composer-prompt' 'prompt existing beta' >>"$browser_log" 2>&1
agent-browser press Enter >>"$browser_log" 2>&1
wait_for_body_text 'EXISTING_THREAD_PROMPT_VISIBLE'

agent-browser click '[data-testid="new-chat-button"]' >>"$browser_log" 2>&1
assert_js_true "new chat composer remains active" "document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id') === 'new-chat' && document.querySelector('#composer-prompt')"
agent-browser fill '#composer-prompt' 'new chat e2e prompt' >>"$browser_log" 2>&1
agent-browser press Enter >>"$browser_log" 2>&1
wait_for_body_text 'NEW_CHAT_ASSISTANT_VISIBLE'
wait_for_selected_thread "thread-new-e2e"

browser_eval "document.getElementById('thread-scroll').scrollTop = 0; true;" >/dev/null
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_for_body_text 'BETA_THREAD_VISIBLE'
click_thread_row "thread-alpha-e2e"
wait_for_selected_thread "thread-alpha-e2e"
wait_for_body_text 'Alpha history assistant line 33'
agent-browser wait 1000 >>"$browser_log" 2>&1
assert_js_true "switching to a long chat scrolls to bottom" "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()"

agent-browser fill '#composer-prompt' 'live submit e2e prompt' >>"$browser_log" 2>&1
agent-browser press Enter >>"$browser_log" 2>&1
wait_for_body_text 'LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE'

printf 'conversation ui e2e passed\n'
