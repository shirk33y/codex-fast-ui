# Conversation parity test design

## Goal

Build regression coverage that proves `codex-fast-ui` follows the upstream Codex
conversation flow, especially live streaming, tool/status rows, subagents, and
turn lifecycle rows. Real-model captures are evidence and discovery data; small
Rust tests are the regression boundary.

## Upstream references

- App-server `ThreadItem` shape, including full `CollabAgentToolCall` and
  `SubAgentActivity` fields:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L221-L396
- Core-to-app-server conversion that preserves collab receiver IDs, prompt,
  model, effort, and agent states:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L823-L980
- App-server thread-history event handlers for dynamic tools, MCP, images,
  collab agents, subagent activity, context compaction, and review mode:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L337-L355
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L851-L1110
- Upstream collab reconstruction tests with expected full app-server item data:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L3440-L3585
- TUI multi-agent display labels:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/multi_agents.rs#L281-L350
- TUI agent label metadata:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/multi_agents.rs#L490-L496
- Multi-agent transcript snapshot:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/snapshots/codex_tui__multi_agents__tests__collab_agent_transcript.snap#L5-L17
- App-server collab wait snapshot:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/snapshots/codex_tui__chatwidget__tests__app_server_collab_wait_items_render_history.snap#L5-L12
- Final turn work summary snapshot:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/snapshots/codex_tui__chatwidget__tests__final_worked_for_uses_cumulative_turn_duration.snap#L5-L12
- Real TUI event fixture with small reasoning/message deltas:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/tests/fixtures/oss-story.jsonl#L35-L605
- App-server MCP completion reconstruction preserves invocation, result,
  error, duration, app resource, and plugin context:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L768-L819
- Upstream test for persisted MCP completion event reconstruction:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L2542-L2618
- TUI MCP call cell renders status as `Calling` / `Called`, formats the
  invocation as `server.tool(compact-json-args)`, and renders MCP content blocks
  as text/image/resource/link detail rows:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/mcp.rs#L120-L205
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/mcp.rs#L673-L692
- App-server turn abort handling marks the matching turn interrupted and keeps
  current active turns separate:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L1149-L1179
- Upstream regression for a late abort that must not interrupt a newer active
  turn:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L3333-L3395
- App-server turn lifecycle status values are `completed`, `interrupted`,
  `failed`, and `inProgress`:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/turn.rs#L30-L35
- TUI live app-server flow keeps the task running after an answer
  `item/completed` and clears it only after `turn/completed`:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L512-L578
- TUI handles `item/completed` as a live item insertion/update, with turn
  completion handled separately:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/protocol.rs#L328-L338

## Honest assessment

- One giant live prompt cannot be the only test. It is useful for discovery, but
  real model behavior is nondeterministic, and many conversation events require
  external preconditions: subagent spawning, approvals, MCP availability,
  command execution, web search, compaction, and interruption.
- The stable regression shape should be layered:
  1. App-server item JSON parsing tests copied from upstream data shapes.
  2. Reducer tests for pushed WS frames and incremental deltas.
  3. Render-label tests for TUI labels and status text.
  4. One headless E2E fake-server scenario that emits the full event stream.
  5. Optional real-model captures, repeated three times, saved as artifacts and
     diffed against expected event categories.
- The real-model capture should use `gpt-5.4-mini` with low effort only. It
  should be a periodic confidence check, not a pre-commit gate.
- Avoid importing the full upstream TUI/core into `codex-fast-ui`. If we want to
  reduce copied protocol shapes, start with a test-only or server-only adapter
  around upstream `codex-app-server-protocol`, then map into the local small UI
  model. `codex-tui` and `codex-app-server-client` pull too much runtime surface
  for the web app.
- Render parity needs a separate semantic measurement layer. The target is TUI
  semantic behavior plus richer web/Desktop UX, not literal ratatui row/column
  output. The scorer must compare DOM block structure and state, while making
  every normalization and ignored class visible in the report.
