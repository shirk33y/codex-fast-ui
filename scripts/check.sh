#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

scripts/build-tailwind.sh
scripts/dev-launcher-test.sh
bash -n scripts/logs.sh
bash -n scripts/health.sh
cargo fmt -- --check
cargo clippy --all-targets
cargo test
if [[ "${CODEX_FAST_UI_RUN_E2E:-}" == "1" ]]; then
  scripts/e2e/live-submit-refresh.sh
else
  printf 'skipping browser e2e; set CODEX_FAST_UI_RUN_E2E=1 to run it\n'
fi
