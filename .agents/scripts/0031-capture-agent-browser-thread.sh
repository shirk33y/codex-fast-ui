#!/usr/bin/env bash
#DESCRIPTION: Capture live Codex Desktop conversation DOM through codex-web using agent-browser.
#USAGE: .agents/scripts/0031-capture-agent-browser-thread.sh --thread-text TEXT --out PATH [--root URL] [--wait SECONDS]
set -euo pipefail

ROOT_URL="http://127.0.0.1:8214/"
THREAD_TEXT=""
OUT_PATH=""
WAIT_SECONDS="6"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --root)
      ROOT_URL="$2"
      shift 2
      ;;
    --thread-text)
      THREAD_TEXT="$2"
      shift 2
      ;;
    --out)
      OUT_PATH="$2"
      shift 2
      ;;
    --wait)
      WAIT_SECONDS="$2"
      shift 2
      ;;
    *)
      echo "unknown arg: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "$THREAD_TEXT" || -z "$OUT_PATH" ]]; then
  echo "usage: .agents/scripts/0031-capture-agent-browser-thread.sh --thread-text TEXT --out PATH [--root URL] [--wait SECONDS]" >&2
  exit 2
fi

SNAPSHOT_PATH="${OUT_PATH%.*}.snapshot.txt"
mkdir -p "$(dirname "$OUT_PATH")"

agent-browser open "$ROOT_URL" >/dev/null
agent-browser wait --load networkidle >/dev/null || true
sleep 2
agent-browser snapshot -i > "$SNAPSHOT_PATH"

set +e
REF="$(
  THREAD_TEXT="$THREAD_TEXT" SNAPSHOT_PATH="$SNAPSHOT_PATH" node - <<'NODE'
const fs = require("node:fs");
const text = process.env.THREAD_TEXT;
const snapshot = fs.readFileSync(process.env.SNAPSHOT_PATH, "utf8").split(/\r?\n/);
for (const line of snapshot) {
  if (!line.includes(text)) continue;
  const m = line.match(/\[ref=(e\d+)\]/);
  if (m) {
    console.log("@" + m[1]);
    process.exit(0);
  }
}
process.exit(1);
NODE
)"
REF_STATUS=$?
set -e

if [[ "$REF_STATUS" -ne 0 || -z "$REF" ]]; then
  echo "could not find thread ref for: $THREAD_TEXT" >&2
  echo "snapshot: $SNAPSHOT_PATH" >&2
  exit 1
fi

agent-browser click "$REF" >/dev/null
sleep "$WAIT_SECONDS"

RAW="$(
  agent-browser eval '(() => {
    const main = document.querySelector("main");
    const html = main ? main.outerHTML : document.body.outerHTML;
    return html;
  })()'
)"

RAW="$RAW" OUT_PATH="$OUT_PATH" node - <<'NODE'
const fs = require("node:fs");
const raw = process.env.RAW ?? "";
let html = raw;
try {
  html = JSON.parse(raw);
} catch {
  html = raw;
}
fs.writeFileSync(process.env.OUT_PATH, html);
console.log(JSON.stringify({
  out: process.env.OUT_PATH,
  bytes: Buffer.byteLength(html),
  workedFor: (html.match(/Worked for/g) || []).length,
  resourceCards: (html.match(/thread-resource|resource-card|Document ·/g) || []).length,
  diffRows: (html.match(/thread-diff|Review changes|Undo/g) || []).length
}, null, 2));
NODE
