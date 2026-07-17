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
  cargo test --features chromiumoxide-e2e --test e2e_chromiumoxide_live_submit -- --ignored --nocapture --test-threads=1
else
  printf 'skipping browser e2e; set CODEX_FAST_UI_RUN_E2E=1 to run it\n'
fi
if [[ "${CODEX_FAST_UI_RUN_VISUAL:-}" == "1" ]]; then
  scripts/check-visual-snapshots.sh
else
  printf 'skipping visual snapshots; set CODEX_FAST_UI_RUN_VISUAL=1 to run them\n'
fi
