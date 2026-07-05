#!/usr/bin/env bash
# DESCRIPTION: Compatibility wrapper for the promoted stale Dioxus stopper.
# USAGE: .agents/scripts/0042-stop-stale-dioxus.sh
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
exec "$repo_root/scripts/stop-stale-dioxus.sh" "$@"
