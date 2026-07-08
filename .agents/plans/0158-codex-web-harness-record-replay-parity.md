# Codex-web harness record/replay parity

## Goal

Build a repeatable parity loop that can:

1. Record a real app-server session while a human or script interacts with the UI.
2. Replay the captured app-server event stream into both codex-web-harness and
   codex-fast-ui.
3. Record rrweb/browser traces for each replay.
4. Compare the outputs with manifest-backed parity rules that can keep growing
   as the render oracle gets more exact.

TUI comparison is phase 2. Phase 1 is codex-web-harness versus codex-fast-ui.

## Current starting point

- codex-web-harness has been copied from codex-web and indexed in CMM as
  `var-home-shirk3y-stuff-codex-web-harness`.
- codex-web-harness is a proxy/shim around extracted Electron app assets, not a
  normal editable frontend app. Phase 1 should edit harness server/shim code
  only, and treat extracted/minified webview assets as an oracle.
- codex-fast-ui already has app-server fake/live test plumbing plus rrweb
  recording through `dev.sh --record` and `.agents/scripts/0157-record-rrweb.mjs`.
- Existing parity work already includes DOM normalization prototypes and the
  manifest-backed semantic scorer. Extend those instead of creating an
  unrelated comparison system.

## Trace model

Use two primary capture modes and separate files by default:

### Mode 1: real app-server recording

Run a UI against the real app-server and capture app-server traffic while the
operator can prompt, click, switch threads, upload images, approve actions, and
otherwise interact naturally.

Output:

```json
{
  "schema": "app-server-events.v1",
  "clock": {
    "kind": "monotonic_and_wall",
    "started_at_unix_ms": 0,
    "started_at_mono_ms": 0
  },
  "events": []
}
```

Prefer JSONL if streaming writes are simpler:

```json
{"ts_unix_ms":0,"ts_mono_ms":0,"source":"app_server","direction":"server_to_client","event":{}}
```

Requirements:

- Capture both client-to-server requests and server-to-client notifications.
- Preserve enough IDs to replay thread selection, turn lifecycle, deltas,
  uploads, and pending-request flows.
- Use monotonic timestamps plus wall-clock timestamps so a later merge with
  rrweb events can use synchronized clocks.
- Redact or fixture-gate live user data before committing artifacts.

Candidate name:

- `app-server-events.jsonl`

### Mode 2: replay rrweb recording

Replay a captured or synthetic app-server event stream into a target UI and
record browser behavior with rrweb plus lightweight DOM probes.

Output:

```json
{"ts_unix_ms":0,"ts_mono_ms":0,"source":"rrweb","event":{}}
{"ts_unix_ms":0,"ts_mono_ms":0,"source":"dom_probe","state":{}}
```

Requirements:

- Produce one rrweb file per target and scenario.
- Keep app-server replay deterministic.
- Allow optional derived outputs next to the raw recording:
  `normalized-dom.json`, `timeline-summary.json`, and `parity-report.md`.
- Do not require interleaving at write time. If needed, merge later by timestamp
  with `jq` or a small project script.

Candidate names:

- `codex-web-rrweb-events.jsonl`
- `fast-ui-rrweb-events.jsonl`

## Phase 1 design

### 1. Direct app-server event scripts first

Start with direct protocol frame fixtures. Avoid a higher-level scenario DSL
until direct frames become too repetitive.

Initial scenario should include:

- thread list load
- thread open
- user prompt
- assistant streaming deltas
- completed turn
- markdown with list/table/link/code fence
- one command/tool summary
- one file-change/diff card
- one fixed image upload fixture
- thread switch during or after a turn

### 2. Fixed image fixtures first

Use fixed image fixtures for phase 1. Dynamic image generation can come later if
visual attachment behavior needs broader coverage.

Recording must preserve:

- upload request metadata
- returned app-server/upload path shape
- prompt attachment payload
- visible attachment block/thumb state

### 3. codex-web-harness integration

