#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

mkdir -p .tmp

bash -n scripts/dev.sh
bash -n scripts/stop-stale-dioxus.sh
bash -n .agents/scripts/0042-stop-stale-dioxus.sh

exec 9>".tmp/dev.lock"
if ! flock -n 9; then
  printf 'dev lock already held; checking duplicate launch path\n'
else
  printf 'dev lock held by test; checking duplicate launch path\n'
fi

set +e
output="$(scripts/dev.sh 2>&1)"
status="$?"
set -e

if [[ "$status" -ne 75 ]]; then
  printf 'expected duplicate dev launcher to exit 75, got %s\n%s\n' "$status" "$output" >&2
  exit 1
fi

if [[ "$output" != *"already running"* ]]; then
  printf 'expected duplicate launcher message, got:\n%s\n' "$output" >&2
  exit 1
fi

watchdog_dir=".tmp/dev-launcher-watchdog"
rm -rf "$watchdog_dir"
mkdir -p "$watchdog_dir/scripts" "$watchdog_dir/.tmp" "$watchdog_dir/bin"
cp scripts/dev.sh "$watchdog_dir/scripts/dev.sh"
chmod +x "$watchdog_dir/scripts/dev.sh"

cat >"$watchdog_dir/scripts/build-tailwind.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
EOF
chmod +x "$watchdog_dir/scripts/build-tailwind.sh"

cat >"$watchdog_dir/scripts/stop-stale-dioxus.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
EOF
chmod +x "$watchdog_dir/scripts/stop-stale-dioxus.sh"

cat >"$watchdog_dir/scripts/app-server.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
case "${1:-}" in
  health | status | start | stop)
    exit 0
    ;;
  *)
    exit 2
    ;;
esac
EOF
chmod +x "$watchdog_dir/scripts/app-server.sh"

cat >"$watchdog_dir/bin/dx" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
count_file=".tmp/dx-count"
count="$(cat "$count_file" 2>/dev/null || printf '0')"
count="$((count + 1))"
printf '%s\n' "$count" >"$count_file"
case "${FAKE_DX_MODE:-recover}" in
  recover)
    if [[ "$count" -lt 2 ]]; then
      exit 42
    fi
    exit 0
    ;;
  fail)
    exit 42
    ;;
  *)
    exit 2
    ;;
esac
EOF
chmod +x "$watchdog_dir/bin/dx"

set +e
watchdog_output="$(
  cd "$watchdog_dir" &&
    PATH="$PWD/bin:$PATH" \
    CODEX_FAST_UI_WATCHDOG_DELAY=1 \
    CODEX_FAST_UI_WATCHDOG_MAX_DELAY=2 \
    CODEX_FAST_UI_WATCHDOG_FAST_WINDOW=60 \
    CODEX_FAST_UI_WATCHDOG_MAX_FAST_RESTARTS=3 \
    scripts/dev.sh web
)"
watchdog_status="$?"
set -e

if [[ "$watchdog_status" -ne 0 ]]; then
  printf 'expected watchdog recovery to exit 0, got %s\n%s\n' "$watchdog_status" "$watchdog_output" >&2
  exit 1
fi

if [[ "$watchdog_output" != *"process crashed status=42"* || "$watchdog_output" != *"restarting in 1s"* ]]; then
  printf 'expected watchdog crash/restart output, got:\n%s\n' "$watchdog_output" >&2
  exit 1
fi

rm -f "$watchdog_dir/.tmp/dx-count"
set +e
circuit_output="$(
  cd "$watchdog_dir" &&
    PATH="$PWD/bin:$PATH" \
    FAKE_DX_MODE=fail \
    CODEX_FAST_UI_WATCHDOG_DELAY=0 \
    CODEX_FAST_UI_WATCHDOG_MAX_DELAY=1 \
    CODEX_FAST_UI_WATCHDOG_FAST_WINDOW=60 \
    CODEX_FAST_UI_WATCHDOG_MAX_FAST_RESTARTS=2 \
    scripts/dev.sh web
)"
circuit_status="$?"
set -e

if [[ "$circuit_status" -ne 42 ]]; then
  printf 'expected watchdog circuit breaker to exit 42, got %s\n%s\n' "$circuit_status" "$circuit_output" >&2
  exit 1
fi

if [[ "$circuit_output" != *"circuit breaker open after 2 fast crashes"* ]]; then
  printf 'expected watchdog circuit breaker output, got:\n%s\n' "$circuit_output" >&2
  exit 1
fi

rm -rf "$watchdog_dir"

printf 'dev launcher lock ok\n'
printf 'dev launcher watchdog ok\n'
