# Dynamic Codex UI Reference Report

## Scope

This report resumes the interrupted work on dynamic Codex UI behavior:
layout and font fixes, live status rows, Knight Rider text spinner, streaming
terminal output, streaming diffs, subagents, background tool/process activity,
and scroll behavior. It uses the recovered Codex transcript and CMM-indexed
reference repos under `~/stuff`.

## Recovered Transcript Context

Main historical thread:

```text
id: 019f1a85-3eec-73d1-b9ad-f9e5f1d31590
cwd: /var/home/shirk3y/work/llm-archive
rollout: ~/.codex/sessions/2026/06/30/rollout-2026-06-30T23-52-47-019f1a85-3eec-73d1-b9ad-f9e5f1d31590.jsonl
title: check ~/stuff/codex, use ~/bin/-cmm, analyze tui rendering code...
```

Important recovered decisions:

- The UI should not reuse Codex TUI `HistoryCell`, `Renderable`, `Buffer`, or
  terminal layout concepts for the rich renderer.
- The correct boundary is rollout/app-server semantic history, then a
  fast-ui-owned display model.
- Dynamic behavior work was interrupted after starting Phase 2/3:
  CSS-only Knight Rider spinner, terminal output cleanup, auto-scroll, and
  colored diff support.
- The recurring Dioxus build issue was browser-only APIs leaking into the
  server/fullstack target. Current direction is browser behavior in JS assets
  or strictly `wasm32` guarded code.

Related DB recovery thread:

```text
id: 019f1d65-461d-7663-b8d9-c68df22ba3b9
rollout: ~/.codex/sessions/2026/07/01/rollout-2026-07-01T13-16-44-019f1d65-461d-7663-b8d9-c68df22ba3b9.jsonl
topic: disappeared Dioxus thread, provider mismatch, codex-db skill creation
```

## Existing Project Notes

Relevant local plans already exist:

- `.agents/plans/0039-desktop-oracle-harness.md`
- `.agents/plans/0046-codex-ui-reference-analysis.md`
- `.agents/plans/0047-live-interaction-patterns.md`
- `.agents/plans/0048-phase2-3-implementation.md`

The current report supersedes none of them. It connects them to the actual
dirty working tree and the recovered transcript.

## CMM Indexed References

Confirmed indexed projects:

- `var-home-shirk3y-stuff-opencode`
- `var-home-shirk3y-stuff-simple-codex-client`
- `var-home-shirk3y-stuff-codex-app-server-web`
- `var-home-shirk3y-stuff-pocket-codex`
- `var-home-shirk3y-stuff-paseo`
- `var-home-shirk3y-stuff-codex`
- `var-home-shirk3y-work-codex-fast-ui`
- `var-home-shirk3y-work-codex-fast-ui-extracted`

## Current Working Tree State

Dirty files relevant to this work:

- `Cargo.toml` and `Cargo.lock`: added `similar = "2.5"`.
- `src/hooks/diff.rs`: new `render_colored_diff` using `similar::TextDiff`.
- `src/hooks/terminal.rs`: already has `strip_ansi` and `collapse_tool_output`
  with regression tests.
- `src/hooks/run_status.rs`: maps some `ThreadItem` variants to status labels.
- `src/hooks/auto_scroll.rs`: Rust hook is now a target-agnostic stub.
- `public/autoscroll.js`: owns browser scroll detection and scroll-to-bottom.
- `src/components/status_bar.rs`: fixed Dioxus `use_memo` signature and removed
  old spinner props.

Important caveat: `public/autoscroll.js` is functional but materially simpler
than opencode's `createAutoScroll`. It lacks nested scrollable-region handling,
programmatic-scroll guards, resize observer handling, and working/settling
state.

## Reference Repos To Steal From

### opencode

Best source for live interaction behavior.

CMM anchors:

- `packages/ui/src/hooks/create-auto-scroll.tsx:createAutoScroll`
- `packages/tui/src/ui/spinner.ts:createFrames`
- `packages/tui/src/ui/spinner.ts:createColors`
- `packages/tui/src/util/collapse-tool-output.ts`
- `packages/session-ui/src/components/session-diff.ts`

