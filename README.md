# codex-fast-ui

Alternative HTML renderer for the OpenAI Codex App Server. Targets "instant,
everything smooth" UX: aggressive client caching, fine-grained updates,
streaming markdown, virtualized history.

## Goal

A browser-native UI that talks to `codex app-server` (JSON-RPC 2.0) and renders
the 18 `ThreadItem` variants as styled HTML + Tailwind, not as a terminal.
Forks no codex code — codex runs as an external process; we consume its
versioned protocol.

## Status

Research + planning. Framework not yet chosen (Leptos vs Dioxus — see
[docs/framework-decision.md](docs/framework-decision.md)).

## Key design decisions

- **No fork of codex.** `codex app-server` is an external process; protocol is
  the only coupling. Reuse `codex-app-server-protocol` crate for type-safe
  18 `ThreadItem` variants + events + approval types.
- **HTML, not terminal.** No xterm.js, no ttyd, no webatui grid. Tailwind v4,
  styled components, fine-grained reactivity.
- **Aggressive cache.** IndexedDB-backed `ThreadItem` store, hydrated on load,
  invalidated only on SSE events keyed by item id. Idempotent replay.
- **Streaming markdown off main thread.** Shiki in a Web Worker with a
  coalescing queue (pattern proven by opencode session-ui).
- **Virtualized history.** Only visible items render. Critical for long-lived
  agent threads.

## Docs

- [Framework decision: Leptos vs Dioxus](docs/framework-decision.md)
- [Architecture](docs/architecture.md)
- [Component inventory (28)](docs/component-inventory.md)
- [Research: fork candidates analyzed](docs/research.md)
- [Roadmap and estimates](docs/roadmap.md)

## Stack (provisional)

| Layer | Choice |
|---|---|
| Agent + protocol | `codex app-server` external + `codex-app-server-protocol` crate |
| UI framework | TBD — Leptos 0.8 (recommended) or Dioxus 0.7 |
| Styling | Tailwind CSS v4 (CSS-first theme) |
| Client cache | IndexedDB via web-sys |
| Transport | SSE stream + POST back for approvals (bridge backend in Rust) |
| Markdown | Shiki Web Worker + coalescing queue |
| Diff rendering | Ready-made lib — out of scope to build |
| Build | Trunk (Leptos) or dx (Dioxus) |

## Why not alternatives

- ttyd / xterm.js — terminal look, not HTML. Rejected.
- webatui — renders ratatui widget grid to HTML, not free-flow components.
  Loses Tailwind flexibility.
- Fork codex TUI — render layer is welded to ratatui Vec Line, no
  render-backend abstraction. Would be a rewrite, not reuse.
- htmx — simplest, but no virtualization exists and cleanUpElement hangs
  on large DOM. Wrong fit for fastest.

## License

TBD.
