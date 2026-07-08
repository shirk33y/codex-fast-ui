#!/usr/bin/env bash
# DESCRIPTION: Stop stale codex-fast-ui Dioxus test processes. Pass --dev for the interactive dev server.
# USAGE: scripts/stop-stale-dioxus.sh [--dev]
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
lock_file="$repo_root/.tmp/dev.lock"
pid_file="$repo_root/.tmp/dev.pid"
include_dev=0

for arg in "$@"; do
  case "$arg" in
    --dev)
      include_dev=1
      ;;
    -h|--help)
      sed -n '2,3p' "$0" | sed 's/^# //'
      exit 0
      ;;
    *)
      printf 'unknown argument: %s\n' "$arg" >&2
      exit 64
      ;;
  esac
done

default_dx_target="target/dx-test"
if [[ "$include_dev" -eq 1 ]]; then
  default_dx_target="target/dx-dev"
fi
dx_target_input="${CODEX_FAST_UI_DX_TARGET_DIR:-${CARGO_TARGET_DIR:-$default_dx_target}}"
dx_target_dir="$dx_target_input"
# Keep this only to clean up processes launched before the dx-dev/dx-test split.
legacy_dx_target_dir="$repo_root/target/dx"
found=0

case "$dx_target_dir" in
  /*) ;;
  *) dx_target_dir="$repo_root/$dx_target_dir" ;;
esac
dx_target_dir="$(readlink -m "$dx_target_dir" 2>/dev/null || printf '%s' "$dx_target_dir")"
legacy_dx_target_dir="$(readlink -m "$legacy_dx_target_dir" 2>/dev/null || printf '%s' "$legacy_dx_target_dir")"
dx_target_rel="$(realpath --relative-to="$repo_root" "$dx_target_dir" 2>/dev/null || true)"
legacy_dx_target_rel="$(realpath --relative-to="$repo_root" "$legacy_dx_target_dir" 2>/dev/null || true)"

is_self_or_ancestor() {
  local candidate="$1"
  local pid="$$"
  while [[ -n "${pid:-}" && "$pid" != "0" ]]; do
    [[ "$pid" == "$candidate" ]] && return 0
    pid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
  done
  return 1
}

process_command() {
  ps -o args= -p "$1" 2>/dev/null | sed 's/^[[:space:]]*//' || true
}

find_dx_serve() {
  ps -eo pid=,comm=,args= |
    awk '($2 == "dx" || $2 == "dioxus") && $0 ~ /(^| )serve( |$)/ {print $1, substr($0, index($0,$3))}'
}

find_dioxus_generated_servers() {
  local pid command cwd
  while read -r pid command; do
    [[ -n "${pid:-}" ]] || continue
    cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
    if [[ "$command" == *"$dx_target_dir/"*"/server-"* ]]; then
      printf '%s %s\n' "$pid" "$command"
    elif [[ "$include_dev" -eq 1 && "$command" == *"$legacy_dx_target_dir/"*"/server-"* ]]; then
      printf '%s %s\n' "$pid" "$command"
    elif [[ "$cwd" == "$repo_root" && -n "${dx_target_rel:-}" && "$dx_target_rel" != ..* && "$command" == *"$dx_target_rel/"*"/server-"* ]]; then
      printf '%s %s\n' "$pid" "$command"
    elif [[ "$include_dev" -eq 1 && "$cwd" == "$repo_root" && -n "${legacy_dx_target_rel:-}" && "$legacy_dx_target_rel" != ..* && "$command" == *"$legacy_dx_target_rel/"*"/server-"* ]]; then
      printf '%s %s\n' "$pid" "$command"
    elif [[ "$cwd" == "$repo_root" && "$dx_target_input" != /* && "$command" == *"$dx_target_input/"*"/server-"* ]]; then
      printf '%s %s\n' "$pid" "$command"
    fi
  done < <(ps -eo pid=,args=)
}

find_dev_lock_holders() {
  [[ -e "$lock_file" ]] || return 0

  if command -v fuser >/dev/null 2>&1; then
    (fuser "$lock_file" 2>/dev/null || true) | tr ' ' '\n' | awk 'NF {print}'
    return 0
  fi

  local fd pid target
  for fd in /proc/[0-9]*/fd/*; do
    target="$(readlink -f "$fd" 2>/dev/null || true)"
    [[ "$target" == "$lock_file" ]] || continue
    pid="${fd#/proc/}"
    printf '%s\n' "${pid%%/*}"
  done | sort -u
}

stop_pid() {
  local pid="$1"
  local label="$2"
  local command="$3"

  [[ -n "${pid:-}" ]] || return 0
  is_self_or_ancestor "$pid" && return 0
  kill -0 "$pid" 2>/dev/null || return 0
  printf 'stopping stale %s pid=%s cmd=%s\n' "$label" "$pid" "$command"
  kill "$pid" 2>/dev/null || true
  found=1
}

if [[ "$include_dev" -eq 1 ]]; then
  while read -r pid command; do
    [[ -n "${pid:-}" ]] || continue
    is_self_or_ancestor "$pid" && continue
    cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
    if [[ "$cwd" == "$repo_root" ]]; then
      stop_pid "$pid" "dioxus server" "$command"
    fi
  done < <(find_dx_serve)
fi

while read -r pid command; do
  [[ -n "${pid:-}" ]] || continue
  is_self_or_ancestor "$pid" && continue
  stop_pid "$pid" "dioxus generated server" "$command"
done < <(find_dioxus_generated_servers)

if [[ "$include_dev" -eq 1 ]]; then
  while read -r pid; do
    [[ -n "${pid:-}" ]] || continue
    stop_pid "$pid" "dev lock holder" "$(process_command "$pid")"
  done < <(find_dev_lock_holders)
fi

if [[ "$found" -eq 1 ]]; then
  sleep 1
fi

if [[ "$include_dev" -eq 1 ]]; then
  while read -r pid command; do
    [[ -n "${pid:-}" ]] || continue
    is_self_or_ancestor "$pid" && continue
    cwd="$(readlink -f "/proc/$pid/cwd" 2>/dev/null || true)"
    if [[ "$cwd" == "$repo_root" ]]; then
      printf 'force-stopping stale dioxus server pid=%s cmd=%s\n' "$pid" "$command"
      kill -9 "$pid" 2>/dev/null || true
    fi
  done < <(find_dx_serve)
fi

while read -r pid command; do
  [[ -n "${pid:-}" ]] || continue
  is_self_or_ancestor "$pid" && continue
  kill -0 "$pid" 2>/dev/null || continue
  printf 'force-stopping stale dioxus generated server pid=%s cmd=%s\n' "$pid" "$command"
  kill -9 "$pid" 2>/dev/null || true
done < <(find_dioxus_generated_servers)

if [[ "$include_dev" -eq 1 ]]; then
  while read -r pid; do
    [[ -n "${pid:-}" ]] || continue
    is_self_or_ancestor "$pid" && continue
    kill -0 "$pid" 2>/dev/null || continue
    printf 'force-stopping stale dev lock holder pid=%s cmd=%s\n' "$pid" "$(process_command "$pid")"
    kill -9 "$pid" 2>/dev/null || true
  done < <(find_dev_lock_holders)
fi

if [[ "$include_dev" -eq 1 && -f "$pid_file" ]]; then
  pid="$(cat "$pid_file" 2>/dev/null || true)"
  if [[ -z "${pid:-}" ]] || ! kill -0 "$pid" 2>/dev/null; then
    rm -f "$pid_file"
  fi
fi
