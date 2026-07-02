#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

log_file=".tmp/dev-native.log"
app_pid=0
app_server_started=0
mode="${1:-web}"

cleanup() {
  if [[ "$app_pid" -ne 0 ]] && kill -0 "$app_pid" 2>/dev/null; then
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  if [[ "$app_server_started" -eq 1 ]]; then
    scripts/app-server.sh stop >/dev/null 2>&1 || true
  fi
}

trap cleanup EXIT INT TERM

mkdir -p .tmp
scripts/build-tailwind.sh
if scripts/app-server.sh health >/dev/null 2>&1; then
  scripts/app-server.sh status
else
  scripts/app-server.sh start
  app_server_started=1
fi

case "$mode" in
  web)
    log_file=".tmp/dev-web.log"
    : >"$log_file"
    scripts/stop-stale-dioxus.sh
    dx serve \
      --web \
      --port "${CODEX_FAST_UI_PORT:-8766}" \
      --addr "${CODEX_FAST_UI_ADDR:-127.0.0.1}" \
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
