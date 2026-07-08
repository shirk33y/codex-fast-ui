# Rust-first conversation coverage map

## Priority

Rust tests are the primary regression layer for conversation behavior. Browser E2E
should stay as final smoke for wiring, layout, and real port/process issues.

## Implemented in this slice

- Live assistant deltas stay incremental and repeated identical prompts create
  separate turns.
- `item/started` is reduced locally, so started tools can appear before a
  completed snapshot.
- `item/commandExecution/outputDelta` is appended locally, so terminal output can
  stream by chunks without forcing `thread/read` refresh.
- Web search carries local UI status and renders TUI-style active/completed
  labels.
- File-change `item/started` and `item/completed` frames update the same local
  file-change item, so patch rows can appear during a live turn without
  duplicating after completion.
- Last-turn status text follows live status transitions (`Thinking for ...` to
  `Working for ...`) without relying on a snapshot refresh.
- `.agents/scripts/0123-codex-long-conversation-capture.py` captures real
  app-server WS frames for three `gpt-5.4-mini` low-effort turns and records
  per-turn delta timing to distinguish incremental streaming from batched output.
- Real capture `0123-codex-long-conversation-capture/20260706-213414` saw
  incremental app-server streaming in all three turns: 114/101/100 assistant
  deltas, each spanning roughly 5-6 seconds, with first assistant delta before
  `turn/completed`. If the browser still displays the full answer at once, the
  likely bug is in client rendering/flush cadence or Dioxus update propagation,
  not in app-server delivery.
- Manifest-backed semantic parity scoring now has a committed Phase 1 manifest,
  fixture, and scorer:
  `.agents/plans/0147-conversation-parity-semantic-manifest.json`,
  `.agents/plans/0148-conversation-parity-semantic-fixture.json`, and
  `.agents/scripts/0149-conversation-parity-semantic-score.mjs`. The scorer
  handles stable nested metadata comparison, reports approval gates even if a
  gated rule is accidentally left in scope, and calls fixture evidence strings
  evidence metadata rather than generated render proof. Its `--self-test` mode
  pins those scorer review regressions without browser, dev server, or E2E.
- Reducer chaos coverage now explicitly checks wrong-thread ignore, malformed
  local-frame no-op, duplicate `item/completed` upsert behavior,
  `item/completed` before `turn/started`, `turn/completed` before the final
  `item/completed`, old-turn abort ignore, and late same-turn deltas after
  completion. Closed-turn deltas are ignored while new-turn deltas still create
  a new active turn, without requiring browser/E2E.
- Real `oss-story.jsonl` TUI fixture deltas now have reducer coverage: nine
  assistant chunks update the live snapshot before completion, and the final
  completed item replaces the streamed item without duplication.
- Command output debt is split: bounded sanitized preview, full-output toggle
  semantics, SGR span boundaries, plain-text reset after colored prefixes, and
  terminal soft-wrap policy are now measured in the semantic scorer and covered
  by reducer/terminal/render tests. Exact terminal palette and browser
  scroll/cadence behavior remain explicit Desktop/browser debt.
- File-change diff debt is split: summary label, document resource metadata,
  and diff-card add/delete stats are measured in the semantic scorer and covered
  by reducer/render-helper tests; diff hunk text is preserved from app-server
  frames, exposed in the Details body, and covered by protocol/reducer/render
  helper tests; Undo/Review interaction and exact Desktop spacing remain
  explicit debt.
- MCP detail debt is split: status/result/progress semantics are measured in the
  semantic scorer and covered by reducer/render tests; app-resource/plugin
  metadata is preserved by protocol reconstruction and visible in the collapsed
  detail body; full app-resource card chrome and structured multi-output
  rendering remain explicit debt.
- Reasoning debt is split: real `oss-story.jsonl` raw reasoning deltas now
  produce one active collapsible `Thinking` row without snapshot polling, and
  final app-server reasoning summaries remain visible when they arrive without
  raw content or replace streamed scratch content. Expanded reasoning content
  DOM, redraw cadence, and final summary visual chrome remain explicit debt.
