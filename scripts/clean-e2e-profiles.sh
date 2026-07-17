#!/usr/bin/env bash
# DESCRIPTION: Remove Chromium profile caches while retaining E2E logs and failure evidence.
# USAGE: scripts/clean-e2e-profiles.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
legacy="$root/.agents/artifacts/0153-chromiumoxide-live-submit-rust-test"

if [[ -d "$legacy" ]]; then
  find "$legacy" -type d -name 'chrome-profile*' -prune -exec rm -rf {} +
fi

rm -rf "$root/target/dx-test/chromiumoxide-profiles"
