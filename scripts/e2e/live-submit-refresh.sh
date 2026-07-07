#!/usr/bin/env bash
# DESCRIPTION: Browser e2e for conversation UI, submit refresh, popups, and autoscroll.
# USAGE: scripts/e2e/live-submit-refresh.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

app_server_port="${CODEX_FAST_UI_E2E_APP_SERVER_PORT:-}"
ui_port="${CODEX_FAST_UI_E2E_UI_PORT:-}"
artifact_dir=".agents/artifacts/0063-live-submit-refresh-e2e"
fake_log="$artifact_dir/fake-app-server.log"
ui_log="$artifact_dir/dx-serve.log"
browser_log="$artifact_dir/agent-browser.log"
dx_session_cache="$artifact_dir/dx-session-cache"
dx_target_dir="target/dx-test/live-submit-refresh-e2e"

fake_pid=0
ui_pid=0

cleanup() {
  agent-browser close >>"$browser_log" 2>&1 || true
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
  while (( port < 65535 )); do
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
    printf 'set CODEX_FAST_UI_E2E_UI_PORT or CODEX_FAST_UI_E2E_APP_SERVER_PORT to an unused test port\n' >&2
    exit 75
  fi
}

wait_for_http() {
  local url="$1"
  local pid="${2:-0}"
  local log_path="${3:-}"
  local deadline=$((SECONDS + 180))
  until curl -fsS "$url" >/dev/null 2>&1; do
    if [[ "$pid" != "0" ]] && ! kill -0 "$pid" 2>/dev/null; then
      printf 'server exited before %s became ready\n' "$url" >&2
      [[ -n "$log_path" ]] && tail -n 120 "$log_path" >&2
      return 1
    fi
    if [[ -n "$log_path" ]] && rg -q "Build failed|could not compile|error\\[[A-Z0-9]+\\]" "$log_path"; then
      printf 'server build failed before %s became ready\n' "$url" >&2
      tail -n 160 "$log_path" >&2
      return 1
    fi
    if (( SECONDS >= deadline )); then
      printf 'timed out waiting for %s\n' "$url" >&2
      [[ -n "$log_path" ]] && tail -n 160 "$log_path" >&2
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

wait_until_body_not_contains() {
  local unexpected="$1"
  local deadline=$((SECONDS + 10))
  while true; do
    body_text="$(agent-browser get text body 2>>"$browser_log" || true)"
    if ! grep -q "$unexpected" <<<"$body_text"; then
      return 0
    fi
    if (( SECONDS >= deadline )); then
      fail_with_artifacts "timed out waiting for body text to disappear: $unexpected"
    fi
    sleep 1
  done
}

wait_for_partial_before_final() {
  local partial="$1"
  local final="$2"
  local deadline=$((SECONDS + 10))
  while true; do
    body_text="$(agent-browser get text body 2>>"$browser_log" || true)"
    if grep -q "$partial" <<<"$body_text" && ! grep -q "$final" <<<"$body_text"; then
      return 0
    fi
    if (( SECONDS >= deadline )); then
      fail_with_artifacts "timed out waiting for partial stream before final: $partial"
    fi
    sleep 0.2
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

run_browser_script() {
  local label="$1"
  local script="$2"
  if ! strict_browser_eval "(() => { $script; return true; })()" >/dev/null; then
    fail_with_artifacts "browser script failed: $label"
  fi
}

open_select_with_keyboard() {
  local label="$1"
  run_browser_script \
    "focus $label trigger" \
    "const el = document.querySelector('button[aria-label=\"$label\"]'); if (!el) throw new Error('missing $label trigger'); el.focus();"
  agent-browser press Enter >>"$browser_log" 2>&1
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "$label popup opened" "document.querySelector('[data-testid=\"composer-popup-select\"]')"
}

close_select_with_escape() {
  local label="$1"
  agent-browser press Escape >>"$browser_log" 2>&1
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "$label popup closed on Escape" "!document.querySelector('[data-testid=\"composer-popup-select\"]')"
}

wait_for_select_search_focus() {
  local label="$1"
  local deadline=$((SECONDS + 5))
  local output
  while true; do
    output="$(browser_eval "(() => { const input = document.querySelector('[data-testid=\"composer-select-search\"]'); return Boolean(input && document.activeElement === input); })()")"
    if grep -q "true" <<<"$output"; then
      return 0
    fi
    if (( SECONDS >= deadline )); then
      fail_with_artifacts "timed out waiting for $label search focus"
    fi
    sleep 0.1
  done
}

check_searchable_select() {
  local label="$1"
  open_select_with_keyboard "$label"
  wait_for_select_search_focus "$label"
  assert_js_true "$label search and option cursors" "(() => { const input = document.querySelector('[data-testid=\"composer-select-search\"]'); if (!input || getComputedStyle(input).cursor !== 'text') return false; const option = document.querySelector('[data-testid=\"composer-select-option\"]'); return Boolean(option && getComputedStyle(option).cursor === 'pointer'); })()"
  agent-browser fill '[data-testid="composer-select-search"]' "definitely-no-match-value" >>"$browser_log" 2>&1
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "$label search filters" "document.querySelector('[data-testid=\"composer-select-no-results\"]')"
  close_select_with_escape "$label"
  run_browser_script \
    "$label open for outside click" \
    "const trigger = document.querySelector('button[aria-label=\"$label\"]'); if (!trigger) throw new Error('missing $label trigger'); trigger.click();"
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "$label reopened for outside click" "document.querySelector('[data-testid=\"composer-popup-select\"]')"
  agent-browser click 'header' >>"$browser_log" 2>&1
  agent-browser wait 500 >>"$browser_log" 2>&1
  assert_js_true "$label outside click closed" "!document.querySelector('[data-testid=\"composer-popup-select\"]')"
}

check_plain_select() {
  local label="$1"
  open_select_with_keyboard "$label"
  assert_js_true "$label option cursor" "(() => { const option = document.querySelector('[data-testid=\"composer-select-option\"]'); return Boolean(option && getComputedStyle(option).cursor === 'pointer'); })()"
  close_select_with_escape "$label"
  run_browser_script \
    "$label open for outside click" \
    "const trigger = document.querySelector('button[aria-label=\"$label\"]'); if (!trigger) throw new Error('missing $label trigger'); trigger.click();"
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "$label reopened for outside click" "document.querySelector('[data-testid=\"composer-popup-select\"]')"
  agent-browser click 'header' >>"$browser_log" 2>&1
  agent-browser wait 500 >>"$browser_log" 2>&1
  assert_js_true "$label outside click closed" "!document.querySelector('[data-testid=\"composer-popup-select\"]')"
}

check_sidebar_thread_menu() {
  run_browser_script \
    "focus sidebar thread menu trigger" \
    "const row = document.querySelector('[data-testid=\"sidebar-thread-row\"]'); if (!row) throw new Error('missing sidebar thread row'); const select = row.querySelector('[data-testid=\"sidebar-thread-select\"]'); const trigger = row.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]'); if (!select || !trigger) throw new Error('missing sidebar thread menu trigger'); select.focus(); trigger.focus();"
  agent-browser press Enter >>"$browser_log" 2>&1
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "sidebar thread menu opens from keyboard" "(() => { const menu = document.querySelector('[data-testid=\"sidebar-thread-menu\"]'); return Boolean(menu && getComputedStyle(menu).display !== 'none'); })()"
  assert_js_true "sidebar thread menu only shows working archive action" "(() => { const menu = [...document.querySelectorAll('[data-testid=\"sidebar-thread-menu\"]')].find((candidate) => getComputedStyle(candidate).display !== 'none'); if (!menu) return false; const items = [...menu.querySelectorAll('[role=\"menuitem\"]')].map((item) => item.textContent.trim()); return items.length === 1 && items[0] === 'Archive chat'; })()"
  agent-browser press Escape >>"$browser_log" 2>&1
  agent-browser wait 250 >>"$browser_log" 2>&1
  assert_js_true "sidebar thread menu closes on Escape" "(() => { const menu = document.querySelector('[data-testid=\"sidebar-thread-menu\"]'); return Boolean(menu && getComputedStyle(menu).display === 'none'); })()"
}

fill_composer() {
  local prompt="$1"
  agent-browser fill '[data-testid="composer-prompt"]' "$prompt" >>"$browser_log" 2>&1
}

send_composer() {
  agent-browser press Enter >>"$browser_log" 2>&1
}

submit_composer_prompt() {
  local prompt="$1"
  fill_composer "$prompt"
  send_composer
}

assert_fake_log_contains() {
  local label="$1"
  local pattern="$2"
  if ! grep -q "$pattern" "$fake_log"; then
    fail_with_artifacts "fake app-server log missing $label: $pattern"
  fi
}

assert_fake_log_count_at_least() {
  local label="$1"
  local pattern="$2"
  local expected_count="$3"
  local count
  count="$(grep -c "$pattern" "$fake_log" || true)"
  if (( count < expected_count )); then
    fail_with_artifacts "fake app-server log count too low for $label: got $count expected $expected_count"
  fi
}

count_fake_log() {
  local pattern="$1"
  grep -c "$pattern" "$fake_log" || true
}

assert_fake_log_count_delta_at_most() {
  local label="$1"
  local pattern="$2"
  local before_count="$3"
  local max_delta="$4"
  local after_count
  local delta
  after_count="$(count_fake_log "$pattern")"
  delta="$((after_count - before_count))"
  if (( delta > max_delta )); then
    fail_with_artifacts "fake app-server log count delta too high for $label: got $delta expected <= $max_delta"
  fi
}

trap cleanup EXIT

mkdir -p "$artifact_dir"
: >"$fake_log"
: >"$ui_log"
: >"$browser_log"

agent-browser close >>"$browser_log" 2>&1 || true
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

agent-browser open "http://127.0.0.1:$ui_port/" >>"$browser_log" 2>&1
agent-browser wait 3000 >>"$browser_log" 2>&1

wait_for_body_text 'Alpha long scroll'
wait_for_body_text 'Beta prompt target'
wait_for_body_text 'Alpha history assistant line 33'

assert_js_true "new chat button is visible" "document.querySelector('[data-testid=\"new-chat-button\"]')"
assert_js_true "sidebar thread menu exists" "document.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]')"
assert_js_true "composer prompt has stable test id" "document.querySelector('[data-testid=\"composer-prompt\"]')"
assert_js_true "composer send has stable test id" "document.querySelector('[data-testid=\"composer-send-button\"]')"
check_searchable_select "Model"
check_plain_select "Effort"
check_sidebar_thread_menu
assert_js_true "sidebar initially limits long project rows" "document.querySelectorAll('[data-testid=\"sidebar-thread-row\"]').length === 5"
assert_js_true "hidden sidebar thread is not rendered before show more" "!document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')"
strict_browser_eval "(() => { const button=document.querySelector('[data-testid=\"sidebar-show-more\"]'); if (!button) throw new Error('missing show more button'); button.click(); return true; })()" >/dev/null
assert_js_true "show more reveals hidden sidebar thread" "document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')"
assert_js_true "conversation scroll behavior is instant" "getComputedStyle(document.getElementById('thread-scroll')).scrollBehavior !== 'smooth'"
assert_js_true "conversation starts near bottom" "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()"

browser_eval "document.getElementById('thread-scroll').scrollTop = 0; true;" >/dev/null
strict_browser_eval "(() => { for (const id of ['thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e']) { const row=document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"'+id+'\"]'); if (!row) throw new Error('missing row during rapid switch: '+id); row.querySelector('[data-testid=\"sidebar-thread-select\"]').click(); } return true; })()" >/dev/null
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_for_body_text 'BETA_THREAD_VISIBLE'
assert_js_true "context compaction status divider has no checkmark and visible rules" "(() => { const divider=[...document.querySelectorAll('[data-testid=\"status-divider\"]')].find((el)=>el.textContent.includes('Context automatically compacted')); if (!divider || divider.textContent.includes('✓') || !divider.classList.contains('my-5') || !divider.classList.contains('gap-3')) return false; const lines=[...divider.children].filter((child)=>child.classList.contains('flex-1') && child.classList.contains('border-t') && child.classList.contains('border-line') && !child.classList.contains('border-line-soft')); return lines.length === 2; })()"

submit_composer_prompt 'prompt existing beta'
wait_for_body_text 'EXISTING_THREAD_PROMPT_VISIBLE'
assert_fake_log_contains "resume before appending existing thread" 'thread/resume.*thread-beta-e2e'
assert_fake_log_count_at_least "existing thread turn/start retry" 'turn/start.*prompt existing beta' 2

agent-browser click '[data-testid="new-chat-button"]' >>"$browser_log" 2>&1
assert_js_true "new chat composer remains active" "document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id') === 'new-chat' && document.querySelector('[data-testid=\"composer-prompt\"]')"
assert_js_true "top new chat shows project selector" "document.querySelector('[data-testid=\"new-chat-project-selector\"]')"
check_searchable_select "Project"
run_browser_script \
  "project row new chat button keeps project selector visible" \
  "const button = document.querySelector('[data-testid=\"sidebar-project-new-chat\"]'); if (!button) throw new Error('missing project new chat'); button.click(); if (!document.querySelector('[data-testid=\"new-chat-project-selector\"]')) throw new Error('project selector disappeared');"
submit_composer_prompt 'new chat e2e prompt'
wait_for_body_text 'NEW_CHAT_ASSISTANT_VISIBLE'
wait_for_selected_thread "thread-new-e2e"
assert_fake_log_contains "new thread source" 'thread/start.*"threadSource": "user"'

submit_composer_prompt 'new chat second append e2e prompt'
wait_for_body_text 'NEW_CHAT_SECOND_APPEND_VISIBLE'
assert_fake_log_contains "new thread second append" 'turn/.*new chat second append e2e prompt'

browser_eval "document.getElementById('thread-scroll').scrollTop = 0; true;" >/dev/null
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_for_body_text 'BETA_THREAD_VISIBLE'
wait_until_body_not_contains 'SWITCH_DURING_GENERATION_VISIBLE'
click_thread_row "thread-alpha-e2e"
wait_for_selected_thread "thread-alpha-e2e"
wait_for_body_text 'Alpha history assistant line 33'
agent-browser wait 1000 >>"$browser_log" 2>&1
assert_js_true "switching to a long chat scrolls to bottom" "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()"

submit_composer_prompt 'switch while active alpha e2e prompt'
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_for_body_text 'BETA_THREAD_VISIBLE'
wait_until_body_not_contains 'SWITCH_DURING_GENERATION_VISIBLE'
click_thread_row "thread-alpha-e2e"
wait_for_selected_thread "thread-alpha-e2e"
wait_for_body_text 'SWITCH_DURING_GENERATION_VISIBLE'
click_thread_row "thread-beta-e2e"
wait_for_selected_thread "thread-beta-e2e"
wait_until_body_not_contains 'SWITCH_DURING_GENERATION_VISIBLE'
click_thread_row "thread-alpha-e2e"
wait_for_selected_thread "thread-alpha-e2e"
wait_for_body_text 'SWITCH_DURING_GENERATION_VISIBLE'

alpha_read_count_before_live="$(count_fake_log 'thread/read.*thread-alpha-e2e')"
submit_composer_prompt 'live submit e2e prompt'
wait_for_partial_before_final 'LIVE_SUBMIT' 'LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE'
wait_for_body_text 'LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE'
agent-browser wait 1500 >>"$browser_log" 2>&1
assert_fake_log_count_delta_at_most \
  "live submit thread/read polling after completion" \
  'thread/read.*thread-alpha-e2e' \
  "$alpha_read_count_before_live" \
  5

printf 'conversation ui e2e passed\n'
