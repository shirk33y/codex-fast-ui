#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

log_file=".tmp/dev-native.log"
app_pid=0
app_server_watch_pid=0
app_server_started=0
mode="web"
mode_seen=0
profile=0
web_addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
web_port="${CODEX_FAST_UI_PORT:-10000}"
web_url="http://${web_addr}:${web_port}/"
app_server_addr="${CODEX_APP_SERVER_ADDR:-127.0.0.1}"
app_server_port="${CODEX_APP_SERVER_PORT:-4500}"
app_server_ws="ws://${app_server_addr}:${app_server_port}"
dx_session_cache="${CODEX_FAST_UI_DX_SESSION_CACHE:-.tmp/dx-session-cache}"
dx_target_dir="${CODEX_FAST_UI_DX_TARGET_DIR:-${CARGO_TARGET_DIR:-target/dx-dev}}"
watchdog_initial_delay="${CODEX_FAST_UI_WATCHDOG_DELAY:-2}"
watchdog_max_delay="${CODEX_FAST_UI_WATCHDOG_MAX_DELAY:-30}"
watchdog_fast_window="${CODEX_FAST_UI_WATCHDOG_FAST_WINDOW:-10}"
watchdog_max_fast_restarts="${CODEX_FAST_UI_WATCHDOG_MAX_FAST_RESTARTS:-0}"
owned_app_server_flag=".tmp/dev-owned-app-server"
lock_file=".tmp/dev.lock"
pid_file=".tmp/dev.pid"
lock_fd=9

usage() {
  printf 'usage: %s [web|blitz|native|desktop] [--profile]\n' "$0" >&2
  printf '       %s --profile\n' "$0" >&2
}

for arg in "$@"; do
  case "$arg" in
    --profile)
      profile=1
      ;;
    web | blitz | native | desktop)
      if [[ "$mode_seen" -eq 1 ]]; then
        usage
        exit 2
      fi
      mode="$arg"
      mode_seen=1
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      usage
      exit 2
      ;;
  esac
done

if [[ "$profile" -eq 1 && "$mode" != "web" ]]; then
  printf '%s\n' '--profile is only supported for web mode' >&2
  exit 2
fi

run_without_dev_lock() {
  "$@" 9>&-
}

cleanup() {
  if [[ "$app_server_watch_pid" -ne 0 ]] && kill -0 "$app_server_watch_pid" 2>/dev/null; then
    kill "$app_server_watch_pid" 2>/dev/null || true
    wait "$app_server_watch_pid" 2>/dev/null || true
  fi
  if [[ "$app_pid" -ne 0 ]] && kill -0 "$app_pid" 2>/dev/null; then
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  if [[ "$app_server_started" -eq 1 || -f "$owned_app_server_flag" ]]; then
    run_without_dev_lock scripts/app-server.sh stop >/dev/null 2>&1 || true
    rm -f "$owned_app_server_flag"
  fi
  rm -f "$pid_file"
}

trap cleanup EXIT INT TERM

ensure_app_server() {
  if run_without_dev_lock scripts/app-server.sh health >/dev/null 2>&1; then
    run_without_dev_lock scripts/app-server.sh status
  else
    run_without_dev_lock scripts/app-server.sh start
    app_server_started=1
    touch "$owned_app_server_flag"
  fi
}

watch_app_server() {
  while true; do
    sleep 2
    if ! run_without_dev_lock scripts/app-server.sh health >/dev/null 2>&1; then
      printf 'app-server health lost; restarting\n' >&2
      run_without_dev_lock scripts/app-server.sh start && touch "$owned_app_server_flag"
    fi
  done
}

