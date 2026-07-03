#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

log_file=".tmp/dev-native.log"
app_pid=0
app_server_watch_pid=0
app_server_started=0
mode="${1:-web}"
web_addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
web_port="${CODEX_FAST_UI_PORT:-10000}"
web_url="http://${web_addr}:${web_port}/"
owned_app_server_flag=".tmp/dev-owned-app-server"
lock_file=".tmp/dev.lock"
pid_file=".tmp/dev.pid"
lock_fd=9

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
    scripts/app-server.sh stop >/dev/null 2>&1 || true
    rm -f "$owned_app_server_flag"
  fi
  rm -f "$pid_file"
}

trap cleanup EXIT INT TERM

ensure_app_server() {
  if scripts/app-server.sh health >/dev/null 2>&1; then
    scripts/app-server.sh status
  else
    scripts/app-server.sh start
    app_server_started=1
    touch "$owned_app_server_flag"
  fi
}

watch_app_server() {
  while true; do
    sleep 2
    if ! scripts/app-server.sh health >/dev/null 2>&1; then
      printf 'app-server health lost; restarting\n' >&2
      scripts/app-server.sh start && touch "$owned_app_server_flag"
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
scripts/build-tailwind.sh
ensure_app_server
watch_app_server &
app_server_watch_pid="$!"

case "$mode" in
  web)
    log_file=".tmp/dev-web.log"
    : >"$log_file"
    scripts/stop-stale-dioxus.sh
    printf 'codex-fast-ui web UI: %s\n' "$web_url"
    dx serve \
      --web \
      --port "$web_port" \
      --addr "$web_addr" \
      --open false \
      --hot-reload false \
      --hot-patch false \
      --interactive false \
      --fullstack true \
      --force-sequential true \
      --no-default-features > >(tee -a "$log_file") 2>&1 &

    app_pid="$!"

    wait "$app_pid"
    ;;
  blitz | native | desktop)
    : >"$log_file"
    RUST_BACKTRACE="${RUST_BACKTRACE:-1}" cargo run --no-default-features --features native > >(tee -a "$log_file") 2>&1 &

    app_pid="$!"

    wait "$app_pid"
    ;;
  *)
    printf 'usage: %s [web|blitz]\n' "$0" >&2
    exit 2
    ;;
esac