Use the harness bridge layer, not extracted frontend edits.

Implementation seams:

- IPC/WebSocket bridge between renderer and harness server.
- Upload endpoint for fixed fixtures.
- Harness fake/replay app-server module that can feed captured frames and
  respond to expected renderer requests.
- Optional steering endpoint or CLI controls for pause, resume, next event, jump
  to phase, and inject upload fixture.

Expected commands:

```sh
codex-web-harness record-app-server --out .agents/artifacts/XXXX/app-server-events.jsonl
codex-web-harness replay --events .agents/artifacts/XXXX/app-server-events.jsonl --out .agents/artifacts/XXXX/codex-web-rrweb-events.jsonl
```

### 4. fast-ui integration

Reuse the existing fake app-server where possible. Add a replay mode that reads
the same `app-server-events.jsonl` and emits matching events to the UI.

Expected command shape:

```sh
scripts/dev.sh --record .agents/artifacts/XXXX/fast-ui-rrweb-events.jsonl
.agents/scripts/replay-app-server-events.mjs --events .agents/artifacts/XXXX/app-server-events.jsonl
```

The exact command can differ, but both targets must consume the same app-server
event file.

### 5. Parity comparison

Extend the existing manifest-backed scorer with timeline-aware rules.

Rule groups:

- semantic content: role, block kind, body fingerprint, state
- ordering: block insertion order, turn boundaries, thread switch behavior
- streaming: delta visibility before completion, status transitions
- style/layout: computed style fingerprints, bounding boxes, visible classes
- interaction: expand/collapse, copy buttons, upload thumbnails, thread clicks

Keep every ignored class in the manifest with an explicit reason and next scope.

Initial phase 1 report:

- inputs and schema versions
- target artifacts
- matched/partial/missing/ignored summary
- timeline mismatches
- DOM/style mismatches
- ignored debt
- next highest-value rules

## Phase 2: TUI

After codex-web-harness and fast-ui replay are stable, add TUI as a third target.

TUI should compare:

- semantic block sequence
- tool/status labels
- turn lifecycle rows
- terminal wrapping/snapshot behavior

TUI should not block phase 1 style/layout rules because rrweb/browser style
signals do not apply to terminal output.

## Reverse engineering lane

Do not focus on global renames yet.

Continue using the existing scoped reverse-engineering workflow only when a trace
mismatch needs source-level explanation:

- inspect the extracted asar assets and 0108 artifacts
- add targeted rename entries
- run AST/import/export validation
- feed newly understood behavior back into parity rules

This is support work, not the phase 1 critical path.

## Milestones

### Milestone 1: record/replay spike

- Record real app-server traffic to `app-server-events.jsonl`.
- Replay a small direct-frame event file into codex-web-harness.
- Record rrweb from codex-web-harness replay.
- Verify timestamps use the same clock basis.

Estimate: 2-4 days.

### Milestone 2: fast-ui same-event replay

- Feed the same event file to fast-ui.
- Record fast-ui rrweb.
- Produce normalized DOM/timeline summaries for both targets.

Estimate: 2-3 days after milestone 1.

### Milestone 3: first useful parity report

- Extend the manifest scorer for timeline-aware web parity.
- Cover the initial markdown/tool/file/image/thread-switch scenario.
- Emit compact `parity-report.md` plus machine-readable JSON.

Estimate: 3-5 days.

### Milestone 4: TUI phase 2

- Reuse the same app-server event fixture where possible.
- Capture terminal snapshots/timing.
- Add 3-way semantic parity without browser style requirements for TUI.

Estimate: 3-6 days after web replay stabilizes.

## Open decisions

- Whether replay should preserve exact timing by default or run as fast as
  possible with an optional `--respect-delays`.
- Whether real app-server recording should live first in codex-web-harness,
  fast-ui scripts, or a shared `.agents/scripts/` recorder.
- Whether phase 1 artifacts should be committed only as sanitized fixtures, with
  raw recordings always gitignored.
