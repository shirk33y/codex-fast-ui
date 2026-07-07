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

## Upstream references

- Web search headers/details:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/search.rs#L5-L34
- Web search app-server round trip:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/web_search.rs#L43-L220
- Command execution output delta protocol:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L1408-L1413
- Command execution pipe streaming:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/command_exec.rs#L744-L817
- Unified terminal interaction rendering:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/tests.rs#L519-L537

## Next Rust ports

- Add protocol chaos reducer tests for duplicate, out-of-order, wrong-thread,
  wrong-turn, stale-turn, missing terminal event, and delta-after-completion
  frames. These should stay deterministic and browser-free.
- Add fake app-server transport tests for WebSocket close during active turns,
  reconnect/snapshot recovery, malformed frames, unknown methods, and server
  errors during an active turn. Reconnect must not reintroduce repeated
  `thread/read` polling as the normal streaming path.
- Add semantic render parity fixture tests only after the manifest-backed
  scorer exists. Phase 1 should use upstream TUI replay fixtures and
  `public/codex-dioxus-ui-session.jsonl`; edit diffs, terminal output, and
  reasoning/status rows are ignored but reported as debt.
- Port reasoning and plan delta tests from TUI so interim status lines do not
  depend on final snapshots.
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