- Phase 1 must use upstream TUI fixtures or real session data as primary inputs.
  Do not invent fixture cases as the source of truth. Synthetic cases are only
  acceptable for focused reducer/protocol chaos tests where no real fixture can
  represent the malformed input.

## Semantic render parity measurement

Use `0116` as the source of truth for the parity scorer. Do not create a new
parallel plan unless this file becomes too broad to maintain.

Goal: build an auditable script that prints the current TUI-vs-fast-ui semantic
render parity and the next highest-value scope to add. The script must make
ignored debt obvious instead of silently excluding it from the denominator.

Primary comparison shape:

```json
{
  "role": "assistant",
  "kind": "assistant_markdown",
  "title": null,
  "state": "completed",
  "body": "normalized body text or block fingerprint",
  "bounded": false,
  "collapsible": false,
  "copyable": false,
  "diff_stats": null
}
```

Useful existing inputs and helpers:

- `.agents/scripts/0007-normalize-dom.mjs`: DOM block extraction and
  canonicalization prior art only. It is an early heuristic script with
  hardcoded selectors; audit it for small reusable ideas, but do not build the
  scorer by extending it blindly.
- `.agents/scripts/0008-compare-conversation-rendering.mjs`: current
  item-to-DOM comparison prototype. It is useful for understanding the old
  static-file comparison shape, but it has hardcoded artifact defaults and no
  auditable rule manifest. Prefer a new manifest-backed script; borrow only
  small normalization or reporting helpers after review.
- `.agents/scripts/0093-conversation-parity-coverage.mjs`: keep as a broad
  coverage gate, not as the per-fixture semantic scorer.
- Optional local research artifacts, if present:
  `.agents/artifacts/0144-tui-rendered-block-inventory.md` and
  `.agents/artifacts/0145-tui-semantic-dom-catalog.html`. They are gitignored,
  so do not make future work depend on them. If their taxonomy becomes required,
  promote the durable parts into this plan or a committed fixture/manifest.

Phase 1 fixture sources:

- TUI replay fixture for ordered turn history:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/app/tests.rs#L5291-L5370
- TUI review-mode replay fixture:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/history_replay.rs#L791-L807
- TUI replay/composer fixture, if review-mode composer semantics enter phase 1:
  https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/history_replay.rs#L169-L190
- Local bundled real-world seed: `public/codex-dioxus-ui-session.jsonl`.
- Real app-server and CLI captures from `.agents/scripts/0123-...` and
  `.agents/scripts/0125-...` remain evidence inputs, not deterministic gates.

Phase 1 in scope:

- user and assistant message blocks
- assistant markdown structure, including lists, tables, links, and file links
- assistant fenced code blocks as normal message content
- fixture-backed semantic summary rows only, such as `web_search_summary` and
  `tool_call_summary`
- warnings/errors as visible diagnostic items
- review-mode and thread replay ordering when fixture-backed
- real fixture streaming deltas, protocol chaos, snapshot recovery, and
  reconnect/resubscribe semantics
- bounded/full command output semantics, SGR span boundaries, and soft-wrap
  policy
- file-change summary stack plus preserved diff hunk text
- MCP summary/result/progress plus app-resource/plugin metadata detail
- collapsed reasoning status from real fixture deltas

Phase 1 explicitly ignored, but counted as debt:

- exact Desktop file-change diff spacing plus Undo/Review interaction
- exact terminal color palette and browser scroll/cadence behavior
- expanded reasoning content, redraw cadence, and final reasoning summary visual chrome
- full MCP structured multi-output rendering and app-resource card chrome
- long-prompt collapsed state, attachment thumbnails, copy affordances, and
  other visual polish outside the current semantic rules

## Auditable rule manifest

Every comparison rule must live in data that the script prints back in its
report. A rule may be in scope, ignored for the current phase, or marked as next
scope, but it must not disappear silently.

Recommended rule shape:

