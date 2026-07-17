#!/usr/bin/env bash
# DESCRIPTION: Run Chromium E2E exclusively, after removing only orphaned E2E state.
# USAGE: scripts/run-e2e-locked.sh BUNDLE_DIR CARGO_ARGUMENT...
set -euo pipefail

bundle_dir="${1:?missing E2E bundle directory}"
shift
root="$(git rev-parse --show-toplevel)"
lock_file="$root/target/dx-test/chromiumoxide-e2e.lock"

exec 9>"$lock_file"
if ! flock -n 9; then
  echo "another Chromium E2E run is active; wait for it to finish" >&2
  exit 75
fi

"$root/scripts/stop-stale-e2e.sh"
export CODEX_FAST_UI_E2E_BUNDLE_DIR="$bundle_dir"
exec cargo "$@"