What to steal:

- Auto-scroll state machine:
  `markAuto`, `isAuto`, `userScrolled`, `distanceFromBottom`,
  nested `[data-scrollable]` detection, `ResizeObserver`, and bottom-locking
  during active/settling work.
- Spinner semantics:
  bidirectional trail, hold frames, inactive dim color, configurable width.
  Fast-ui can keep CSS-only animation, but should borrow opencode's visual
  timing and "active text scanner" concept.
- Terminal collapse:
  max lines plus max chars, overflow boolean, show-more affordance.
- Diff viewer:
  file tree plus line-color diff rendering. Fast-ui has the pure data function,
  but not the streaming UI.

### simple-codex-client

Best source for Codex run state and assistant-ui markdown.

CMM anchors:

- `frontend/derive-run-status.ts:deriveRunStatus`
- `frontend/derive-run-status.ts:findRunningTool`
- `components/assistant-ui/markdown-text.tsx`
- `components/assistant-ui/tool-fallback.tsx`
- `frontend/codex-sse-parser.ts`

What to steal:

- Full run status state machine:
  failed, interrupted, completed, waiting approval, submitting approval,
  running tool, plan step, finalizing, diff-ready, commentary/reasoning active.
- Tool descriptions from command args and plan `[>]` marker extraction.
- Markdown visual rules:
  code headers, copy affordance, GFM table styling, list indentation,
  blockquote styling, inline code styling.
- SSE chunk reassembly if fast-ui connects to live app-server streams.

### codex-app-server-web

Best source for app-server protocol compatibility and runtime services.

CMM anchors:

- `src/lib/codex-runtime/types.ts:ChatEntry`
- `src/lib/codex-runtime/services/terminal-service.ts:appendOutput`
- `src/lib/codex-runtime/terminal-output.ts:sanitizeTerminalOutput`
- `src/lib/codex-runtime/services/approval-service.ts:mapRequest`
- `src/lib/codex-ui-runtime.ts:requestCompat`

What to steal:

- `ChatEntry`/runtime snapshot shape as an intermediate model.
- Terminal service pattern:
  sanitize output, append line records, cap retained output with
  `MAX_TERMINAL_LINES`.
- Approval request mapping and modal state.
- Compatibility layer around Codex app-server method names and fallbacks.

### pocket-codex

Best source for local rollout JSONL ingestion.

CMM anchors:

- `crates/pocket-codex-codex/src/rollout.rs:read_transcript`
- `crates/pocket-codex-codex/src/rollout.rs:command_title`
- `crates/pocket-codex-codex/src/rollout.rs:strip_ansi`
- `crates/pocket-codex-codex/src/rollout.rs:rollout_path_for_thread`

What to steal:

- Message-only JSONL parsing.
- Merging `function_call_output` into the originating `function_call`.
- Command title extraction.
- Char-wise ANSI stripping and tests.

Fast-ui already has a partial port of `strip_ansi` and collapse tests. It still
needs stronger output-to-command association for local transcript rendering.

### Codex Source

Best source for authoritative semantic conversion.

CMM anchors:

- `codex-rs/app-server-protocol/src/protocol/thread_history.rs:build_turns_from_rollout_items`
- `codex-rs/app-server-protocol/src/protocol/thread_history.rs:ThreadHistoryBuilder.handle_event`
- `codex-rs/app-server-protocol/src/protocol/thread_history.rs:ThreadHistoryBuilder.handle_rollout_item`
- `codex-rs/tui/src/chatwidget/tool_lifecycle.rs:on_sub_agent_activity`

What to steal:

- Rollout JSONL should be materialized through app-server-like `Turn` history,
  not rendered raw.
- Visibility and grouping should follow Desktop/app-server semantics, then
  render in fast-ui's own Dioxus components.
- Subagent and background activity should be treated as lifecycle/tool events,
  not generic raw rows.

### Extracted Desktop Bundle

Best source for display parity.

Known anchors from `.agents/plans/0039-desktop-oracle-harness.md`:

- Display item mapper: function `xJ`
- Event visibility table: variable `pk`
- Streaming reducer: function `zi`

Use it only as oracle/reference. Do not import minified Desktop code into
production.

