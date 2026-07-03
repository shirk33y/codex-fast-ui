# Roadmap and estimates

## Phase 0 - Dioxus scaffold (1-2 days)

- Start from `kalosm-chat` patterns or fork it directly.
- Strip kalosm/fusor inference code.
- Add `codex-app-server-protocol`.
- Keep the current Dioxus 0.8 alpha pin, with web as the default target and
  Blitz/native as the secondary target.
- Generate Tailwind through `scripts/build-tailwind.sh`.
- Add initial contexts for thread store, cache, stream, approvals, and command
  dispatch.
- Deliverable: `dx serve --platform web` and `dx serve --platform desktop`
  show an empty Codex thread shell.

## Phase 1 - App-server bridge in server functions (current)

- Start and supervise `codex app-server` from the dev launcher for now.
- Speak JSON-RPC over the local WebSocket endpoint through Dioxus server
  functions.
- Model request/response routing for server-initiated approvals.
- Expose typed server functions for prompt submit, interrupt, approval, and
  thread read.
- Replace the current bounded `thread/read` refresh loop with a Dioxus stream
  of `ThreadItem` updates.
- Deliverable: send a prompt, receive live app-server updates in the UI.

This replaces the earlier standalone Axum bridge phase. Embedding app-server
startup inside Rust remains a future packaging goal, not the current dev path.

## Phase 2 - State, cache, and streaming hooks (1-2 weeks)

- `use_thread_store`: signal store keyed by item id.
- `use_thread_cache`: IndexedDB hydration + persist-on-update.
- `use_event_stream`: subscribe, apply item events, reconnect, reconcile.
- `use_thread_command`: submit prompt, interrupt turn, retry.
- `use_approval_queue`: queue app-server approval/user-input requests.
- `use_markdown`: start with `comrak`, move highlighting to worker if needed.
- Deliverable: cached threads paint instantly, then reconcile from app-server.

## Phase 3 - Core renderers and virtualized thread (1-2 weeks)

- `ThreadList` using official Dioxus `VirtualList`.
- `AgentMessageView`.
- `UserMessageView`.
- `ReasoningView`.
- `CommandExecView`.
- `FileChangeView` wrapping a diff library.
- `Composer`.
- `ApprovalDialog`.
- Deliverable: usable Codex chat loop with streaming messages, tool output,
  approvals, and cached navigation.

## Phase 4 - Remaining ThreadItem renderers (1 week)

- `McpToolCallView`.
- `DynamicToolCallView`.
- `WebSearchView`.
- `SleepView`.
- `CollabAgentToolCallView`.
- `SubAgentActivityView`.
- `ImageViewView`.
- `ImageGenerationView`.
- `ContextCompactionView`.
- `HookPromptView`.
- `ReviewModeView`.
- Deliverable: all current `ThreadItem` variants render without fallback UI.

## Phase 5 - Mobile and desktop hardening (1-2 weeks)

- Desktop smoke target: Linux first, then macOS/Windows if needed.
- Mobile smoke target: Android first, then iOS.
- Verify keyboard behavior, scroll anchoring, viewport resizing, safe areas,
  copy/select, and file/path affordances.
- Measure initial load, cached load, streaming latency, and long-thread scroll.
- Deliverable: one-command dev flows for web, desktop, Android, and iOS.

## Phase 6 - Visual parity and polish (1-2 weeks)

- Match Codex CLI render semantics closely, but express them as HTML.
- Keep Codex-like grouping, status transitions, tool collapse behavior, and
  reasoning display.
- Add richer styling only after 1:1 parity is understandable.
- Polish empty states, error states, reconnection states, and mobile gestures.
- Deliverable: fast HTML Codex renderer that feels native to desktop/mobile.

## Risk register

- **Dioxus mobile maturity**: start with web + desktop, smoke mobile early.
- **Virtualized variable-height messages**: use official `VirtualList` and test
  long tool outputs early.
- **Markdown highlighting jank**: begin simple, move syntax highlighting to a
  worker when stream pressure proves it necessary.
- **App-server approval routing**: model request ids carefully; add regression
  tests around queued approvals.
- **Cache correctness**: always reconcile after reconnect and app startup.

## Rough total

5-8 weeks for a serious first version. Faster for a demo; slower if native
mobile polish becomes the quality bar.
