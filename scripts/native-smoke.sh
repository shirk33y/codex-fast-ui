#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

log_file=".tmp/native-smoke.log"
mkdir -p .tmp

cleanup() {
  if [[ -n "${smoke_pid:-}" ]] && kill -0 "$smoke_pid" 2>/dev/null; then
    kill "$smoke_pid" 2>/dev/null || true
    wait "$smoke_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

scripts/dev.sh blitz >"$log_file" 2>&1 &
smoke_pid="$!"

for _ in {1..20}; do
  if ! kill -0 "$smoke_pid" 2>/dev/null; then
    cat "$log_file" >&2
    exit 1
  fi
  if rg -n "panicked at|AlreadyBorrowed|RuntimeError|unreachable executed|Connection refused" "$log_file" >/dev/null 2>&1; then
    cat "$log_file" >&2
    exit 1
  fi
  sleep 1
done

if ! kill -0 "$smoke_pid" 2>/dev/null; then
  cat "$log_file" >&2
  exit 1
fi
