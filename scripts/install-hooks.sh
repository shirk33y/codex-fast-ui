#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
hook_path="$repo_root/.git/hooks/pre-commit"

mkdir -p "$(dirname "$hook_path")"
cat >"$hook_path" <<'HOOK'
#!/usr/bin/env bash
set -euo pipefail

exec scripts/check.sh
HOOK
chmod +x "$hook_path"
printf 'installed %s\n' "$hook_path"
