#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

scripts/build-tailwind.sh
scripts/dev-launcher-test.sh
cargo fmt -- --check
cargo clippy --all-targets
cargo test
.agents/scripts/0063-live-submit-refresh-e2e.sh
scripts/native-smoke.sh
