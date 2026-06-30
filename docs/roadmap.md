# Roadmap and estimates

## Phase 0 — Decision and scaffold (1-2 days)

- Choose framework (Leptos recommended — see framework-decision.md).
- Fork wasm-knowledge-chatbot-rs, strip GraphRAG dead weight.
- Add codex-app-server-protocol crate as dep.
- Wire Trunk + Tailwind v4.
- Stub Layer 1 hooks with real signal shapes.
- Deliverable: trunk serve runs, empty thread list, connects to nothing yet.

## Phase 1 — Bridge backend (1 week)

- Axum backend that spawns codex app-server subprocess.
- JSON-RPC over stdio to app-server.
- Expose /stream (SSE of ThreadItem events).
- Expose POST /command, POST /approve, POST /input.
- Deliverable: can send a prompt via curl, see events stream back.

## Phase 2 — Infrastructure hooks (2-3 weeks)

This is where the real risk lives.

- use_thread_store: Vec keyed by id, apply/replace logic.
- use_thread_cache: IndexedDB, hydrate on load, persist on change.
  Copy pattern from wasm-typst-studio-rs image_storage.rs.
- use_event_stream: SSE subscription, dispatch, reconnect + thread/read.
- use_markdown: shiki worker + coalescing queue.
- use_approval_queue: pending approvals, POST-back.
- use_thread_command: turn, interrupt.
- Deliverable: items flow from app-server into store, cached, markdown renders.

## Phase 3 — Core renderers (1-2 weeks)

- ThreadList with virtualization (leptos_virtual_scroller).
- AgentMessageView (uses use_markdown).
- UserMessageView.
- CommandExecView.
- FileChangeView (wrap diff lib).
- ReasoningView.
- Composer (input + submit).
- Deliverable: usable 1:1 chat with tools. Feels instant.

## Phase 4 — Remaining renderers (1 week)

- McpToolCallView, DynamicToolCallView, WebSearchView, SleepView.
- CollabAgentToolCallView, SubAgentActivityView.
- ImageViewView, ImageGenerationView.
- ContextCompactionView, HookPromptView, ReviewModeView.
- StatusDot, CollapseToggle, SessionHeader.
- Most are thin shells. Fast once patterns established.

## Phase 5 — Polish and parity (1-2 weeks)

- Approval modal (all approval types).
- Codex CLI visual conventions: live prefixes, separators, status dots,
  session headers, item grouping/ordering.
- Translate style.rs color conventions to Tailwind theme tokens.
- Sidebar, Header, connection indicator.
- Deliverable: faithful 1:1 port of codex CLI look, in HTML.

## Total estimate

| Scope | Effort |
|---|---|
| MVP (phases 0-3) | 6-10 weeks |
| Full ThreadItem parity (phases 0-5) | 8-12 weeks |
| Full TUI feature parity (plans, goals, guardian, MCP inventory, hooks, tokens, replay) | 3-4 months additional |

Estimates assume one focused developer. Forking the chatbot base saves
2-3 weeks vs starting from scratch.

## What "1:1 with codex CLI" means realistically

A faithful visual port (colors, prefixes, icons, block layout), not pixel-
perfect. TUI is a character grid with proportional layout; HTML is flow
layout. Micro-differences in spacing and alignment are expected and
acceptable. The goal is recognizable fidelity, not identical rendering.
