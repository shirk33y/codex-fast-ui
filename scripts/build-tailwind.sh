#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

mkdir -p public
npx --yes @tailwindcss/cli@4.3.2 \
  -i public/tailwind.css \
  -o public/tailwind.generated.css \
  --minify
