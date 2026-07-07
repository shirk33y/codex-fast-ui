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
- Original CLI/app-server event-test gaps from the parity batch are covered in
  Rust now:
  - `task_started_does_not_create_visible_turn_state`
  - `turn_aborted_marks_current_turn_interrupted_with_duration`
  - `late_turn_aborted_does_not_interrupt_active_turn`
  - `mcp_tool_call_end_preserves_invocation_result_context_and_duration`
  - `mcp_tool_call_end_preserves_error_result`
  - `warning_and_error_events_are_visible_raw_items`
- The focused UI controls/menu batch is sealed in `.agents/done/0127-*` and
  `.agents/done/0129-*`: project new-chat entry points, project selector
  defaulting, archive-only sidebar menu, composer status, raw pending-request
  behavior, stop/interrupt/steer controls, dead-control cleanup, and local
  popup/menu primitives are no longer tracked as open parity work here.
- Event lifecycle mapping audit:
  - `task_started` is lifecycle/control only and should not create a visible
    row. Fast-ui keeps it as a no-op reducer path covered by
    `task_started_does_not_create_visible_turn_state`.
  - `task_complete` carries `duration_ms` and closes the turn-level work
    summary. Fast-ui records the duration on the active turn; visible rows use
    turn-level status rather than one row per command/tool call.
  - `turn_aborted` marks the affected turn as interrupted. Fast-ui applies it
    to the active turn or the matching previous turn, and keeps late aborts from
    interrupting a newer active turn.
  - `mcp_tool_call_end` must preserve invocation result/error, context, and
    duration. Fast-ui covers both success and error result paths in
    `mcp_tool_call_end_preserves_invocation_result_context_and_duration` and
    `mcp_tool_call_end_preserves_error_result`.
  - `warning` and `error` events remain visible as raw/status items rather than
    being dropped, covered by `warning_and_error_events_are_visible_raw_items`.
  - Upstream references:
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L343-L344,
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L768-L815,
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L1128-L1149,
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/streaming.rs#L379-L381,
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/status_surfaces.rs#L117-L138.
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
  2026-07-07 audit: script has required `.agents/scripts` metadata, runs three
  separate `codex exec --json` captures, defaults to `gpt-5.4-mini` with
  reasoning effort `low`, and writes raw JSONL, stderr, final messages, and
  summary counts under `.agents/artifacts/`.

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
  Later-scope item. Fast-ui intentionally does not implement visible queued
  follow-ups yet; while a turn is active, the current supported behavior is
  steer-now. Do not add queue rows, pause/resume banners, edit/reorder controls,
  or queue-drain behavior until this todo is explicitly resumed.
  Reverse-engineer and port `QueuedMessageList` later: edit, delete, send now,
  reorder, queue enablement, pause after interruption, and resume interrupted
  queue. Add Rust tests for queue state transitions plus one browser smoke for
  pause/resume if UI wiring changes.
  - [x] Added a Rust-first active-submit routing model that distinguishes
    queued follow-up intent from explicit steer-now intent. Current runtime
    still routes through `SteerNow`; the remaining work is the visible queue
    state, drain/resume behavior, edit/delete/reorder controls, and interruption
    pause UI. Desktop reference:
    `extracted/app-asar/webview/assets/queued-message-list-B8Ie-nMz.js`.

- [ ] Composer draft persistence with queued prompts and attachments.
  Compare Desktop draft behavior against fast-ui temporary new-chat drafts,
  multiple unsent prompts, and attachment summaries. Add tests for switching
  threads while drafts/queued messages are present.
  - [x] Text prompt drafts are now parent-owned and keyed by existing thread id
    or by New chat project cwd. Switching between existing threads or between
    New chat projects no longer shares one global composer text, and a submitted
    draft is cleared only for the active draft key. Covered by
    `composer_draft_key_separates_threads_and_new_chat_projects`.
  - Remaining: attachment draft persistence and queued prompt attachment
    summaries. Current image attachment drafts are browser `File` reads scoped
    to the mounted composer; they are reset on draft-key changes today. This is
    not the target behavior: attachment drafts should survive switching away
    from a thread/new-chat project and back, keyed like text drafts, while still
    avoiding leaks between distinct draft keys.
  - [x] Composer image attachment submit helpers have Rust coverage for
    attachment-only submit, preview order to `UserInput::Image` conversion, and
    stable preview keys scoped by position plus payload length.

- [x] Thread overflow actions.
  Reverse-engineer `thread-overflow-menu-sWCLw7OA.js`: pin, archive
  confirmation, rename, copy actions, fork, side chat, heartbeat automation, and
  open in new window. Port only actions backed by the current app-server/web
  contract. Record unsupported actions with exact upstream permalink and reason.
  - Current audit: Desktop renders pin/unpin, rename, archive with heartbeat
    automation confirmation, open side chat, Copy submenu, Fork submenu,
    heartbeat automation entry, and Open in New Window from
    `extracted/app-asar/webview/assets/thread-overflow-menu-sWCLw7OA.js:462`.
  - Fast UI currently exposes only Archive. It is backed by the
    `thread/archive` server function and `thread_archive_params` contract test.
  - Rename is not ready for the visible menu yet: `thread_name_set_params`
    exists and has a contract test, but there is no server function, UI modal,
    sidebar cache update, or error/status flow wired to it.
  - Copy working directory/session id/deeplink/markdown should stay hidden until
    clipboard helpers and markdown export are real app behavior rather than a
    fake menu row.
  - Pin/unpin, fork into local/worktree, side chat, heartbeat automation, and
    open in new window should stay hidden until fast-ui has a backed local
    contract or an explicit "unsupported in this UI" decision.
  - 2026-07-07 resolution: keep the visible sidebar menu at Archive only.
    Every other Desktop overflow action above is mapped as intentionally hidden
    until backed by a real fast-ui contract. This satisfies parity for the
    current local UI model because there are no dead visible menu rows.

