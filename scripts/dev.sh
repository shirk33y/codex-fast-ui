#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

port="${CODEX_FAST_UI_PORT:-8766}"
addr="${CODEX_FAST_UI_ADDR:-127.0.0.1}"

is_self_or_parent() {
  local pid="$1"
  while [[ -n "${pid:-}" && "$pid" != "0" ]]; do
    [[ "$pid" == "$$" ]] && return 0
    pid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
  done
  return 1
}

find_repo_dx_serve() {
  while read -r pid comm args; do
    [[ -n "${pid:-}" ]] || continue
    [[ "$comm" == "dx" || "$comm" == "dioxus" ]] || continue
    [[ " $args " == *" serve "* ]] || continue
    is_self_or_parent "$pid" && continue

    cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
    [[ "$cwd" == "$repo_root" ]] || continue
    printf '%s %s\n' "$pid" "$args"
  done < <(ps -eo pid=,comm=,args=)
}

stop_stale_servers() {
  local found=0
  while read -r pid command; do
    [[ -n "${pid:-}" ]] || continue
    printf 'stopping stale dioxus server pid=%s cmd=%s\n' "$pid" "$command"
    kill "$pid" 2>/dev/null || true
    found=1
  done < <(find_repo_dx_serve)

  if [[ "$found" -eq 1 ]]; then
    sleep 1
  fi

  while read -r pid command; do
    [[ -n "${pid:-}" ]] || continue
    printf 'force-stopping stale dioxus server pid=%s cmd=%s\n' "$pid" "$command"
    kill -9 "$pid" 2>/dev/null || true
  done < <(find_repo_dx_serve)
}

stop_stale_servers

exec dx serve \
  --platform web \
  --port "$port" \
  --addr "$addr" \
  --open false \
  --hot-reload true \
  --hot-patch false \
  --interactive false
