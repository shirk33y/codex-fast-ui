#!/usr/bin/env bash
# DESCRIPTION: Stop orphaned Codex Fast UI Chromium E2E servers and browser caches.
# USAGE: scripts/stop-stale-e2e.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
pattern="^$root/target/dx-test/chromiumoxide-live-submit(-release)?/bundle/server$"
pids="$(pgrep -f "$pattern" || true)"

if [[ -n "$pids" ]]; then
  kill -TERM $pids 2>/dev/null || true
  sleep 1
  kill -KILL $pids 2>/dev/null || true
fi

"$root/scripts/clean-e2e-profiles.sh"
