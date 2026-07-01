#!/usr/bin/env bash
# DESCRIPTION: Stop stale Dioxus dev servers whose cwd is this repository.
# USAGE: .agents/scripts/0042-stop-stale-dioxus.sh
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
found=0

is_self_or_parent() {
  local pid="$1"
  while [[ -n "${pid:-}" && "$pid" != "0" ]]; do
    [[ "$pid" == "$$" ]] && return 0
    pid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
  done
  return 1
}

find_dx_serve() {
  ps -eo pid=,comm=,args= |
    awk '($2 == "dx" || $2 == "dioxus") && $0 ~ /(^| )serve( |$)/ {print $1, substr($0, index($0,$3))}'
}

while read -r pid command; do
  [[ -n "${pid:-}" ]] || continue
  is_self_or_parent "$pid" && continue
  cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
  if [[ "$cwd" == "$repo_root" ]]; then
    printf 'stopping stale dioxus server pid=%s cmd=%s\n' "$pid" "$command"
    kill "$pid" 2>/dev/null || true
    found=1
  fi
done < <(find_dx_serve)

if [[ "$found" -eq 1 ]]; then
  sleep 1
fi

while read -r pid command; do
  [[ -n "${pid:-}" ]] || continue
  is_self_or_parent "$pid" && continue
  cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
  if [[ "$cwd" == "$repo_root" ]]; then
    printf 'force-stopping stale dioxus server pid=%s cmd=%s\n' "$pid" "$command"
    kill -9 "$pid" 2>/dev/null || true
  fi
done < <(find_dx_serve)
