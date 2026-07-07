# Desktop conversation parity followups

## Current status

- Core app-server/CLI conversation event parity is covered by
  `.agents/artifacts/0133-conversation-parity-coverage-request-scope-rust-tests/report.md`:
  18/18 flows, 45/45 protocol notifications, 18/18 thread items, 10/10 desktop
  markers, 22/22 conversation-scoped client requests, and 6/6
  conversation-scoped server requests.
- Critical gaps in that coverage report: 0.
- Latest local verification: `node .agents/scripts/0093-conversation-parity-coverage.mjs
  --fail-on-critical` passed with 0 critical gaps on 2026-07-07.
- Remaining work below is the Desktop conversation UX and final live-behavior
  audit needed before calling parity 100%.
- Do not mix in `.agents/todos/0124-conversation-block-height-cache-virtual-list.md`;
  block-height caching and virtual list performance are a separate goal.

## Context
- Readable desktop bundle artifact: `.agents/artifacts/0108-desktop-reverse-engineering/`.
- Analysis report: `.agents/plans/0112-desktop-readable-bundle-analysis.md`.
- CMM project: `var-home-shirk3y-work-codex-fast-ui-.agents-artifacts-0108-desktop-reverse-engineering`.
- Rust-first coverage map: `.agents/plans/0122-rust-first-conversation-coverage-map.md`.
- Test design: `.agents/plans/0116-conversation-parity-test-design.md`.
- Real app-server capture script:
  `.agents/scripts/0123-codex-long-conversation-capture.py`.
- CLI JSON capture script:
  `.agents/scripts/0125-codex-cli-json-long-conversation-capture.py`.

## Definition of 100% parity

- Every conversation-scoped app-server/CLI event is either implemented with
  Rust coverage or explicitly classified out of scope with an upstream
  permalink and reason.
- Every Desktop conversation behavior listed below has a mapped fast-ui
  behavior, even when the result is "intentionally unsupported until the
  app-server contract exposes it".
- Streaming is verified through the real app-server path and the browser-visible
  UI path: small assistant deltas must render incrementally before
  `turn/completed`, not only after the final snapshot.
- Each ported behavior has regression coverage before styling changes. Prefer
  reducer/parser/render Rust tests; use E2E only for browser wiring, process
  ports, and real visible streaming.

## Remaining work

- [ ] Queued messages and interruption UX.
  Reverse-engineer and port `QueuedMessageList`: edit, delete, send now,
  reorder, queue enablement, pause after interruption, and resume interrupted
  queue. Add Rust tests for queue state transitions plus one browser smoke for
  pause/resume if UI wiring changes.

- [ ] Composer draft persistence with queued prompts and attachments.
  Compare Desktop draft behavior against fast-ui temporary new-chat drafts,
  multiple unsent prompts, and attachment summaries. Add tests for switching
  threads while drafts/queued messages are present.

- [ ] Thread overflow actions.
  Reverse-engineer `thread-overflow-menu-sWCLw7OA.js`: pin, archive
  confirmation, rename, copy actions, fork, side chat, heartbeat automation, and
  open in new window. Port only actions backed by the current app-server/web
  contract. Record unsupported actions with exact upstream permalink and reason.

- [ ] User-turn navigation and scroll restoration.
  Reverse-engineer `ThreadUserMessageNavigationRail` enough to cover user-turn
  navigation, scroll restoration, switching away/back during an active stream,
  and switching away/back after completion. Add tests before tuning visuals.

- [ ] Browser-visible streaming flush audit.
  Use the real app-server capture evidence from script `0123`, then verify the
  Dioxus/browser path renders at least two assistant chunks before
  `turn/completed`. If backend deltas arrive but the DOM updates only once,
  debug Dioxus signal propagation/render flush rather than app-server delivery.
  Do not use port 10000.

- [ ] Stream role and product-event audit.
  Finish Desktop comparison around `CodexAppTurnStatus`, `CodexAppTurnEvent`,
  `CodexTurnCompleted`, `getStreamRole`, `onFetchStreamEvent`, and
  `onFetchStreamComplete`. Confirm fast-ui handles each stream role as either a
  local UI state update, a visible lifecycle row, or an intentional no-op.

- [ ] Stop/steer interaction.
  Confirm interrupt, abort, failed completion, and "steer while active" behavior
  match upstream semantics. Existing `turn_aborted` and warning/error event
  coverage is the base; add missing interaction tests only where user-visible
  behavior differs.
  - [x] Covered visible interrupt cleanup for running hook/raw items and changed
    interrupted turn copy to "Interrupted after ..." for completed interrupted
    turns. Upstream reference:
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/status_and_layout.rs#L2537-L2560

- [ ] Attachment rendering parity.
  Verify Desktop treatment of image/file attachments in user messages, queued
  prompts, and app-server history. Add parser/render tests for summaries and
  failure states before visual polish.

- [ ] Final parity audit artifact.
  Re-run `.agents/scripts/0093-conversation-parity-coverage.mjs
  --fail-on-critical`, run Rust tests/clippy, and write a final `.agents/artifacts`
  report that names any unsupported Desktop-only behavior. If web/live behavior
  changed, run the live E2E on test ports 10110/10111 or another non-10000 pair.

## Verification checklist

- [x] `cargo test -- --quiet`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `node .agents/scripts/0093-conversation-parity-coverage.mjs --fail-on-critical`
- [ ] `git diff --check`
- [ ] Live/browser streaming smoke if Dioxus/app-server wiring changes.