- Transport edge coverage now pins two non-browser reconnect prerequisites:
  malformed pushed-frame JSON fails the stream tick instead of being silently
  reduced, unknown pushed frames are skipped until a real notification arrives,
  and a closed stream after an assistant delta preserves the local partial text
  before scheduling one snapshot recovery/stream stop. The snapshot response
  mapping now has pure Rust coverage proving that recovery replaces the partial
  local stream state with the final server thread state without repeated
  polling. The missing-terminal path where thread status becomes idle without
  `turn/completed` now refreshes without stopping the stream and converges via
  the same snapshot recovery mapper.
- Transport reconnect/resubscribe coverage now forces a fake app-server
  WebSocket close during an active turn, then verifies that the stream opens a
  fresh WebSocket, sends `initialize` and `thread/resume`, keeps the UI stream
  open, receives post-reconnect live deltas, and closes only on
  `turn/completed`. This is measured in the semantic scorer as
  `transport_reconnect_resubscribe`.
- Terminal app-server error coverage now verifies that a non-retrying `error`
  notification closes the active live stream, removes the stored live client,
  and does not reconnect, while `willRetry: true` remains non-terminal. This is
  measured in the semantic scorer as `transport_terminal_error`.
- The semantic scorer now marks the remaining `file_change_diff` Desktop/browser
  comparison as an approval-gated debt item, so the recommended path does not
  imply running browser capture or E2E without explicit user approval.
- The scorer supports `--fail-on-approval-gates` for workflows that should
  return nonzero while approval-gated Desktop/browser work remains. Keep
  `--fail-on-missing` as the Rust/semantic green check.
- `.agents/scripts/0150-file-change-diff-capture-compare.mjs` is the prepared
  non-browser comparator for already captured Desktop and fast-ui DOM dumps.
  Its `--plan` mode is safe before approval because it only prints instructions.

## Upstream references

- Web search headers/details:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/search.rs#L5-L34
- Web search app-server round trip:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/web_search.rs#L43-L220
- Command execution output delta protocol:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L1408-L1413
- Command execution pipe streaming:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/command_exec.rs#L744-L817
- Command execution output delta protocol mapping:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/event_mapping.rs#L590-L610
- Unified terminal interaction rendering:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/tests.rs#L519-L537
- Long command output TUI snapshot:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/tests.rs#L717-L726
- Real assistant message delta fixture:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/tests/fixtures/oss-story.jsonl#L731-L774
- Real reasoning raw-content delta fixture:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/tests/fixtures/oss-story.jsonl#L456-L510
- TUI reasoning status header updates:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/streaming.rs#L200-L225

## Next Rust ports

- Extend protocol chaos reducer tests only for new edge cases discovered by
  capture or upstream parity review. Existing coverage now includes out-of-order
  item completion before turn start, turn completion before final item
  completion, old-turn abort ignore, duplicate completion, wrong-thread ignore,
  stale active-turn handling, malformed local-frame no-op, late closed-turn
  delta ignore, one-shot snapshot recovery convergence,
  idle-without-turn-completed recovery, and fake app-server
  reconnect/resubscribe plus terminal error close handling without repeated
  `thread/read` polling.
- Add fake app-server transport tests for post-reconnect duplicate frames only
  if real captures expose that case. Reconnect must not reintroduce repeated
  `thread/read` polling as the normal streaming path.
- Add semantic render parity fixture tests only after the manifest-backed
  scorer exists. Phase 1 should use upstream TUI replay fixtures and
  `public/codex-dioxus-ui-session.jsonl`; full edit diffs, full terminal output,
  and expanded reasoning details are ignored but reported as debt.
- Port final reasoning summary visual chrome from TUI/Desktop captures once
  browser evidence is approved; Rust mapping coverage for summary-only history
  items and live completion replacement is already in place.
- Port app-server thread switching/resume cases around active turns, archived
  sessions, and subagent thread source filters.
- Add parser tests for `item/fileChange/outputDelta` if current app-server still
  emits it in any real capture.
- Add terminal interaction model/render tests for input and wait rows once the
  fast-ui data model has explicit interaction items.
- Spike a test-only adapter around upstream `codex-app-server-protocol` instead
  of copying more protocol structs by hand. Keep it out of the wasm runtime
  dependency path unless build time and bundle impact are measured as acceptable.

## Final smoke

Run a single E2E smoke only after Rust is green: start app-server/test UI on
test ports, submit a prompt, verify at least two visible assistant chunks before
turn completion, switch away/back, exercise one reconnect scenario, and confirm
no repeated `thread/read` polling is used as a streaming substitute after
completion.