```json
{
  "id": "assistant_markdown",
  "group": "content",
  "status": "in_scope",
  "phase": "phase_1",
  "include": ["assistant markdown block"],
  "ignore": [],
  "ignore_reason": null,
  "normalize": ["collapse_whitespace", "strip_volatile_ids"],
  "weight": 3,
  "next_scope": "compare inline mention depth",
  "source": "tui_fixture_or_real_capture_id"
}
```

Required report sections:

- inputs: fixture paths, capture artifact IDs, and manifest version
- scope: active phase and every ignored class with rationale
- summary: matched, partial, missing, ignored, weighted coverage, ignored weight
- rule matrix: one row per rule with status, weight, source, and short note
- approval gates: any deferred rule that requires explicit approval before
  collecting evidence or running a heavier workflow
- ignored debt: all ignored rules sorted by weight and `next_scope`
- normalization log: transform names and hit counts
- mismatches: shortest useful evidence snippets for failed in-scope rules
- next scopes: deferred classes sorted by total ignored weight

Rules with `status = "ignored"` or `status = "next_scope"` must set both
`ignore_reason` and `next_scope`; the scorer should fail fast when either field
is missing. This keeps every exclusion auditable instead of relying on prose.
Rules with `requires_approval = true` must also set `required_evidence` and
`approval_reason`, and the scorer should support `--fail-on-approval-gates` for
automation that must stop before browser, Desktop capture, dev server, or E2E
work.

Scoring:

- `matched = 1` when the block kind/state/text fingerprint matches after the
  rule's declared normalizations.
- `partial = 0.5` when structure matches but text or metadata still differs.
- `ignored = 0` for phase-excluded rules, tracked only in `ignored_weight`.
- `missing = 0` for in-scope failures, tracked separately in `missing_weight`.
- Main coverage is `matched_weight / in_scope_weight`. Publish both weighted and
  unweighted coverage, plus separate `partial_weight`, `missing_weight`, and
  `ignored_weight`. Negative penalties may exist only as a separate risk score;
  they must not make the coverage denominator ambiguous.

Safe normalizations:

- whitespace and wrapping
- volatile IDs, timestamps, durations, generated DOM ids
- path separator and home/path redaction
- CSS class/hash churn
- icon-only affordances and copy buttons when the rule does not target them

Dangerous normalizations to avoid:

- flattening all markdown to plain text
- collapsing tool outputs and file diffs into generic assistant content
- treating assistant code fences as disposable formatting
- ignoring table, file-link, or code-fence structure
- hiding ordering, collapsible state, or block nesting differences

## Transport and protocol chaos tests

Render parity alone does not prove the UI survives bad transport or protocol
ordering. Add a parallel Rust-first test track for event chaos. Browser E2E
should only smoke one reconnect scenario at the end.

Current coverage is strongest for:

- live streaming and completion reducer paths in `src/main_test.rs`
- app-server JSON parsing and event mapping in `src/app_server_test.rs`
- shell/live status behavior in `src/components/shell_test.rs`
- tool/MCP rendering helpers in `src/render/tool_test.rs`
- missing-thread resume retry classification in the app-server client tests

Known weak areas:

- duplicate or late frames after a transport reconnect
- real app-server replay behavior for frames emitted while a client is
  disconnected
- unknown `method`
- missing or mismatched `threadId`
- deltas after item or turn completion
- duplicate events
- stale events for an old turn after switching threads
- stream stalls that never deliver `turn/completed`
- server error during an active turn
- burst delivery/backpressure with many deltas in one tick

Recommended order:

1. Reducer tests for out-of-order, duplicate, wrong-thread, and stale-turn
   frames. Expected behavior must be explicit: ignore, update, mark failed, or
   surface diagnostic.
2. App-server fake transport tests for malformed frame, delayed frame,
   duplicate frame, reconnect follow-up frames, and terminal server error.
