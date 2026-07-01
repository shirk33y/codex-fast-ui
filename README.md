# codex-fast-ui

Alternative HTML renderer for the OpenAI Codex App Server. Targets "instant,
everything smooth" UX across web, desktop, and mobile: aggressive client
caching, fine-grained updates, streaming markdown, virtualized history.

## Goal

A Dioxus UI that talks to `codex app-server` (JSON-RPC 2.0) and renders the
18 `ThreadItem` variants as styled HTML + Tailwind, not as a terminal. Forks
no codex code: codex runs as an external process; we consume its versioned
protocol.

## Status

Research + planning. Framework chosen: Dioxus 0.7 because mobile + desktop
from one codebase is now a core goal. See
[docs/framework-decision.md](docs/framework-decision.md).

## Key design decisions

- **No fork of codex.** `codex app-server` is an external process; protocol is
  the only coupling. Reuse `codex-app-server-protocol` crate for type-safe
  18 `ThreadItem` variants + events + approval types.
- **Dioxus, not Leptos + Tauri.** Leptos still wins for web-only, but Dioxus
  owns the cross-platform path: web, desktop, iOS, Android, and future native
  renderer experiments.
- **HTML, not terminal.** No xterm.js, no ttyd, no webatui grid. Tailwind v4,
  styled components, fine-grained reactivity.
- **Aggressive cache.** IndexedDB-backed `ThreadItem` store, hydrated on load,
  invalidated only on SSE events keyed by item id. Idempotent replay.
- **Streaming markdown off main thread when needed.** Start with a ready
  markdown library; move syntax highlighting to a worker if stream pressure
  causes jank.
- **Virtualized history.** Only visible items render. Critical for long-lived
  agent threads.

## Docs

- [Framework decision: Dioxus 0.7](docs/framework-decision.md)
- [Architecture](docs/architecture.md)
- [Component inventory](docs/component-inventory.md)
- [Research: fork candidates analyzed](docs/research.md)
- [Roadmap and estimates](docs/roadmap.md)
- [Tailwind cloning workflow](docs/tailwind-cloning.md)

## Stack (provisional)

| Layer | Choice |
|---|---|
| Agent + protocol | `codex app-server` external + `codex-app-server-protocol` crate |
| UI framework | Dioxus 0.7.9 |
| Styling | Tailwind CSS v4 + Dioxus components/primitives |
| Client cache | IndexedDB via dioxus-client-storage or web-sys |
| Transport | Dioxus server functions + streams |
| Markdown | Ready library first; worker-backed highlighting if needed |
| Diff rendering | Ready-made lib, out of scope to build |
| Build | dx |

## Why not alternatives

- ttyd / xterm.js — terminal look, not HTML. Rejected.
- webatui — renders ratatui widget grid to HTML, not free-flow components.
  Loses Tailwind flexibility.
- Fork codex TUI — render layer is welded to ratatui Vec Line, no
  render-backend abstraction. Would be a rewrite, not reuse.
- htmx — simplest, but no virtualization exists and cleanUpElement hangs
  on large DOM. Wrong fit for fastest.
- Leptos + Tauri — best if web-only plus desktop shell were enough; weaker fit
  for mobile + desktop as a primary product shape.

## License

TBD.
