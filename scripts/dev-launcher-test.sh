#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

mkdir -p .tmp

bash -n scripts/dev.sh
bash -n scripts/stop-stale-dioxus.sh
bash -n .agents/scripts/0042-stop-stale-dioxus.sh

exec 9>".tmp/dev.lock"
if ! flock -n 9; then
  printf 'dev lock already held; checking duplicate launch path\n'
else
  printf 'dev lock held by test; checking duplicate launch path\n'
fi

set +e
output="$(scripts/dev.sh 2>&1)"
status="$?"
set -e

if [[ "$status" -ne 75 ]]; then
  printf 'expected duplicate dev launcher to exit 75, got %s\n%s\n' "$status" "$output" >&2
  exit 1
fi

if [[ "$output" != *"already running"* ]]; then
  printf 'expected duplicate launcher message, got:\n%s\n' "$output" >&2
  exit 1
fi

printf 'dev launcher lock ok\n'
