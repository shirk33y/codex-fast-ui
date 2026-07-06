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

- Port reasoning and plan delta tests from TUI so interim status lines do not
  depend on final snapshots.
- Port app-server thread switching/resume cases around active turns, archived
  sessions, and subagent thread source filters.
- Add parser tests for `item/fileChange/outputDelta` if current app-server still
  emits it in any real capture.
- Add terminal interaction model/render tests for input and wait rows once the
  fast-ui data model has explicit interaction items.

## Final smoke

Run a single E2E smoke only after Rust is green: start app-server/test UI on
test ports, submit a prompt, verify at least two visible assistant chunks before
turn completion, switch away/back, and confirm no repeated `thread/read` polling
after completion.
