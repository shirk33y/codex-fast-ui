#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

host="${CODEX_FAST_UI_HEALTH_HOST:-${CODEX_FAST_UI_DEPLOY_HOST:-root@cloudlab1}}"
service_name="${CODEX_FAST_UI_SERVICE_NAME:-codex-fast-ui}"
unit="${CODEX_FAST_UI_HEALTH_UNIT:-${service_name}.service}"
app_server_port="${CODEX_APP_SERVER_PORT:-4500}"
remote_bin="${CODEX_FAST_UI_REMOTE_BIN:-/opt/codex-fast-ui/bin/codex}"
remote_server="${CODEX_FAST_UI_REMOTE_SERVER:-/opt/codex-fast-ui/web/server}"

usage() {
  cat <<'EOF'
usage: scripts/health.sh [--host user@host] [--unit unit]

Defaults:
  host: root@cloudlab1
  unit: codex-fast-ui.service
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
    --)
      shift
      break
      ;;
    *)
      printf 'error: unknown argument: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

exec ssh "$host" bash -s -- "$unit" "$app_server_port" "$remote_bin" "$remote_server" <<'EOF'
set -euo pipefail

unit="$1"
app_server_port="$2"
remote_bin="$3"
remote_server="$4"

if ! systemctl is-active --quiet "$unit"; then
  systemctl status --no-pager "$unit" >&2
  exit 1
fi

if [[ ! -x "$remote_bin" ]]; then
  printf 'missing executable: %s\n' "$remote_bin" >&2
  exit 1
fi

if [[ ! -x "$remote_server" ]]; then
  printf 'missing executable: %s\n' "$remote_server" >&2
  exit 1
fi

curl -fsS "http://127.0.0.1:${app_server_port}/readyz" >/dev/null
curl -fsS "http://127.0.0.1:${app_server_port}/healthz" >/dev/null
printf 'health ok: %s on %s\n' "$unit" "$(hostname -f 2>/dev/null || hostname)"
EOF