3. Snapshot recovery tests: replay or refresh should converge to the same state
   as uninterrupted live frames, without using repeated polling as the normal
   streaming mechanism.
4. One final `agent-browser`/fake-server E2E smoke for reconnect and continued
   realtime assistant chunk visibility.

## Event to UI map

| Upstream event/item | UI behavior to preserve |
| --- | --- |
| `turn/started` | mark the selected turn active; composer status can show a running state |
| `task_started` | lifecycle/control no-op for visible conversation content; do not create a synthetic turn by itself |
| `agent_message_delta` / `AgentMessageContentDelta` | append text immediately to the assistant row; never wait for completion |
| `agent_message` / completed assistant item | replace the provisional streamed row without duplicating it |
| reasoning deltas | update the last status line as `Thinking` and preserve hidden/collapsed reasoning data |
| `CommandExecution` | render terminal-like collapsible block; running rows show elapsed time, completed rows show duration |
| `WebSearch` | render `Searched the web for ...` style row |
| `McpToolCall` and `DynamicToolCall` | render running/completed/failed rows with duration and expandable output/error |
| `FileChange` | render file-change stack with document card and diff details |
| `ContextCompaction` | render divider-style lifecycle row |
| `CollabAgentToolCall` `SpawnAgent` | render `Spawned <agent> (<model> <effort>)` plus prompt detail |
| `CollabAgentToolCall` `SendInput` | render `Sent input to <agent>` plus prompt detail |
| `CollabAgentToolCall` `Wait` | render `Waiting for <n> agents` while running, `Finished waiting` when complete, with agent states |
| `CollabAgentToolCall` `ResumeAgent` | render resume/running/completed/failure state with target agent |
| `CollabAgentToolCall` `CloseAgent` | hide in-progress close rows; render completed close rows |
| `SubAgentActivity` | render `Started`, `Interacted with`, or `Interrupted` plus agent path |
| `task_complete` with `duration_ms` | append final `Worked for ...` divider once per turn |
| `turn/aborted` / interrupt | stop active state, keep partial content, expose failure/stop status |

Current reducer coverage added for this map:

- `task_started`: no visible item and no synthetic turn by itself.
- `turn_aborted`: persisted session JSON marks the matching turn as
  `interrupted`, carries `duration_ms`, and late aborts target the old turn
  instead of the newer active turn.
- Live app-server `turn/aborted`: pushed WS frame is applied locally, clears the
  active elapsed timer, sets `Turn.status = interrupted`, and avoids forcing a
  full `thread/read` refresh.
- Live app-server `turn/completed`: pushed WS frame is applied locally, clears
  the active elapsed timer, carries `durationMs`, maps completed turns back to
  idle thread status, and preserves failed/interrupted terminal turn statuses.
- Live app-server `item/completed` before `turn/started`: pushed WS frame
  creates the missing active turn locally, avoids forcing a full `thread/read`
  refresh, and later `turn/completed` closes the same turn with duration.
- Live app-server `turn/completed` before final `item/completed`: pushed WS
  frame closes the active turn locally without refresh, and the late final item
  still updates the same turn without reactivating it.
- Live app-server wrong-turn abort: pushed `turn/aborted` for an old closed turn
  is classified locally, avoids refresh, and does not interrupt the newer
  active turn.
- `mcp_tool_call_end`: local model keeps `call_id`, `invocation.server`,
  `invocation.tool`, dynamic arguments, `Ok` result body, `Err` error body,
  duration, app context, resource URI, and plugin ID.
- MCP call rendering: labels now follow the TUI `Calling` / `Called`
  distinction, invocations use `server.tool(compact-json-args)`, and MCP
  `content` result blocks render as text/image/resource/link detail text instead
  of raw JSON when possible.
