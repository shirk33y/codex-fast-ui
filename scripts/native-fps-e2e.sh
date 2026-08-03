#!/usr/bin/env bash
# DESCRIPTION: Drive the native Blitz UI internally and measure completed scroll frames without desktop input injection.
# USAGE: scripts/native-fps-e2e.sh (--diagnostic | --min-average-fps FPS) [--release] [--duration SECONDS] [--update-screenshot]
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

profile="debug"
duration=6
min_average_fps=""
diagnostic=false
update_screenshot=false
app_server_port="${CODEX_FAST_UI_NATIVE_FPS_APP_SERVER_PORT:-10111}"

usage() {
  printf 'usage: %s (--diagnostic | --min-average-fps FPS) [--release] [--duration SECONDS] [--update-screenshot]\n' "$0" >&2
}

while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --release)
      profile="release"
      ;;
    --duration)
      [[ "$#" -ge 2 ]] || { usage; exit 2; }
      duration="$2"
      shift
      ;;
    --diagnostic)
      diagnostic=true
      ;;
    --update-screenshot)
      update_screenshot=true
      ;;
    --min-average-fps)
      [[ "$#" -ge 2 ]] || { usage; exit 2; }
      min_average_fps="$2"
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      usage
      exit 2
      ;;
  esac
  shift
done

[[ "$duration" =~ ^[1-9][0-9]*$ ]] || { printf 'duration must be a positive integer\n' >&2; exit 2; }
if [[ -n "$min_average_fps" ]] && ! [[ "$min_average_fps" =~ ^[0-9]+([.][0-9]+)?$ ]]; then
  printf 'min-average-fps must be a non-negative number\n' >&2
  exit 2
fi
if [[ "$diagnostic" == true && -n "$min_average_fps" ]]; then
  printf 'choose either --diagnostic or --min-average-fps\n' >&2
  exit 2
fi
if [[ "$diagnostic" == false && -z "$min_average_fps" ]]; then
  usage
  exit 2
fi

for command_name in cargo journalctl jq python3 qdbus rg spectacle ss; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'missing required command: %s\n' "$command_name" >&2
    exit 1
  }
done
if ss -ltn "( sport = :$app_server_port )" | tail -n +2 | rg -q .; then
  printf 'test app-server port %s is occupied\n' "$app_server_port" >&2
  exit 1
fi

run_id="$(date -u +%Y%m%dT%H%M%S)-$$"
artifact_dir="$repo_root/.agents/artifacts/0198-native-blitz-fps-e2e/$profile-$run_id"
mkdir -p "$artifact_dir"

build_log="$artifact_dir/build.log"
fake_log="$artifact_dir/fake-app-server.log"
app_log="$artifact_dir/native-app.log"
input_log="$artifact_dir/interactions.log"
summary_json="$artifact_dir/summary.json"
frame_log="$artifact_dir/frame-times.log"
scroll_marker="$artifact_dir/scroll-marker-armed"
screenshot_done_marker="$artifact_dir/screenshot-captured"
native_screenshot="$artifact_dir/native-thread-desktop.png"
screenshot_report="$artifact_dir/screenshot-diff.json"
native_screenshot_baseline="$repo_root/screenshots/native-thread-desktop.png"
window_title="codex-fast-ui native fps e2e $run_id"
kwin_plugin="codex-fast-ui-native-fps-e2e"
kwin_script_loaded=false

