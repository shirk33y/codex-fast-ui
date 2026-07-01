#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

log_file=".tmp/dev-native.log"
app_pid=0
app_server_started=0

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

RUST_BACKTRACE="${RUST_BACKTRACE:-1}" cargo run > >(tee -a "$log_file") 2>&1 &

app_pid="$!"

wait "$app_pid"
