# Dioxus App vs Codex CLI HistoryCell - Gap Analysis

Goal: reach CLI conversation feature parity first, then use the extracted
Desktop web bundle to fill visual/web-only gaps. CLI parity means equivalent
protocol coverage, lifecycle behavior, and readable Dioxus/Tailwind renderers;
it does not require copying ratatui layout details exactly.

## Evidence Sources

- `.agents/scripts/0060-analyze-codex-cli.sh` maps the CLI pipeline:
  app-server-protocol `ThreadItem` -> TUI `HistoryCell` implementations ->
  `ChatWidget` orchestration and streaming.
- `.agents/scripts/0059-analyze-codex-web.sh` maps extracted web assets. Use it
  after CLI parity to locate Desktop conversation, composer, pending request,
  markdown, scroll, review-mode, and shell behavior.
- `AGENTS.md` still applies for final visual parity: extracted Desktop/live DOM
  is the source of truth for web visibility, labels, spacing, and affordances.

## Overall Completeness

| Layer | % | Notes |
|---|---:|---|
| Local `ThreadItem` dispatch (`render/mod.rs`) | 100% | All current local variants have render arms. |
| Local component coverage | 60% | Current variants render, but several are thin and `ReasoningView` intentionally returns empty. |
| CLI protocol coverage | 55% | Static `thread/read` mapping now preserves rich user content, hook prompts, MCP app context/result JSON, dynamic tool args/content items, and web-search action payloads. Still missing approval/user-input request models and live request/notification state. |
| CLI render/lifecycle coverage | 35% | Basic message/tool/file cells exist; streaming, approvals, request-user-input, command grouping, notices, hooks, and full status lifecycle are missing. |
| App-server live behavior | 35% | Uses `thread/list`, `thread/read`, `thread/start`, and `turn/start`; live updates are polling-based, not SSE/push/in-place mutation. |
| Desktop web parity | Deferred | Phase 2 after CLI parity; use `0059` and live DOM captures for visual rules. |

## Baseline

The Dioxus app currently renders local `types::ThreadItem` variants through
`render/mod.rs:render_item()`. It also talks to app-server for thread list/read
and prompt submit, then polls `thread/read` during active turns.

The CLI has richer source material:

- `app-server-protocol/src/protocol/v2/item.rs` has the canonical item model,
  including `HookPrompt` and structured `UserMessage.content`.
- `tui/src/history_cell/` has the main render cells:
  `approvals.rs`, `exec.rs`, `hook_cell.rs`, `mcp.rs`, `messages.rs`,
  `notices.rs`, `patches.rs`, `plans.rs`, `request_user_input.rs`,
  `search.rs`, `separators.rs`, and `session.rs`.
- `tui/src/chatwidget/` owns orchestration: `protocol.rs`, `streaming.rs`,
  `tool_lifecycle.rs`, `hook_lifecycle.rs`, `permission_popups.rs`,
  `protocol_requests.rs`, `turn_lifecycle.rs`, `turn_runtime.rs`, `usage.rs`,
  `warnings.rs`, and related modules.

Important: some items are not component-only ports. If the local type model and
mapper cannot represent the CLI/app-server-protocol item, the component will
never receive data.

## Phase 1 - CLI Parity

### Protocol/model gaps first

| Area | Current state | CLI/app-server source | Required work |
|---|---|---|---|
| Rich user messages | `UserMessage { content: Vec<UserInput> }` mapped from `thread/read`; renderer still projects text only | `ThreadItem::UserMessage { content: Vec<UserInput> }`, `messages.rs` | Render text elements, images, skills, mentions, and labels instead of flattening to text. |
| Hook prompts | Static `HookPrompt` item and simple renderer exist | `ThreadItem::HookPrompt`, `hook_cell.rs`, `hook_lifecycle.rs` | Add live lifecycle state, coalescing, and completion behavior. |
| Approvals | Local request/response model and app-server response path exist; current UX auto-accepts instead of prompting | `approvals.rs`, `permission_popups.rs`, app-server request methods | Keep auto-approve/no-prompt mode for now; later add gated pending approval cards and completed transcript rows. |
| Request user input | Local request model and response path exist; current UX auto-submits an empty answer map instead of prompting | `request_user_input.rs`, `protocol_requests.rs` | Keep no-prompt mode for now; later add gated question/answer/secret-capable UI and completed transcript rows. |
| Dynamic tools | Static items preserve namespace, arguments, content items, success, duration | app-server-protocol dynamic tool item + `tool_lifecycle.rs` | Render arguments/content details and add live started/completed transitions. |
| MCP tools | Static items preserve arguments, app context, legacy resource URI, plugin ID, result/error JSON, duration | `mcp.rs`, app-server-protocol MCP item | Render structured content/images/errors and add live progress/started/completed transitions. |
| Plan/reasoning deltas | Static item text | `streaming.rs`, plan/agent delta notifications | Add in-place update model for active item deltas. |
| Notices/usage/warnings | Mostly absent | `notices.rs`, `usage.rs`, `warnings.rs` | Add explicit notice/status item types where CLI surfaces them. |