- Reasoning rendering: hidden empty rows remain hidden, but populated reasoning
  blocks now render as collapsed `Thinking` details. If the first summary line
  starts with a bold markdown header, the header becomes the visible label and
  content text wins over summary fallback. This mirrors the TUI reasoning
  summary split/fallback behavior without importing TUI cells:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/messages.rs#L197-L203`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/history_cell/tests.rs#L2299-L2363`.
- Desktop-rendered GitHub MCP search activity labels are preserved as a small
  special case: running GitHub `search` shows `Searching code`, and completed
  GitHub `search` shows `Searched code`. This label was not present in the
  Rust TUI sources; CMM evidence comes from extracted Desktop bundle locations
  `extracted/app-asar/webview/assets/app-initial~app-main~onboarding-page-CgNc-Bk2.js#L43535-L43596`
  and
  `extracted/app-asar/webview/assets/app-initial~app-main~onboarding-page-CgNc-Bk2.js#L58163-L59021`.
- CLI JSON `warning` and `error`: surface as raw visible diagnostic items until
  a richer desktop/TUI parity rendering is captured.
- Live app-server `error`: pushed WS frame is applied locally, clears the active
  elapsed timer, sets `Turn.status = failed`, appends one visible raw diagnostic
  item, avoids forcing a full `thread/read` refresh, and a later failed
  `turn/completed` updates duration/status without duplicating the error item.
  `serverOverloaded` errors keep the failed turn state but render as warning
  diagnostics, matching TUI history-cell behavior.
  Upstream parity references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L941-L1002`
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L1097-L1136`
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L1129-L1144`,
  with preserved failed status covered by
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/thread_history.rs#L3719-L3771`.
- Live app-server `warning`, `guardianWarning`, and `configWarning`: pushed WS
  frames are applied locally as visible raw diagnostic items without marking a
  turn active and without forcing a full `thread/read` refresh. Upstream TUI
  renders each warning as one history cell:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L619-L688`.
  App-server method names and payload fields come from:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L1672-L1675`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/notification.rs#L21-L38`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/config.rs#L828-L840`.
- Live app-server `model/verification`: pushed WS frame is applied locally as a
  warning diagnostic item, keeps the turn idle, and avoids forcing a full
  `thread/read` refresh. The local message preserves the TUI-visible warning
  phrases for `TrustedAccessForCyber` while keeping the raw event payload for
  inspection. Upstream TUI and app-server references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L1203-L1222`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/model.rs#L151-L155`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/safety_check_downgrade.rs#L246-L311`.
- Live app-server thread metadata notifications: pushed
  `thread/status/changed`, `thread/name/updated`, `thread/archived`, and
  `thread/deleted` frames are applied locally to the cached sidebar list so a
  stale `thread/list` resource does not hide the update. Status/name updates for
  the selected thread also update the live snapshot title/status. Archive and
  delete remove the thread from the sidebar cache and mark the selected snapshot
  status as `archived` or `deleted`; backend list refresh remains the durable
  source of truth. Upstream notification payload references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1438-L1479`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L3380-L3399`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/thread_status.rs#L25-L129`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/thread_name_websocket.rs#L33-L181`.
- Live turn snapshot notifications: pushed `turn/plan/updated`,
  `turn/diff/updated`, and experimental `turn/moderationMetadata` are reduced
  locally instead of forcing a `thread/read` refresh. Plan updates overwrite the
  live plan item for the turn; diff and moderation metadata use visible raw
  fallback items until the local UI model gets a dedicated turn-diff/metadata
  surface. `serverRequest/resolved` is treated as local cleanup no-op because
  fast-ui currently auto-responds to pending requests and does not hold a
  pending-request store in the live snapshot. Upstream payload references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1352-L1362`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1454-L1475`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L1625-L1670`.
- Live app-server connection-scoped command/process notifications:
  `command/exec/outputDelta`, `process/outputDelta`, and `process/exited` are
  reduced locally into provisional `CommandExecution` items keyed by
  `processId` / `processHandle`, with base64 output decoded incrementally,
  cap markers preserved, and `process/exited` status/exit code/buffered output
  applied without forcing a `thread/read` refresh. Upstream payload and
  lifecycle references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1106-L1155`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1160-L1233`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L1648-L1652`.
