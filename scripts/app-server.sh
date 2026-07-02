#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

port="${CODEX_APP_SERVER_PORT:-4500}"
addr="${CODEX_APP_SERVER_ADDR:-127.0.0.1}"
url="ws://${addr}:${port}"
state_dir=".tmp"
pid_file="$state_dir/app-server.pid"
log_file="$state_dir/app-server.log"

mkdir -p "$state_dir"

health() {
  local readyz_url
  readyz_url="${url/#ws:/http:}"
  readyz_url="${readyz_url/#wss:/https:}/readyz"
  curl -fsS "$readyz_url" >/dev/null 2>&1
}

start() {
  if health; then
    printf 'app-server already healthy: %s\n' "$url"
    return 0
  fi

  if [[ -f "$pid_file" ]]; then
    if kill -0 "$(cat "$pid_file")" 2>/dev/null; then
      printf 'stopping unhealthy app-server pid=%s\n' "$(cat "$pid_file")"
      stop
    else
      rm -f "$pid_file"
    fi
  fi

  printf 'starting app-server: %s\n' "$url"
  codex app-server --listen "$url" > >(tee -a "$log_file") 2>&1 &
  pid="$!"
  printf '%s\n' "$pid" >"$pid_file"

  for _ in {1..60}; do
    if health; then
      printf 'app-server ready: %s\n' "$url"
      return 0
    fi
    if ! kill -0 "$pid" 2>/dev/null; then
      cat "$log_file" >&2
      rm -f "$pid_file"
      return 1
    fi
    sleep 1
  done

  cat "$log_file" >&2
  return 1
}

restart() {
  stop
  start
}

status() {
  if health; then
    if [[ -f "$pid_file" ]]; then
      printf 'app-server healthy: %s pid=%s\n' "$url" "$(cat "$pid_file")"
    else
      printf 'app-server healthy: %s\n' "$url"
    fi
    return 0
  fi

  if [[ -f "$pid_file" ]] && kill -0 "$(cat "$pid_file")" 2>/dev/null; then
    printf 'app-server running but unhealthy: %s pid=%s\n' "$url" "$(cat "$pid_file")"
    return 1
  fi

  printf 'app-server stopped: %s\n' "$url"
  return 1
}

stop() {
  if [[ ! -f "$pid_file" ]]; then
    return 0
  fi

  pid="$(cat "$pid_file")"
  if kill -0 "$pid" 2>/dev/null; then
    printf 'stopping app-server pid=%s\n' "$pid"
    kill "$pid" 2>/dev/null || true
    for _ in {1..10}; do
      if ! kill -0 "$pid" 2>/dev/null; then
        break
      fi
      sleep 1
    done
    if kill -0 "$pid" 2>/dev/null; then
      kill -9 "$pid" 2>/dev/null || true
    fi
  fi

  rm -f "$pid_file"
}

case "${1:-ensure}" in
  health)
    health
    ;;
  start)
    start
    ;;
  stop)
    stop
    ;;
  restart)
    restart
    ;;
  status)
    status
    ;;
  ensure)
    start
    ;;
  *)
    printf 'usage: %s {health|start|stop|restart|status|ensure}\n' "$0" >&2
    exit 2
    ;;
esac
