#!/usr/bin/env bash
#DESCRIPTION: Capture a URL's DOM with agent-browser and write a selected element's outerHTML.
#USAGE: .agents/scripts/0035-capture-url-dom.sh --url URL --out PATH [--selector CSS] [--wait SECONDS]
set -euo pipefail

URL=""
OUT_PATH=""
SELECTOR="main"
WAIT_SECONDS="5"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --url)
      URL="$2"
      shift 2
      ;;
    --out)
      OUT_PATH="$2"
      shift 2
      ;;
    --selector)
      SELECTOR="$2"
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

if [[ -z "$URL" || -z "$OUT_PATH" ]]; then
  echo "usage: .agents/scripts/0035-capture-url-dom.sh --url URL --out PATH [--selector CSS] [--wait SECONDS]" >&2
  exit 2
fi

mkdir -p "$(dirname "$OUT_PATH")"
agent-browser open "$URL" >/dev/null
agent-browser wait --load networkidle >/dev/null || true
sleep "$WAIT_SECONDS"

SELECTOR_JSON="$(node -e 'console.log(JSON.stringify(process.argv[1]))' "$SELECTOR")"
RAW_PATH="${OUT_PATH%.*}.raw.txt"
agent-browser eval "(() => {
    const el = document.querySelector($SELECTOR_JSON) || document.body;
    return el.outerHTML;
  })()" > "$RAW_PATH"

RAW_PATH="$RAW_PATH" OUT_PATH="$OUT_PATH" node - <<'NODE'
const fs = require("node:fs");
let html = fs.readFileSync(process.env.RAW_PATH, "utf8");
try {
  html = JSON.parse(html);
} catch {}
fs.writeFileSync(process.env.OUT_PATH, html);
console.log(JSON.stringify({
  out: process.env.OUT_PATH,
  bytes: Buffer.byteLength(html),
  labels: {
    ran: (html.match(/Ran:/g) || []).length,
    workedFor: (html.match(/Worked for/g) || []).length,
    fileChange: (html.match(/Created|Edited|File changes/g) || []).length,
    raw: (html.match(/Raw|event|developer/g) || []).length
  }
}, null, 2));
NODE
