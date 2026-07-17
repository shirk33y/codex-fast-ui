#!/usr/bin/env bash
# DESCRIPTION: Regenerate committed visual baselines and reject unstaged snapshot changes.
# USAGE: scripts/check-visual-snapshots.sh
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

if [[ "${CODEX_FAST_UI_VISUAL_BUILD:-1}" == "1" ]]; then
  cargo xtask e2e --build-only
fi

cargo xtask e2e e2e_visual_baselines --no-build

if git ls-files --others --exclude-standard -- screenshots | grep -q .; then
  printf 'visual baselines are new; inspect and git add screenshots/ before committing\n' >&2
  exit 1
fi

if ! git diff --quiet -- screenshots; then
  printf 'visual baselines changed; inspect git diff -- screenshots and stage approved images\n' >&2
  exit 1
fi
