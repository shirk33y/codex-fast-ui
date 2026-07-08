#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

mkdir -p .tmp

bash -n scripts/dev.sh
bash -n scripts/stop-stale-dioxus.sh
bash -n .agents/scripts/0042-stop-stale-dioxus.sh

lock_test_dir=".tmp/dev-launcher-lock"
rm -rf "$lock_test_dir"
mkdir -p "$lock_test_dir/scripts" "$lock_test_dir/.tmp"
cp scripts/dev.sh "$lock_test_dir/scripts/dev.sh"
cp scripts/stop-stale-dioxus.sh "$lock_test_dir/scripts/stop-stale-dioxus.sh"
chmod +x "$lock_test_dir/scripts/dev.sh" "$lock_test_dir/scripts/stop-stale-dioxus.sh"

cat >"$lock_test_dir/scripts/build-tailwind.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
EOF
chmod +x "$lock_test_dir/scripts/build-tailwind.sh"

cat >"$lock_test_dir/scripts/app-server.sh" <<'EOF'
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
chmod +x "$lock_test_dir/scripts/app-server.sh"

rm -f "$lock_test_dir/.tmp/dev-lock-holder-ready"
mkdir -p "$lock_test_dir/target/dx-dev/dx/codex-fast-ui/debug/web"
cat >"$lock_test_dir/target/dx-dev/dx/codex-fast-ui/debug/web/server-stale-test" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
trap 'exit 0' TERM INT
while true; do
  sleep 1 &
  wait "$!" || true
done
EOF
chmod +x "$lock_test_dir/target/dx-dev/dx/codex-fast-ui/debug/web/server-stale-test"
"$repo_root/$lock_test_dir/target/dx-dev/dx/codex-fast-ui/debug/web/server-stale-test" &
generated_server_pid="$!"
bash -c '
  set -euo pipefail
  cd "$1"
  trap "exit 0" TERM INT
  exec 8>.tmp/dev.lock
  flock -n 8
  printf ready >.tmp/dev-lock-holder-ready
  while true; do
    sleep 1 &
    wait "$!" || true
  done
' bash "$repo_root/$lock_test_dir" &
lock_holder_pid="$!"

cleanup_lock_holder() {
  kill "$lock_holder_pid" 2>/dev/null || true
  wait "$lock_holder_pid" 2>/dev/null || true
  kill "$generated_server_pid" 2>/dev/null || true
  wait "$generated_server_pid" 2>/dev/null || true
  rm -rf "$lock_test_dir"
}
trap cleanup_lock_holder EXIT

for _ in {1..50}; do
  [[ -f "$lock_test_dir/.tmp/dev-lock-holder-ready" ]] && break
  sleep 0.1
done

if [[ ! -f "$lock_test_dir/.tmp/dev-lock-holder-ready" ]]; then
  printf 'expected test lock holder to start\n' >&2
  exit 1
fi

printf 'dev lock held by test process; checking duplicate launch path\n'

set +e
output="$(cd "$lock_test_dir" && CODEX_FAST_UI_PORT=10110 timeout 5 scripts/dev.sh web 2>&1)"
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

if [[ "$output" != *"scripts/stop-stale-dioxus.sh --dev"* ]]; then
  printf 'expected promoted stop script path, got:\n%s\n' "$output" >&2
  exit 1
fi

(cd "$lock_test_dir" && scripts/stop-stale-dioxus.sh --dev)
for _ in {1..50}; do
  if ! kill -0 "$lock_holder_pid" 2>/dev/null; then
    break
  fi
  sleep 0.1
done

if kill -0 "$lock_holder_pid" 2>/dev/null; then
  kill "$lock_holder_pid" 2>/dev/null || true
  wait "$lock_holder_pid" 2>/dev/null || true
  printf 'expected stop-stale-dioxus to stop dev lock holder\n' >&2
  exit 1
fi
wait "$lock_holder_pid" 2>/dev/null || true

for _ in {1..50}; do
  if ! kill -0 "$generated_server_pid" 2>/dev/null; then
    break
  fi
  sleep 0.1
done