## Current Fast-UI Coverage

Implemented or partially implemented:

- Static local transcript rendering.
- Markdown conversion via `comrak`.
- Dispatcher branches for many dynamic `ThreadItem` variants.
- `CommandExecView` with collapsible details and output block.
- `FileChangeView` with resource card plus diff card stack.
- `strip_ansi`, `collapse_tool_output`, and tests.
- `render_colored_diff` data function with tests.
- `RunStatus` for command/MCP/dynamic/web-search/reasoning/plan basics.
- CSS-only Knight Rider component.
- JS-based auto-scroll helper.

Weak or missing:

- `McpToolCallView` returns empty.
- `DynamicToolCallView` returns empty.
- `SubAgentActivityView` is only a text row.
- No real approval flow UI.
- No streaming SSE/app-server state integration.
- No command output streaming UI with 10-row live growth then post-completion
  collapse.
- No scroll anchor restoration for prepended history.
- `auto_scroll.rs` state is not connected to the JS helper.
- `StatusBar` uses Unicode glyphs and generic color classes, not Desktop
  parity icons/labels.
- `KnightRiderSpinner` ignores `trail_steps` and always renders literal
  `Loading...`.
- `render_colored_diff` is not integrated into file/tool rendering.
- Markdown has GFM parsing, but visual styling still needs the
  `simple-codex-client` patterns.

## Highest Value Implementation Order

1. Stabilize build and tests for current dirty work:
   run a clean `cargo test --features web`, then Dioxus web build via
   `.agents/scripts/0042-stop-stale-dioxus.sh` and
   `.agents/scripts/0044-start-dioxus-web.sh`.

2. Finish status row model:
   port simple-codex-client's state ordering into Rust and make labels match
   Desktop: `Running: ...`, `Ran: ...`, `Thinking`, `Thought for ...`,
   `Waiting for approval`, `Interrupted`, `Failed`.

3. Replace empty tool views:
   implement `McpToolCallView` and `DynamicToolCallView` using
   `CommandExecView`'s collapsible shape plus status row integration.

4. Upgrade auto-scroll:
   either port opencode's full state machine to `public/autoscroll.js`, or make
   a proper `wasm32` Dioxus hook. Keep server target clean. Include nested
   `[data-scrollable]` handling and programmatic-scroll guard.

5. Integrate terminal output:
   apply `strip_ansi` before render, cap live terminal output to 10 rows,
   expose overflow, and collapse once done.

6. Integrate streaming diff:
   connect `render_colored_diff` to `FileDiffCard` and command/tool output
   where a patch is being streamed. Use green/red/context classes and stable
   monospace layout.

7. Add subagent/background process views:
   model them as lifecycle/tool rows with status, duration, and expandable
   details rather than raw text.

8. Apply markdown/style fixes:
   port assistant-ui markdown class patterns: code header, copy button, table
   borders, inline code, lists, blockquotes, and better heading scale.

9. Verify with oracle fixtures:
   use `.agents/scripts/0033-analyze-session-types.mjs` and
   `.agents/scripts/0045-compare-threads.sh`, then compare against Codex
   Desktop/codex-web DOM captures.

## Suggested Regression Tests

- `run_status`:
  running command, completed command, failed command, MCP running/completed,
  dynamic tool success/fail, empty reasoning hidden.
- `terminal`:
  ANSI CSI, OSC with BEL, OSC with ST, carriage returns, line truncation, char
  truncation without UTF-8 slicing panic.
- `diff`:
  insert, delete, replace, context lines, empty input.
- transcript normalization:
  `function_call` plus `function_call_output` merge into one command item.
- visibility:
  empty MCP/dynamic rows hidden only when Desktop hides them, not because fast-ui
  component is empty.

## Key Risk

The project currently mixes two paths:

- raw local JSONL rendering
- app-server/Desktop-like semantic rendering

The report and prior plans agree: the durable route is to normalize rollout
records into app-server-like history, apply Desktop visibility/grouping rules,
then render Dioxus components. Direct raw JSONL rendering will keep producing
wrong status rows, duplicate work rows, hidden/visible mismatches, and shallow
dynamic items.