watch_ui() {
  local label="$1"
  shift
  local status=0
  local started_at=0
  local runtime=0
  local fast_restarts=0
  local restart_delay="$watchdog_initial_delay"

  while true; do
    started_at="$(date +%s)"
    printf '%s watchdog: starting\n' "$label"
    "$@" > >(exec 9>&-; tee -a "$log_file") 2>&1 9>&- &
    app_pid="$!"

    if wait "$app_pid"; then
      status=0
    else
      status="$?"
    fi
    app_pid=0

    if [[ "$status" -eq 0 ]]; then
      printf '%s watchdog: exited cleanly\n' "$label"
      return 0
    fi
    if [[ "$status" -eq 130 || "$status" -eq 143 ]]; then
      return "$status"
    fi

    runtime="$(($(date +%s) - started_at))"
    if [[ "$runtime" -lt "$watchdog_fast_window" ]]; then
      fast_restarts="$((fast_restarts + 1))"
    else
      fast_restarts=0
      restart_delay="$watchdog_initial_delay"
    fi
    if [[ "$watchdog_max_fast_restarts" -gt 0 && "$fast_restarts" -ge "$watchdog_max_fast_restarts" ]]; then
      printf '%s watchdog: circuit breaker open after %s fast crashes; last status=%s\n' "$label" "$fast_restarts" "$status"
      return "$status"
    fi

    printf '%s watchdog: process crashed status=%s after %ss; restarting in %ss\n' "$label" "$status" "$runtime" "$restart_delay"
    sleep "$restart_delay"
    if [[ "$restart_delay" -lt "$watchdog_max_delay" ]]; then
      restart_delay="$((restart_delay * 2))"
      if [[ "$restart_delay" -gt "$watchdog_max_delay" ]]; then
        restart_delay="$watchdog_max_delay"
      fi
    fi
  done
}

mkdir -p .tmp
eval "exec ${lock_fd}>\"$lock_file\""
if ! flock -n "$lock_fd"; then
  printf 'codex-fast-ui dev server is already running'
  if [[ -f "$pid_file" ]]; then
    printf ' pid=%s' "$(cat "$pid_file" 2>/dev/null || true)"
  fi
  printf '\n'
  printf 'stop the existing server before starting another one: scripts/stop-stale-dioxus.sh\n' >&2
  exit 75
fi
printf '%s\n' "$$" >"$pid_file"
rm -f "$owned_app_server_flag"
run_without_dev_lock scripts/build-tailwind.sh
ensure_app_server
watch_app_server 9>&- &
app_server_watch_pid="$!"

case "$mode" in
  web)
    log_file=".tmp/dev-web.log"
    : >"$log_file"
    run_without_dev_lock scripts/stop-stale-dioxus.sh
    printf 'codex-fast-ui web UI: %s\n' "$web_url"
    mkdir -p "$dx_session_cache"
    dx_args=(
      --web
      --port "$web_port"
      --addr "$web_addr"
      --open false
      --hot-reload false
      --hot-patch false
      --interactive false
      --fullstack true
      --force-sequential true
      --watch true
      --session-cache-dir "$dx_session_cache"
      --no-default-features
    )
    if [[ "$profile" -eq 1 ]]; then
      printf 'profiling build: wasm-profiling with debug symbols and kept names\n'
      dx_args+=(
        --profile wasm-profiling
        --debug-symbols true
        --keep-names
      )
    fi
    dx_env=(
      "CODEX_APP_SERVER_WS=${CODEX_APP_SERVER_WS:-$app_server_ws}"
    )
    if [[ -n "$dx_target_dir" ]]; then
      mkdir -p "$dx_target_dir"
      dx_env+=(
        "CARGO_TARGET_DIR=$dx_target_dir"
        "CARGO_BUILD_TARGET_DIR=$dx_target_dir"
      )
    fi
    watch_ui "web UI" env \
      "${dx_env[@]}" \
      dx serve \
      "${dx_args[@]}"
    ;;
  blitz | native | desktop)
    : >"$log_file"
    watch_ui "native UI" env "RUST_BACKTRACE=${RUST_BACKTRACE:-1}" cargo run --no-default-features --features native
    ;;
  *)
    usage
    exit 2
    ;;
esac
