#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

target="x86_64-unknown-linux-musl"
bin_name="codex-fast-ui"
artifact_dir="${CODEX_FAST_UI_EXECUTABLE_DIR:-dist/executable}"
artifact_name="${CODEX_FAST_UI_EXECUTABLE_NAME:-${bin_name}-linux64-musl}"
artifact_path="${artifact_dir}/${artifact_name}"

if [[ "$(uname -s)" != "Linux" ]]; then
  printf 'error: linux64 executable builds must run on Linux\n' >&2
  exit 1
fi

if [[ "$(uname -m)" != "x86_64" ]]; then
  printf 'error: linux64 executable builds must run on x86_64; got %s\n' "$(uname -m)" >&2
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  printf 'error: cargo is required\n' >&2
  exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
  printf 'error: rustup is required to verify target %s\n' "$target" >&2
  exit 1
fi

if ! rustup target list --installed | grep -Fxq "$target"; then
  printf 'installing rust target: %s\n' "$target"
  rustup target add "$target"
fi

scripts/build-tailwind.sh
cargo build --release --target "$target" --no-default-features --features native

mkdir -p "$artifact_dir"
install -m 0755 "target/${target}/release/${bin_name}" "$artifact_path"

if command -v sha256sum >/dev/null 2>&1; then
  sha256sum "$artifact_path" >"${artifact_path}.sha256"
fi

printf 'built executable: %s\n' "$artifact_path"
