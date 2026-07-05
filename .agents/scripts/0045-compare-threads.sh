#!/usr/bin/env bash
#DESCRIPTION: Screenshot the same Codex thread in codex-web (reference) and fast-ui (ours) side by side.
#USAGE: .agents/scripts/0045-compare-threads.sh <thread-id> [--wait SECS] [--outdir DIR]
set -euo pipefail

THREAD_ID=""
WAIT_SECONDS="5"
OUTDIR=".agents/artifacts/compare"
CODEX_WEB="${CODEX_WEB_URL:-http://127.0.0.1:8214}"
FAST_UI="${CODEX_FAST_UI_URL:-http://127.0.0.1:${CODEX_FAST_UI_TEST_PORT:-10110}}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --wait) WAIT_SECONDS="$2"; shift 2 ;;
    --outdir) OUTDIR="$2"; shift 2 ;;
    --*) echo "unknown arg: $1" >&2; exit 2 ;;
    *) THREAD_ID="$1"; shift ;;
  esac
done

if [[ -z "$THREAD_ID" ]]; then
  echo "usage: $0 <thread-id> [--wait SECS] [--outdir DIR]" >&2
  exit 2
fi

mkdir -p "$OUTDIR"
STAMP="$(date +%Y%m%d-%H%M%S)"
SHORT="${THREAD_ID:0:8}"
WEB_PNG="$OUTDIR/${STAMP}-${SHORT}-codex-web.png"
UI_PNG="$OUTDIR/${STAMP}-${SHORT}-fast-ui.png"

cap() {
  local url="$1" out="$2" label="$3"
  echo "[$label] opening $url"
  agent-browser open "$url" >/dev/null
  agent-browser wait --load networkidle >/dev/null || true
  sleep "$WAIT_SECONDS"
  agent-browser screenshot --full "$out" >/dev/null
  echo "[$label] saved $out"
}

cap "$CODEX_WEB/thread/$THREAD_ID" "$WEB_PNG" "codex-web"
cap "$FAST_UI/?thread=$THREAD_ID"  "$UI_PNG"  "fast-ui"

if command -v magick >/dev/null 2>&1 || command -v convert >/dev/null 2>&1; then
  BIN="$(command -v magick || command -v convert)"
  SIDE="$OUTDIR/${STAMP}-${SHORT}-side-by-side.png"
  "$BIN" "$WEB_PNG" "$UI_PNG" +append "$SIDE" 2>/dev/null || true
  echo "side-by-side: $SIDE"
fi

cat <<JSON
{
  "thread": "$THREAD_ID",
  "codex_web": "$WEB_PNG",
  "fast_ui": "$UI_PNG"
}
JSON