- Live app-server compatibility/lifecycle notifications: deprecated
  `item/fileChange/outputDelta` accumulates visible raw apply-patch text,
  `item/mcpToolCall/progress` keeps MCP calls running and surfaces progress
  text while preserving final `item/completed` result/error/duration data,
  `thread/compacted` inserts the context compaction lifecycle item,
  `model/rerouted` inserts a lifecycle divider, `model/safetyBuffering/updated`
  keeps the transient buffering state visible as raw diagnostic data, and
  `deprecationNotice` renders a visible diagnostic item. Upstream method and
  payload references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L1648-L1675`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1359-L1360`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1383-L1384`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/README.md#L1416-L1419`.
- Live app-server remaining protocol notifications: pushed `thread/started`,
  `thread/unarchived`, and `thread/closed` are now recognized by the sidebar
  cache reducer; `thread/goal/updated`, `thread/goal/cleared`,
  `thread/settings/updated`, `thread/tokenUsage/updated`, `hook/started`,
  `hook/completed`, `item/autoApprovalReview/started`,
  `item/autoApprovalReview/completed`, `rawResponseItem/completed`,
  `fuzzyFileSearch/sessionUpdated`, and `fuzzyFileSearch/sessionCompleted`
  are reduced locally instead of forcing a `thread/read` refresh. The runtime
  keeps these as small local state/raw diagnostic items until fast-ui grows
  dedicated goal/settings/token/search/review models; hook notifications stay
  visible because the TUI renders hook lifecycle cells. Upstream method,
  payload, and TUI behavior references:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs#L1620-L1685`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1426-L1515`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/hook.rs#L142-L154`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/hook_lifecycle.rs#L17-L67`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/settings.rs#L357-L373`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/app/tests.rs#L4650-L4680`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.schemas.json#L11215-L11360`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L1329-L1333`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/src/fuzzy_file_search.rs#L173-L218`.