### Conversation UI gaps from CLI audit

These are the highest-risk missing CLI conversation features after the static
model-mapping pass:

| Area | CLI evidence | Local evidence | Missing work |
|---|---|---|---|
| App-server requests | `chatwidget/protocol_requests.rs` handles command approval, file-change approval, permissions approval, MCP elicitation, and `ToolRequestUserInput`. | JSON-RPC pushed frames are classified; request frames can be retained and answered. Current submit flow auto-responds without prompting. | Extend coverage from submit-time frames to the live notification/event stream; keep prompts disabled unless explicitly requested. |
| Live notifications | `streaming.rs`, `command_lifecycle.rs`, `tool_lifecycle.rs`, `turn_lifecycle.rs` mutate active transcript state from deltas and item lifecycle events. | `main.rs` polls `thread/read` after submit. | Add event stream/in-place item mutation, keep polling fallback. |
| Command lifecycle | CLI groups active exec cells, appends output deltas, tracks process id/source/actions, unified exec waits, and terminal interaction. | Local `CommandExecution` has command/cwd/status/output/exit/duration only. | Preserve process/source/actions and implement active grouped command state. |
| Request user input | `history_cell/request_user_input.rs` renders completed/interrupted questions, secret answers, notes, unanswered state. | No local request model, renderer, or response method. | Add pending and completed request-user-input model, UI, and submit response path. |
| Approvals/reviews | `history_cell/approvals.rs` covers approvals, denial, timeout, session approval, network policy amendments, guardian reviews. | No local approval request/decision model. | Add pending approval cards and completed decision transcript rows. |
| Notices/status/usage | `notices.rs`, `rate_limits.rs`, `usage.rs`, `warnings.rs`, `status_surfaces.rs`. | Only simple top-level notice/banner. | Add transcript-visible notices and status/usage surfaces needed for CLI parity. |

### Component gaps

| Component | Current state | CLI reference | Gap |
|---|---|---|---|
| `UserMessageView` | Basic bubble | `messages.rs` | Structured spans/content, files/images, and input labels. |
| `AgentMessageView` | comrak HTML | `messages.rs`, markdown render modules | Better link/file handling, phase/tail state, code block behavior. |
| `ReasoningView` | Empty | `messages.rs` reasoning summary cells | Implement CLI-visible reasoning summary for Phase 1; Phase 2 may hide it to match Desktop. |
| `PlanView` | Basic collapsible markdown | `plans.rs` | Proposed/update labels, checkbox state, streaming plan tail, source reflow. |
| `CommandExecView` | Collapsible command/output | `exec.rs`, `exec_cell/` | Multi-state lifecycle, output line formatting, terminal interaction, running/completed state. |
| `McpToolCallView` | Basic result/error | `mcp.rs` | Progress, duration, content item rendering, image output, detailed errors. |
| `DynamicToolCallView` | Label and normalized status | `tool_lifecycle.rs` | Arguments, namespace/tool identity, output content items, duration. |
| `WebSearchView` | Thin search label | `search.rs` | Search/open/find action details and completed state. |
| `FileChangeView` | Resource + diff card | `patches.rs` | Verify summary accuracy, approval state, and diff metadata. |
| `ImageView` | Path label | `messages.rs` / image tool helpers | Header/status styling and image/file labels. |
| `CollabAgentView` | Thin label | event mapping + tool lifecycle | Tool-specific labels and status transitions. |
| `SubAgentActivityView` | Thin label | event mapping + tool lifecycle | Rich activity text and state. |

