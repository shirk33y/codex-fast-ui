#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

port="${CODEX_FAST_UI_PORT:-8766}"
addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"
log_file=".tmp/dev-server.log"
dioxus_pid=0
app_server_started=0

cleanup() {
  if [[ "$dioxus_pid" -ne 0 ]] && kill -0 "$dioxus_pid" 2>/dev/null; then
    kill "$dioxus_pid" 2>/dev/null || true
    wait "$dioxus_pid" 2>/dev/null || true
  fi
  if [[ "$app_server_started" -eq 1 ]]; then
    scripts/app-server.sh stop >/dev/null 2>&1 || true
  fi
}

trap cleanup EXIT INT TERM

mkdir -p .tmp
scripts/stop-stale-dioxus.sh
if scripts/app-server.sh health >/dev/null 2>&1; then
  scripts/app-server.sh status
else
  scripts/app-server.sh start
  app_server_started=1
fi

dx serve \
  --platform web \
  --port "$port" \
  --addr "$addr" \
  --open false \
  --hot-reload false \
  --hot-patch false \
  --interactive false > >(tee -a "$log_file") 2>&1 &

dioxus_pid="$!"

for _ in {1..60}; do
  if curl -fsS "http://${addr}:${port}/" >/dev/null 2>&1; then
    break
  fi
  if ! kill -0 "$dioxus_pid" 2>/dev/null; then
    cat "$log_file" >&2
    exit 1
  fi
  sleep 1
done

if ! curl -fsS "http://${addr}:${port}/" >/dev/null 2>&1; then
  cat "$log_file" >&2
  exit 1
fi

wait "$dioxus_pid"
