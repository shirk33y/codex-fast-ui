#!/usr/bin/env bash
# DESCRIPTION: Start a clean Dioxus web dev server for codex-fast-ui.
# USAGE: .agents/scripts/0044-start-dioxus-web.sh
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

"$repo_root/.agents/scripts/0042-stop-stale-dioxus.sh"
exec dx serve --platform web --port 8766 --hot-reload false