### Non-item and lifecycle gaps

| Feature | CLI source | Work |
|---|---|---|
| Session/header/status context | `session.rs`, `session_header.rs`, `status_surfaces.rs` | Add enough shell/status UI to expose current model/thread/runtime state. |
| Turn separator/work summary | `separators.rs`, `turn_runtime.rs` | Wire existing `Turn.work_duration_ms` / `WorkSummaryView` or replace with a turn-level renderer. |
| Streaming | `streaming.rs`, protocol delta notifications | Replace or augment polling with an event stream and active-item mutation. |
| Approvals | `approvals.rs`, `permission_popups.rs` | Render requests and send responses through app-server protocol methods. |
| Request user input | `request_user_input.rs`, `bottom_pane/request_user_input/` | Render questions, choices, secret inputs, and submit response. |
| Hooks | `hook_cell.rs`, `hook_lifecycle.rs`, app-server-protocol `HookPrompt` | Pending/revealed/completed lifecycle with coalescing. |
| Notices | `notices.rs`, `usage.rs`, `warnings.rs` | Token usage, update notices, warnings, and account/status messages. |

## App-server Live Mode

Current app-server integration is not static-only. The app already uses:

- `thread/list`
- `thread/read`
- `thread/start`
- `turn/start`
- polling refresh during active turns

The missing CLI-parity piece is push/in-place streaming:

- Subscribe to app-server notifications or equivalent SSE/WebSocket source.
- Map `item_started`, `delta`, `completed`, approval requests, user-input
  requests, MCP progress, and plan/agent deltas into local state.
- Mutate the active turn/item instead of waiting for whole-thread polling.
- Keep polling as a fallback until event streaming is proven stable.

## Phase 2 - Desktop Web Gap Pass

After CLI parity, use `0059` plus extracted/live Desktop evidence for web-only
gaps. The web bundle matters for:

- Visibility rules: which CLI-visible cells Desktop hides, collapses, or groups.
- Layout/grouping: turn alignment, indentation, cards, diff placement, and side
  panel behavior.
- Labels and affordances: exact button labels, icons, copy/review/undo/details,
  hover states, and collapse controls.
- Composer/shell behavior: model controls, queued prompts, pending requests,
  status banners, empty/loading states, and thread selection.
- Web rendering details: markdown links, local file links, image previews,
  truncation, scroll/autoscroll, virtualization, and copy interactions.

Do not block Phase 1 on Desktop visual parity. Do use Desktop evidence before
declaring final parity for any visible conversation block.

## Priority

1. Add app-server frame classification and a local live-event/request queue:
   preserve JSON-RPC responses, server requests, and server notifications
   instead of discarding non-matching method frames. Done for submit-time frames.
2. Keep active UX in auto-approve/no-prompt mode: new threads request
   `approvalPolicy: "never"`, and fallback pushed requests auto-respond for
   command approval, file approval, permissions approval, MCP elicitation, and
   request-user-input. Pending request cards stay dormant until explicitly
   re-enabled.
3. Add live notification handling for started/completed/delta-capable items and
   mutate active turn/item state, keeping polling as fallback.
4. Finish local `types::ThreadItem` and transcript/app-server mapping gaps for
   approval decisions, request-user-input results, notices, usage, warnings,
   command process/source/actions, and collab/subagent metadata.
5. Implement CLI-parity renderers for existing visible basics:
   `AgentMessageView`, `UserMessageView`, `CommandExecView`, `McpToolCallView`,
   `DynamicToolCallView`, `PlanView`, and `WebSearchView`.
6. Implement `ReasoningView` for CLI parity, but mark it as visibility-gated for
   Phase 2 Desktop parity.
7. Wire turn-level work summaries using existing `Turn.work_duration_ms` and
   `WorkSummaryView` or a replacement turn separator.
8. Add hook prompt lifecycle end to end.
9. Add notices/usage/warnings/status surfaces needed for CLI feature parity.
10. Run the Desktop web gap pass with `0059`, extracted source search, and live DOM
   captures; adjust visibility/layout/labels after CLI behavior is complete.
