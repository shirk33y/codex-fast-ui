#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

bin_name="codex-fast-ui"
artifact_dir="${CODEX_FAST_UI_EXECUTABLE_DIR:-dist/executable}"
artifact_name="${CODEX_FAST_UI_EXECUTABLE_NAME:-${bin_name}-linux64-musl}"
artifact_path="${artifact_dir}/${artifact_name}"
publish_dir="${CODEX_FAST_UI_PUBLISH_DIR:-${HOME}/.local/bin}"
publish_path="${CODEX_FAST_UI_PUBLISH_PATH:-${publish_dir}/${bin_name}}"

scripts/build-executable.sh

mkdir -p "$(dirname "$publish_path")"
install -m 0755 "$artifact_path" "$publish_path"

printf 'published executable: %s\n' "$publish_path"
