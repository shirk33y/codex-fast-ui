#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

scripts/build-tailwind.sh
cargo fmt -- --check
cargo clippy --all-targets
cargo test
scripts/native-smoke.sh
scripts/web-smoke.sh
scripts/web-layout-smoke.sh
