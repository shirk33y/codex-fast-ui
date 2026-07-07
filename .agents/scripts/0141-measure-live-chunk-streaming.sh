#!/usr/bin/env bash
# DESCRIPTION: Measure whether live UI renders assistant response chunks before completion.
# USAGE: .agents/scripts/0141-measure-live-chunk-streaming.sh [url]

set -euo pipefail

url="${1:-http://localhost:10000/?thread=019f33e8-6345-7c40-bdff-bf53345a0b60}"
artifact_root=".agents/artifacts/0141-live-chunk-streaming"
run_id="$(date +%Y%m%d-%H%M%S)"
artifact_dir="$artifact_root/$run_id"
samples="$artifact_dir/samples.jsonl"
summary="$artifact_dir/summary.json"
browser_log="$artifact_dir/agent-browser.log"
snapshot_file="$artifact_dir/snapshot.txt"
marker="STREAM_MEASURE_${run_id}"
prompt="$marker Napisz długi wiersz po polsku w 80 krótkich wersach. Nie używaj narzędzi ani plików. Pisz naturalnie, wers po wersie, bez list numerowanych, bez markdowna."
browser=(agent-browser --session-name cfu-stream-measure)
model="${CODEX_FAST_UI_STREAM_MODEL:-gpt-5.4-mini}"
effort="${CODEX_FAST_UI_STREAM_EFFORT:-low}"

mkdir -p "$artifact_dir"

"${browser[@]}" close >>"$browser_log" 2>&1 || true
"${browser[@]}" open "$url" >>"$browser_log" 2>&1
"${browser[@]}" eval "
  localStorage.setItem('codex-fast-ui.selected-model', '$model');
  localStorage.setItem('codex-fast-ui.selected-effort', '$effort');
  location.reload();
" >>"$browser_log" 2>&1
"${browser[@]}" wait 1000 >>"$browser_log" 2>&1 || true

for _ in $(seq 1 30); do
  "${browser[@]}" snapshot -i >"$snapshot_file" 2>>"$browser_log" || true
  if rg -q 'textbox "Ask Codex"' "$snapshot_file"; then
    break
  fi
  "${browser[@]}" wait 500 >>"$browser_log" 2>&1 || true
done

ask_ref="$(sed -n 's/.*textbox "Ask Codex".*\[ref=\([^]]*\)\].*/\1/p' "$snapshot_file" | tail -1)"
if [[ -z "$ask_ref" ]]; then
  printf 'Ask Codex textbox not found; see %s\n' "$snapshot_file" >&2
  exit 1
fi

"${browser[@]}" focus "@$ask_ref" >>"$browser_log" 2>&1
"${browser[@]}" keyboard inserttext "$prompt" >>"$browser_log" 2>&1
"${browser[@]}" snapshot -i >"$snapshot_file.after-fill" 2>>"$browser_log"
send_ref="$(sed -n 's/.*button "Send prompt".*\[ref=\([^]]*\)\].*/\1/p' "$snapshot_file.after-fill" | tail -1)"
if [[ -z "$send_ref" ]]; then
  printf 'Send prompt button not found; see %s.after-fill\n' "$snapshot_file" >&2
  exit 1
fi

start_ms="$(date +%s%3N)"
"${browser[@]}" click "@$send_ref" >>"$browser_log" 2>&1

for i in $(seq 0 359); do
  sample="$(
    "${browser[@]}" eval "
      (() => {
        const marker = '$marker';
        const main = document.querySelector('main');
        const bodyText = document.body?.innerText || '';
        const text = main?.innerText || bodyText;
        const idx = text.lastIndexOf(marker);
        const after = idx >= 0 ? text.slice(idx + marker.length) : '';
        const cleaned = after
          .replace(/^(?:\\s|Working|Streaming response\\.\\.\\.|Generating response\\.\\.\\.)+/, '')
          .trimStart();
        const resources = performance.getEntriesByType('resource')
          .filter((entry) => /stream_turn_(?:events|updates)/.test(entry.name))
          .map((entry) => ({
            name: entry.name.split('/').pop(),
            duration: Math.round(entry.duration),
            transferSize: entry.transferSize || 0
          }));
        return JSON.stringify({
          sample: $i,
          elapsedMs: Date.now() - $start_ms,
          foundMarker: idx >= 0,
          answerLen: cleaned.length,
          answerTail: cleaned.slice(-240),
          hasWorking: bodyText.includes('Working'),
          hasStreamingStatus: bodyText.includes('Streaming response'),
          streamResourceCount: resources.length,
          streamResources: resources.slice(-8)
        });
      })()
    " 2>>"$browser_log" || true
  )"
  printf '%s\n' "$sample" >>"$samples"
  if jq -e '(.answerLen > 0) and (.hasWorking == false) and (.hasStreamingStatus == false)' <<<"$sample" >/dev/null 2>&1; then
    sleep 2
    break
  fi
  sleep 0.25
done

jq -R -s '
  split("\n")
  | map(select(length > 0) | fromjson | if type == "string" then fromjson else . end)
  |
  def unique_growth:
    reduce .[] as $row ([];
      if ($row.answerLen // 0) > ((.[length - 1].answerLen // -1)) then . + [$row] else . end
    );
  {
    marker: $marker,
    sample_count: length,
    first_answer_ms: (map(select((.answerLen // 0) > 0)) | first | .elapsedMs // null),
    final_answer_len: (last.answerLen // 0),
    growth_event_count: (unique_growth | length),
    growth_events: (unique_growth | map({sample, elapsedMs, answerLen, answerTail}) | .[:40]),
    stream_resources: (map(.streamResources // []) | add | unique_by(.name))
  }
' --arg marker "$marker" "$samples" >"$summary"

printf 'artifact_dir=%s\n' "$artifact_dir"
jq . "$summary"
