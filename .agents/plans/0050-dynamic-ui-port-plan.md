# Dynamic UI Port Plan

## Goal

Bring `codex-fast-ui` from mostly static transcript rendering to dynamic
Codex-style rendering for running tools, terminal streams, diffs, approvals,
subagents, background activity, markdown, and scroll behavior.

Primary references:

- `opencode`: live interaction behavior
- `simple-codex-client`: run status and markdown UI
- `codex-app-server-web`: protocol/runtime/approval/terminal services
- `pocket-codex`: local rollout JSONL parsing
- `~/stuff/codex`: authoritative rollout to app-server history semantics
- `extracted/`: Desktop display oracle

## Phase 0 - Stabilize Current Dirty Work

Deliverable: current partial ports compile and have focused tests.

Tasks:

- Run `.agents/scripts/0042-stop-stale-dioxus.sh` before trusting web build
  errors.
- Run `cargo test --features web`.
- Fix compile/test failures from current dirty files:
  `src/hooks/diff.rs`, `src/hooks/run_status.rs`, `src/hooks/auto_scroll.rs`,
  `src/hooks/terminal.rs`, `src/components/status_bar.rs`,
  `public/autoscroll.js`.
- Keep browser-only behavior out of fullstack server builds. Use either
  `public/*.js` or strict `#[cfg(target_arch = "wasm32")]` modules.

Tests:

- Existing terminal tests must pass.
- Existing diff tests must pass.
- Add run-status tests before expanding behavior.

## Phase 1 - Canonical Dynamic Item Model

Deliverable: fast-ui has a stable intermediate display model that is not raw
JSONL and not TUI-shaped.

Source to port from:

- `~/stuff/codex`: `ThreadHistoryBuilder`, `build_turns_from_rollout_items`
- `codex-app-server-web`: `ChatEntry`, `RuntimeSnapshot`
- `pocket-codex`: `read_transcript`
- `extracted/`: Desktop visibility/display rules

Tasks:

- Define a small fast-ui display model for visible rows:
  message, reasoning, command, MCP tool, dynamic tool, file change, approval,
  web search, subagent, background process, image, raw fallback.
- Normalize local rollout records into this model before rendering.
- Merge `function_call_output` into the originating `function_call`.
- Stop rendering raw lifecycle noise directly.
- Keep Desktop visibility decisions as explicit tests.

Tests:

- `function_call` plus `function_call_output` becomes one command item.
- Empty reasoning is hidden.
- Developer/system/context setup is hidden.
- File changes group as resource card plus diff card.
- MCP/dynamic tool visibility matches Desktop oracle fixtures.

## Phase 2 - Run Status Rows

Deliverable: every active/completed dynamic item has a compact Codex-style
status row.

Source to port from:

- `simple-codex-client/frontend/derive-run-status.ts`
- `codex-app-server-web` runtime state services
- Desktop screenshots/DOM for labels and visibility

Tasks:

- Expand `RunStatusKind` beyond current basic states:
  running, ran, thinking, thought, waiting approval, submitting approval,
  planning, finalizing, diff-ready, failed, interrupted.
- Add command/tool description extraction:
  shell command first line, MCP `server:tool`, dynamic `namespace:tool`.
- Use turn duration from transcript/app-server data when available:
  `event_msg.task_complete.duration_ms`.
- Render labels:
  `Running: ...`, `Ran: ...`, `Thinking`, `Thought for ...`,
  `Waiting for approval`, `Failed: ...`, `Interrupted`.
- Replace placeholder glyph choices with Desktop-compatible icon/spacing
  behavior.

Tests:

- Running command -> `Running: <cmd>`.
- Completed command -> `Ran: <cmd>`.
- Failed command -> `Failed: <cmd>`.
- Empty reasoning -> no status row.
- Completed reasoning with duration -> `Thought for X.Xs`.
- Approval pending -> waiting state.

## Phase 3 - Tool Views

Deliverable: command, MCP, dynamic tool, web search, and background process rows
render consistently.

Source to port from:

- `opencode`: tool output collapse, terminal presentation
- `simple-codex-client`: tool fallback components
- `codex-app-server-web`: approval and runtime services

Tasks:

- Replace empty `McpToolCallView`.
- Replace empty `DynamicToolCallView`.
- Upgrade `SubAgentActivityView` from plain text to lifecycle/status row.
- Add background process view using same collapsible tool pattern.
- Keep `CommandExecView` as the base visual pattern, but make status label and
  output policy shared.
- Add error state styling and collapsed/expanded affordances.

Tests:

- MCP running/completed/failed produce visible status rows.
- Dynamic tool success/failure renders useful label.
- Subagent activity is visible only when Desktop would show it.
- Tool errors show error text without exposing raw JSON unless expanded.

## Phase 4 - Terminal Streaming

Deliverable: terminal output behaves like live Codex tool output.

Source to port from:

- `opencode`: `collapseToolOutput`
- `codex-app-server-web`: `TerminalService.appendOutput`
- `pocket-codex`: `strip_ansi`

Tasks:

- Apply `strip_ansi` before display.
- Keep live terminal output growing to max 10 rows.
- Auto-scroll terminal output to bottom while command is running.
- Collapse output after command completion.
- Add show-more affordance when lines/chars overflow.
- Mark terminal/code output containers with `data-scrollable`.

Tests:

- CSI ANSI stripped.
- OSC BEL/ST ANSI stripped.
- Long output truncates by line and char.
- Nested terminal scroll does not pause thread auto-scroll.

