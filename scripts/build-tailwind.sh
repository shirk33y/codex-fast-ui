#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

mkdir -p public
./node_modules/.bin/tailwindcss \
  -i public/tailwind.css \
  -o public/tailwind.generated.css \
  --minify
