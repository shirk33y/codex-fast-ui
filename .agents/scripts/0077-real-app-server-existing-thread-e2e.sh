#!/usr/bin/env bash
# DESCRIPTION: Headless append check against a real running app-server/dev UI.
# USAGE: .agents/scripts/0077-real-app-server-existing-thread-e2e.sh <thread-id> [ui-url] # defaults to 127.0.0.1:10110

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "$repo_root"

node .agents/scripts/0078-real-app-server-existing-thread-e2e.mjs "$@"