- App-server client request params now have local JSON-shape coverage for
  `thread/name/set`, `thread/goal/get`, `thread/goal/set`,
  `thread/goal/clear`, `thread/metadata/update`, `thread/compact/start`,
  `thread/loaded/list`, `thread/turns/list`, `thread/items/list`, and
  `thread/unsubscribe`. These stay as small local helper tests until the UI
  needs the runtime operations; the shapes mirror upstream typed params and TUI
  call sites:
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/app_server_session.rs#L617-L626`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/app_server_session.rs#L870-L888`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/app_server_session.rs#L923-L1018`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L645-L665`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L781-L878`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L939-L941`,
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1225-L1245`,
  and
  `https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1306-L1354`.
- App-server pushed-frame transport coverage now checks invalid JSON frames,
  unknown JSON-RPC frames skipped before the next valid notification, and a
  closed stream after a visible assistant delta. The reducer preserves the
  partial delta locally, then the refresh plan schedules one snapshot recovery
  and stops the stream. The snapshot recovery mapper now has pure Rust coverage
  proving the server snapshot replaces that partial local state with final
  text/status without introducing repeated polling. The missing-terminal path
  where thread status becomes idle without `turn/completed` now refreshes
  without stopping the stream and converges through the same mapper.
- Fake app-server transport coverage now also forces a WebSocket close during
  an active turn, reconnects on a fresh WebSocket, resubscribes with
  `thread/resume`, receives post-reconnect live frames, and closes only on
  `turn/completed`. This keeps normal streaming on WS notifications rather than
  repeated `thread/read` polling.

## Real-model capture prompt

Run three separate responses to the same prompt in CLI/app-server mode:

```text
You are testing a conversation UI. Please exercise the full Codex conversation
surface in one turn: think briefly, inspect files, run a tiny command, create a
small code block in your answer, mention that you would spawn a subagent if the
tool is available, and finish with a concise summary. Prefer small incremental
output chunks over a single final paragraph.
```

Capture requirements:

- model: `gpt-5.4-mini`
- effort: `low`
- save raw event streams under `.agents/artifacts/0116-real-cli-captures/`
- save a normalized event-category summary next to each raw stream
- never run against the user's live port `10000`
- do not make this a mandatory pre-commit gate

Use `.agents/scripts/0123-codex-long-conversation-capture.py` for the current
app-server WS version of this check. It starts on `10130` by default, runs three
turns with `gpt-5.4-mini` low effort, writes raw `frames.jsonl`, final
`thread/read`, per-turn event counts, agent-delta sizes, and a coarse
`incremental_deltas` / `batched_deltas` classification.

Use `.agents/scripts/0125-codex-cli-json-long-conversation-capture.py` for the
CLI JSON version of this check. It runs three separate `codex exec --json`
captures with `gpt-5.4-mini`, `model_reasoning_effort="low"`, and read-only
sandboxing, then writes raw JSONL, stderr, final message, and summary counts
under `.agents/artifacts/0125-codex-cli-json-long-conversation-capture/`.

Latest CLI JSON capture:

- `20260706T200445Z` completed all three read-only runs with return code `0`
  and no JSON parse errors.
- Runs 1 and 2 each emitted `thread.started`, `turn.started`,
  `item.started` for command execution, three `item.completed` events, and
  `turn.completed`.
- Run 3 emitted the same event families with more command churn:
  11 `item.started`, 17 `item.completed`, one `thread.started`, one
  `turn.started`, and one `turn.completed`.
- This capture did not naturally produce warning, error, abort, MCP,
  compaction, or file-change events, so those remain deterministic reducer-test
  cases rather than proven real-CLI observations.

## Deterministic tests to add first

1. Add the manifest-backed semantic scorer and its fixture tests. The first
   passing slice should compare user messages, assistant markdown, fenced code
   as normal assistant content, warnings/errors, and fixture-backed summary rows.
2. Add reducer chaos tests for remaining stale/duplicate post-reconnect frames.
   Expected behavior must be explicit for each case: ignore, update, mark
   failed, or surface diagnostic.
3. Extend `src/main_test.rs` with transformed `oss-story.jsonl` deltas so many
   small assistant chunks update the live snapshot before completion.
4. Add real-app-server reconnect evidence: confirm whether app-server replays
   frames emitted while the client is disconnected, then decide whether snapshot
   recovery should remain the convergence fallback for that exact gap.
5. Keep browser E2E until the end. Extend `scripts/e2e/live-submit-refresh.sh`
   only after Rust coverage proves the protocol and render semantics.

## First implementation slice

Build the committed, manifest-backed semantic parity scorer and one small
fixture-backed Rust/protocol chaos batch. Collab/subagent labels remain important
follow-up scope, but they should not preempt the scorer/realtime regression
boundary unless the selected fixture requires them.

Status 2026-07-07: the manifest-backed scorer is now the active progress
meter. It reports `100.0%` in-scope semantic coverage and `97.6%` mapped parity
coverage after adding Rust-backed final reasoning summary evidence. The only
remaining mapped Phase 1 debt is `file_change_diff`, which requires Desktop or
browser capture approval to compare Undo/Review interaction and exact spacing.
The scorer reports this as an explicit approval gate instead of a normal next
Rust task.
Post-review hardening: the scorer now compares nested metadata with stable key
ordering, detects approval gates across all rule rows, and labels fixture
evidence fields as evidence metadata rather than proof of generated render
capture. Run `node .agents/scripts/0149-conversation-parity-semantic-score.mjs
--self-test` after scorer changes to keep those review regressions pinned.
Use `.agents/scripts/0150-file-change-diff-capture-compare.mjs --plan` before
requesting/running capture; the script only compares existing DOM dumps and does
not start browser, dev server, or E2E.