- [ ] User-turn navigation and scroll restoration.
  Reverse-engineer `ThreadUserMessageNavigationRail` enough to cover user-turn
  navigation, scroll restoration, switching away/back during an active stream,
  and switching away/back after completion. Add tests before tuning visuals.
  - [x] Added the first functional fast-ui equivalent: user turns now expose
    stable `data-content-search-unit-key` values, `public/autoscroll.js`
    renders a small floating user-message rail for multi-turn conversations,
    clicking a rail marker scrolls to the corresponding user turn, and scroll
    position is cached per selected thread during in-app switching. This keeps
    the runtime local and small instead of importing Desktop's React rail.
    Desktop reference:
    `extracted/app-asar/webview/assets/thread-user-message-navigation-rail-DP1Of3Tk.js:493`.
  - Remaining: verify active-stream switch-away/back behavior in browser E2E,
    compare scrubbing/tooltip details against Desktop, and decide whether the
    full pointer-scrub behavior is worth porting.

- [x] Browser-visible streaming flush audit.
  Use the real app-server capture evidence from script `0123`, then verify the
  Dioxus/browser path renders at least two assistant chunks before
  `turn/completed`. If backend deltas arrive but the DOM updates only once,
  debug Dioxus signal propagation/render flush rather than app-server delivery.
  Do not use port 10000.
  - 2026-07-07: real app-server capture `0123` already proved backend small
    deltas stream before completion. `scripts/e2e/live-submit-refresh.sh` passed
    on test ports and exercises visible partial assistant text before final
    response, popup behavior, thread switching, and autoscroll.

- [x] Stream role and product-event audit.
  Finish Desktop comparison around `CodexAppTurnStatus`, `CodexAppTurnEvent`,
  `CodexTurnCompleted`, `getStreamRole`, `onFetchStreamEvent`, and
  `onFetchStreamComplete`. Confirm fast-ui handles each stream role as either a
  local UI state update, a visible lifecycle row, or an intentional no-op.
  - Desktop `CodexAppTurnStatus` is an analytics enum with completed,
    interrupted, failed, and in-progress values. Fast-ui maps the same user
    states through turn status reducers and `turn_status_line`; no separate
    analytics event should be rendered.
  - Desktop `CodexAppTurnEvent` is only the analytics `$type` marker in the
    readable bundle; fast-ui intentionally has no analytics product-event UI.
  - Desktop `onFetchStreamEvent`/`onFetchStreamComplete` only route fetch
    stream callbacks by `requestId`; fast-ui's equivalent boundary is
    `AppServerStreamResponse` plus local frame reduction.
  - Desktop stream roles are `owner`/`follower` ownership state. Follower
    windows ignore `turn/*`, `item/*`, `thread/started`,
    `thread/status/changed`, `thread/tokenUsage/updated`, and `error`
    mutations. Fast-ui has no multi-window stream-role contract today, so this
    is explicitly out of scope until app-server exposes a follower/owner role to
    this UI.
  - Upstream/Desktop references:
    `extracted/app-asar/webview/assets/app-initial~app-main~remote-conversation-page~new-thread-panel-page~projects-index-page~app~iy8s9c2d-BUvvfhQQ.js:19486`,
    `:19636`, `:26054`, and
    `extracted/app-asar/webview/assets/app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js:27021`.

- [x] Stop/steer interaction.
  Confirm interrupt, abort, failed completion, and "steer while active" behavior
  match upstream semantics. Existing `turn_aborted` and warning/error event
  coverage is the base; add missing interaction tests only where user-visible
  behavior differs.
  - [x] Covered visible interrupt cleanup for running hook/raw items and changed
    interrupted turn copy to "Interrupted after ..." for completed interrupted
    turns. Upstream reference:
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/status_and_layout.rs#L2537-L2560
  - 2026-07-07 resolution: current behavior is steer-now, not queue. Covered by
    `active_submit_routes_to_steer_turn_with_expected_turn`,
    `active_submit_does_not_steer_new_chat_or_empty_input`,
    `turn_interrupt_params_match_app_server_contract`,
    `stop_turn_action_targets_last_active_turn`,
    `turn_aborted_marks_current_turn_interrupted_with_duration`, and
    `live_stream_failed_turn_completed_preserves_failed_status`.

- [ ] Attachment rendering parity.
  Verify Desktop treatment of image/file attachments in user messages, queued
  prompts, and app-server history. Add parser/render tests for summaries and
  failure states before visual polish.
  - [x] App-server history image-attachment parity is covered in
    `user_message_attachments_match_tui_image_only_inputs`: visible user
    attachments follow TUI semantics for `UserInput`, where `Image` and
    `LocalImage` become attachment previews while `Skill`/`Mention` are prompt
    context and unknown forward-compatible `Other` values stay hidden until a
    real app-server file contract exists. Upstream references:
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/user_messages.rs#L601-L640,
    https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/composer_submission.rs#L1328-L1369.
  - Remaining: Desktop composer file cards and queued prompt attachment
    summaries are separate from app-server `UserInput` history. Do not render
    generic `Other { kind: "file" }` as a visible attachment until the app-server
    adapter exposes a real file attachment contract with open/remove/error
    behavior.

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
- [x] Live/browser streaming smoke if Dioxus/app-server wiring changes.
