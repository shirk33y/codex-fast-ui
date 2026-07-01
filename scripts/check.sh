#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

port="${CODEX_FAST_UI_PORT:-8766}"
url="http://${CODEX_FAST_UI_ADDR:-127.0.0.1}:${port}/"
log_file=".tmp/check-dev-server.log"

mkdir -p .tmp

cargo fmt -- --check
cargo clippy --features web --all-targets
cargo test --features web

npm run dev >"$log_file" 2>&1 &
server_pid="$!"

cleanup() {
  if kill -0 "$server_pid" 2>/dev/null; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT

for _ in {1..60}; do
  if curl -fsS "$url" >/dev/null 2>&1; then
    break
  fi
  if ! kill -0 "$server_pid" 2>/dev/null; then
    cat "$log_file" >&2
    exit 1
  fi
  sleep 1
done

if ! curl -fsS "$url" >/dev/null 2>&1; then
  cat "$log_file" >&2
  exit 1
fi

CODEX_FAST_UI_URL="$url" npm run smoke:runtime