if kill -0 "$generated_server_pid" 2>/dev/null; then
  kill "$generated_server_pid" 2>/dev/null || true
  wait "$generated_server_pid" 2>/dev/null || true
  printf 'expected stop-stale-dioxus to stop generated dioxus server\n' >&2
  exit 1
fi
wait "$generated_server_pid" 2>/dev/null || true
rm -rf "$lock_test_dir"
trap - EXIT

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
printf '%s\n' "$*" >.tmp/dx-last-args
printf '%s\n' "${CODEX_APP_SERVER_WS:-}" >.tmp/dx-last-ws
printf '%s\n' "${CARGO_TARGET_DIR:-}" >.tmp/dx-last-target
printf '%s\n' "${CARGO_BUILD_TARGET_DIR:-}" >.tmp/dx-last-build-target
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
    CODEX_FAST_UI_PORT=10110 \
    CODEX_FAST_UI_DX_SESSION_CACHE=.tmp/dev-launcher-dx-session-cache \
    CODEX_FAST_UI_DX_TARGET_DIR=target/dx-test/dev-launcher \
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

dx_args="$(cat "$watchdog_dir/.tmp/dx-last-args")"
if [[ "$dx_args" != *"--watch true"* || "$dx_args" != *"--session-cache-dir .tmp/dev-launcher-dx-session-cache"* ]]; then
  printf 'expected dx serve to use watch and session cache, got:\n%s\n' "$dx_args" >&2
  exit 1
fi

dx_target="$(cat "$watchdog_dir/.tmp/dx-last-target")"
dx_build_target="$(cat "$watchdog_dir/.tmp/dx-last-build-target")"
if [[ "$dx_target" != "target/dx-test/dev-launcher" || "$dx_build_target" != "target/dx-test/dev-launcher" ]]; then
  printf 'expected isolated dx target dir, got CARGO_TARGET_DIR=%s CARGO_BUILD_TARGET_DIR=%s\n' "$dx_target" "$dx_build_target" >&2
  exit 1
fi

dx_ws="$(cat "$watchdog_dir/.tmp/dx-last-ws")"
if [[ "$dx_ws" != "ws://127.0.0.1:4500" ]]; then
  printf 'expected dx serve to receive app-server ws url, got: %s\n' "$dx_ws" >&2
  exit 1
fi

rm -f "$watchdog_dir/.tmp/dx-count"
persistent_output_file=".tmp/persistent-output"
set +e
(
  cd "$watchdog_dir" &&
    PATH="$PWD/bin:$PATH" \
    FAKE_DX_MODE=fail \
    CODEX_FAST_UI_WATCHDOG_DELAY=0 \
    CODEX_FAST_UI_WATCHDOG_MAX_DELAY=1 \
    CODEX_FAST_UI_WATCHDOG_FAST_WINDOW=60 \
    CODEX_FAST_UI_WATCHDOG_MAX_FAST_RESTARTS=0 \
    CODEX_FAST_UI_PORT=10110 \
    CODEX_FAST_UI_DX_SESSION_CACHE=.tmp/dev-launcher-dx-session-cache \
    CODEX_FAST_UI_DX_TARGET_DIR=target/dx-test/dev-launcher \
    timeout --kill-after=1 2 scripts/dev.sh web >"$persistent_output_file" 2>&1
)
persistent_status="$?"
set -e
persistent_output="$(cat "$watchdog_dir/$persistent_output_file")"

if [[ "$persistent_status" -ne 124 && "$persistent_status" -ne 137 ]]; then
  printf 'expected default watchdog to keep retrying until timeout, got %s\n%s\n' "$persistent_status" "$persistent_output" >&2
  exit 1
fi

if [[ "$persistent_output" == *"circuit breaker open"* ]]; then
  printf 'default watchdog should not trip circuit breaker:\n%s\n' "$persistent_output" >&2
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
    CODEX_FAST_UI_PORT=10110 \
    CODEX_FAST_UI_DX_SESSION_CACHE=.tmp/dev-launcher-dx-session-cache \
    CODEX_FAST_UI_DX_TARGET_DIR=target/dx-test/dev-launcher \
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
printf 'stale dioxus stopper ok\n'
printf 'dev launcher watchdog ok\n'
