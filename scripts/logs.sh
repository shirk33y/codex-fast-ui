#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

host="${CODEX_FAST_UI_LOG_HOST:-${CODEX_FAST_UI_DEPLOY_HOST:-root@cloudlab1}}"
service_name="${CODEX_FAST_UI_SERVICE_NAME:-codex-fast-ui}"
unit="${CODEX_FAST_UI_LOG_UNIT:-${service_name}.service}"
since=""
priority=""
grep_pattern=""
tail_lines=""
follow=0

usage() {
  cat <<'EOF'
usage: scripts/logs.sh [--host user@host] [--unit unit] [--since value] [--priority level] [--grep pattern] [--follow] [--tail lines]

Defaults:
  host: root@cloudlab1
  unit: codex-fast-ui.service

Examples:
  scripts/logs.sh --since '10 min ago'
  scripts/logs.sh --follow --grep 'panic|error'
  scripts/logs.sh --host root@cloudlab1 --unit codex-fast-ui.service --priority err
EOF
}

while (($#)); do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --host)
      host="${2:?missing host after --host}"
      shift 2
      ;;
    --unit)
      unit="${2:?missing unit after --unit}"
      shift 2
      ;;
    --since)
      since="${2:?missing value after --since}"
      shift 2
      ;;
    --priority|-p)
      priority="${2:?missing value after --priority}"
      shift 2
      ;;
    --grep)
      grep_pattern="${2:?missing value after --grep}"
      shift 2
      ;;
    --tail|-n)
      tail_lines="${2:?missing value after --tail}"
      shift 2
      ;;
    --follow|-f)
      follow=1
      shift
      ;;
    *)
      printf 'error: unknown argument: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

remote_cmd="journalctl -u $(printf '%q' "$unit") -o short-iso-precise --no-pager"
if [[ -n "$since" ]]; then
  remote_cmd+=" --since $(printf '%q' "$since")"
fi
if [[ -n "$priority" ]]; then
  remote_cmd+=" -p $(printf '%q' "$priority")"
fi
if [[ -n "$grep_pattern" ]]; then
  remote_cmd+=" -g $(printf '%q' "$grep_pattern")"
fi
if [[ -n "$tail_lines" ]]; then
  remote_cmd+=" -n $(printf '%q' "$tail_lines")"
fi
if [[ "$follow" -eq 1 ]]; then
  remote_cmd+=" -f"
fi

exec ssh "$host" "$remote_cmd"