## Phase 5 - Streaming Diff

Deliverable: file edits and streamed patch output render as colored diffs.

Source to port from:

- `opencode`: session diff and diff viewer ideas
- Current fast-ui: `src/hooks/diff.rs`
- Desktop oracle: file change stack alignment

Tasks:

- Integrate `render_colored_diff` into `FileDiffCard`.
- Render additions, deletions, and context lines with stable monospace layout.
- Add file summary row: `Created/Edited N files`.
- Preserve Desktop stack:
  summary label, document resource card, diff card with `+N/-N`, Undo, Review,
  Details.
- Support streaming partial diff content without layout jumps.

Tests:

- Insert/delete/replace/context diff output.
- Empty diff does not render noisy card.
- Multi-file changes render stable order.

## Phase 6 - Auto-Scroll And Anchors

Deliverable: thread scroll behavior matches live assistant UX.

Source to port from:

- `opencode/packages/ui/src/hooks/create-auto-scroll.tsx`
- `simple-codex-client/thread-history-scroll-anchor.ts`
- Current `public/autoscroll.js`

Tasks:

- Upgrade `public/autoscroll.js` or replace with a wasm-only hook.
- Keep fullstack server build free of browser APIs.
- Add programmatic scroll guard like `markAuto`/`isAuto`.
- Add nested `[data-scrollable]` detection.
- Add `ResizeObserver` and `MutationObserver` bottom locking.
- Add scroll-to-bottom button state.
- Add prompt-send behavior: scroll last user bubble to top.
- Add history prepend anchor restoration.

Tests:

- User manual scroll disables bottom-follow.
- Scroll-to-bottom resumes bottom-follow.
- Streaming content keeps bottom locked when active.
- Nested code/tool scroll does not pause parent thread.
- Prepending history preserves visible anchor.

## Phase 7 - Markdown And Font/Layout Polish

Deliverable: rendered messages match Desktop/codex-web visual rhythm.

Source to port from:

- `simple-codex-client/components/assistant-ui/markdown-text.tsx`
- Desktop extracted CSS/DOM
- Existing screenshots/artifacts in `.agents/artifacts`

Tasks:

- Port markdown visual rules:
  headings, code headers, copy buttons, inline code, blockquotes, lists, GFM
  tables.
- Fix font sizes and line heights for compact transcript density.
- Remove noisy heading borders if Desktop does not show them.
- Ensure code blocks use horizontal scroll only.
- Keep user bubbles and assistant content aligned with Desktop rhythm.

Tests:

- Markdown fixture with h1/h2/h3, lists, table, inline code, fenced code,
  blockquote.
- DOM comparison against current Desktop/codex-web capture.

## Phase 8 - Live App-Server Streaming

Deliverable: fast-ui can render dynamic live sessions, not only static JSONL.

Source to port from:

- `simple-codex-client`: SSE parser
- `codex-app-server-web`: app-server compatibility/runtime services
- `~/stuff/codex`: generated app-server schemas

Tasks:

- Generate app-server schemas for the installed Codex version into
  `.agents/artifacts/`.
- Add an app-server client or fixture-driven stream simulator.
- Parse SSE chunks safely.
- Feed events through the same display model as JSONL fixtures.
- Add approval response path.

Tests:

- SSE chunk split across boundaries reassembles.
- Streaming command output updates existing command row.
- Streaming diff updates existing file-change row.
- Approval request appears and resolves.

## Verification Workflow

Run in this order:

```bash
.agents/scripts/0042-stop-stale-dioxus.sh
scripts/dev.sh web
scripts/check.sh
```

`scripts/dev.sh` is the default web launcher. It builds Tailwind, stops stale
Dioxus dev servers, starts or reuses `codex app-server`, and keeps the
app-server healthy during the dev session. Use `scripts/dev.sh blitz` only for
the secondary native renderer.

`scripts/check.sh` is the commit gate: Tailwind build, dev-launcher lock
regression, `cargo fmt -- --check`, `cargo clippy --all-targets`, `cargo test`,
and native smoke. Browser layout regressions should be reproduced as Rust-owned
tests per `.agents/todos/0052-rust-smoke-tests.md`; the old Playwright smoke
scripts are manual investigation tools only.

Use thread comparison only when changing renderer parity:

```bash
.agents/scripts/0045-compare-threads.sh
```

Use these artifacts:

- `.agents/artifacts/0030-current-codex-session.jsonl`
- `.agents/artifacts/0034-current-session-types.report.json`
- Desktop/codex-web captures from `.agents/artifacts/0028-*`, `0029-*`,
  `0037-*`, `0038-*`

## Commit Shape

Keep commits small:

- `feat(status): render dynamic run states`
- `feat(tools): render mcp and dynamic tool calls`
- `feat(terminal): collapse and sanitize command output`
- `feat(diff): render colored file changes`
- `feat(scroll): port live thread auto-scroll`
- `test(renderer): cover rollout normalization`

Do not mix broad layout polish with protocol/model changes.

## Stop Conditions

Stop and re-check Desktop/codex-web oracle before changing renderer behavior
when:

- A raw JSONL event is visible in fast-ui but hidden in Desktop.
- There is uncertainty about a lifecycle event label.
- A tool/status row duplicates another row.
- A change requires browser APIs in shared fullstack Rust.
- A dynamic item has no fixture covering it.