fake_pid=""
app_pid=""
cleanup() {
  if [[ "$kwin_script_loaded" == true ]]; then
    qdbus org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript "$kwin_plugin" >/dev/null 2>&1 || true
  fi
  if [[ -n "$app_pid" ]] && kill -0 "$app_pid" 2>/dev/null; then
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  if [[ -n "$fake_pid" ]] && kill -0 "$fake_pid" 2>/dev/null; then
    kill "$fake_pid" 2>/dev/null || true
    wait "$fake_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

build_args=(build --no-default-features --features native-fps-e2e)
binary="$repo_root/target/debug/codex-fast-ui"
if [[ "$profile" == "release" ]]; then
  build_args+=(--release)
  binary="$repo_root/target/release/codex-fast-ui"
fi

printf 'native-fps: building %s profile\n' "$profile"
if ! scripts/build-tailwind.sh >"$build_log" 2>&1; then
  tail -n 80 "$build_log" >&2
  exit 1
fi
if ! cargo "${build_args[@]}" >>"$build_log" 2>&1; then
  tail -n 80 "$build_log" >&2
  exit 1
fi

scripts/e2e/fake-live-submit-app-server.py 127.0.0.1 "$app_server_port" >"$fake_log" 2>&1 &
fake_pid="$!"
for _ in {1..50}; do
  if ! kill -0 "$fake_pid" 2>/dev/null; then
    tail -n 80 "$fake_log" >&2
    exit 1
  fi
  rg -q 'fake app-server listening' "$fake_log" && break
  sleep 0.1
done
rg -q 'fake app-server listening' "$fake_log" || {
  printf 'fake app-server did not become ready\n' >&2
  exit 1
}

CODEX_APP_SERVER_WS="ws://127.0.0.1:$app_server_port" \
CODEX_FAST_UI_NATIVE_E2E_SCROLL_MARKER="$scroll_marker" \
CODEX_FAST_UI_NATIVE_E2E_SCREENSHOT_DONE_MARKER="$screenshot_done_marker" \
CODEX_FAST_UI_WINDOW_TITLE="$window_title" \
RUST_LOG="warn" \
"$binary" >"$app_log" 2>&1 &
app_pid="$!"

for _ in {1..80}; do
  if ! kill -0 "$app_pid" 2>/dev/null; then
    tail -n 100 "$app_log" >&2
    exit 1
  fi
  rg -q 'thread/read .*thread-alpha-e2e' "$fake_log" && break
  sleep 0.1
done
rg -q 'thread/read .*thread-alpha-e2e' "$fake_log" || {
  printf 'native UI did not load the isolated e2e thread\n' >&2
  exit 1
}

journal_since="$(date --iso-8601=seconds)"
qdbus org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript "$kwin_plugin" >/dev/null 2>&1 || true
qdbus org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript \
  "$repo_root/scripts/e2e/activate-native-fps-window.js" "$kwin_plugin" >/dev/null
kwin_script_loaded=true
qdbus org.kde.KWin /Scripting org.kde.kwin.Scripting.start >/dev/null
for _ in {1..40}; do
  if journalctl --user -b --since "$journal_since" --no-pager 2>/dev/null \
    | rg -Fq "native-fps-e2e activated caption=$window_title pid=$app_pid"; then
    break
  fi
  sleep 0.1
done
activation_line="$(journalctl --user -b --since "$journal_since" --no-pager 2>/dev/null \
  | rg -F "native-fps-e2e activated caption=$window_title pid=$app_pid" | tail -n 1)"
[[ -n "$activation_line" ]] || {
  printf 'KWin did not confirm activation of %s\n' "$window_title" >&2
  exit 1
}
qdbus org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript "$kwin_plugin" >/dev/null
kwin_script_loaded=false

printf 'window-title=%s\n' "$window_title" >"$input_log"
touch "$scroll_marker"
for _ in {1..50}; do
  rg -q 'native e2e autoscroll restored bottom' "$app_log" && break
  sleep 0.1
done
rg -q 'native e2e autoscroll initial bottom' "$app_log" || {
  printf 'autoscroll assertion failed: initial history did not reach bottom\n' >&2
  exit 1
}
rg -q 'native e2e autoscroll held user position' "$app_log" || {
  printf 'autoscroll assertion failed: content update moved a user-scrolled thread\n' >&2
  exit 1
}
rg -q 'native e2e autoscroll restored bottom' "$app_log" || {
  printf 'autoscroll assertion failed: scroll-to-bottom did not restore the bottom\n' >&2
  exit 1
}
spectacle --background --nonotify --activewindow --no-decoration --no-shadow \
  --output "$native_screenshot"
[[ -s "$native_screenshot" ]] || {
  printf 'native screenshot was not created\n' >&2
  exit 1
}
if [[ "$update_screenshot" == true ]]; then
  cp "$native_screenshot" "$native_screenshot_baseline"
elif [[ -f "$native_screenshot_baseline" ]]; then
  python3 scripts/visual-diff.py "$native_screenshot_baseline" "$native_screenshot" >"$screenshot_report"
  jq -e '.verdict != "layout-or-content-risk"' "$screenshot_report" >/dev/null || {
    cat "$screenshot_report" >&2
    printf 'native screenshot differs in layout or content\n' >&2
    exit 1
  }
else
  printf 'native screenshot baseline missing; run with --update-screenshot\n' >&2
  exit 1
fi
touch "$screenshot_done_marker"
for _ in {1..50}; do
  rg -q 'native e2e scroll observed' "$app_log" && break
  sleep 0.1
done
rg -q 'native e2e scroll observed' "$app_log" || {
  printf 'scroll assertion failed: native document offset did not change\n' >&2
  exit 1
}
printf 'scroll-assert document-offset-changed\n' >>"$input_log"
printf 'autoscroll-assert initial-bottom user-position-held restored-bottom\n' >>"$input_log"
printf 'native-screenshot=%s\n' "$native_screenshot" >>"$input_log"

sleep 0.2
measurement_start_ns="$(date +%s%N)"
measurement_start_offset="$(wc -c <"$app_log")"
printf 'measurement-start ns=%s offset=%s\n' "$measurement_start_ns" "$measurement_start_offset" >>"$input_log"

printf 'native-scroll-driver internal cadence-ms=8 delta-px=48\n' >>"$input_log"
sleep "$duration"

measurement_stop_ns="$(date +%s%N)"
sleep 0.2
measurement_stop_offset="$(wc -c <"$app_log")"
printf 'measurement-stop ns=%s offset=%s\n' "$measurement_stop_ns" "$measurement_stop_offset" >>"$input_log"
dd if="$app_log" of="$frame_log" bs=1 skip="$measurement_start_offset" \
  count="$((measurement_stop_offset - measurement_start_offset))" status=none
cleanup
trap - EXIT INT TERM

if rg -n 'panicked at|AlreadyBorrowed|RuntimeError|unreachable executed' "$app_log" >/dev/null 2>&1; then
  rg -n 'panicked at|AlreadyBorrowed|RuntimeError|unreachable executed' "$app_log" >&2
  exit 1
fi

summary_args=("$frame_log" --frame-log-duration-ns "$((measurement_stop_ns - measurement_start_ns))" --output "$summary_json" --app-log "$app_log")
if [[ -n "$min_average_fps" ]]; then
  summary_args+=(--min-average-fps "$min_average_fps" --max-vello-nan-warnings 0)
fi
python3 scripts/e2e/summarize-mangohud.py "${summary_args[@]}"
if [[ "$diagnostic" == true ]]; then
  printf 'native-fps: diagnostic mode; no regression threshold applied\n'
fi
printf 'native-fps: artifacts %s\n' "$artifact_dir"
