# Framework decision: Leptos vs Dioxus

Both are fine-grained reactive Rust frontend frameworks that compile to WASM.
Both reuse the `codex-app-server-protocol` crate. The difference is ecosystem
maturity for our specific shape (chat UI + streaming + virtualization) and
cross-platform ambition.

## Summary recommendation

**Leptos 0.8.** It is the perf leader, has a verified fork-ready chat UI
base (`wasm-knowledge-chatbot-rs`), and real libraries for every gap we have
(SSE, virtual scrolling, IndexedDB patterns). Dioxus is the pick only if
cross-platform (native desktop + TUI from one codebase) matters more than web
speed — and right now it does not.

## Decision matrix

| Criterion | Leptos 0.8 | Dioxus 0.7 |
|---|---|---|
| Raw render perf (2026 benchmarks) | leader, no virtual DOM | close second, signals since 0.6 |
| Streaming-token smoothness | best: signal to single node | good |
| Chat UI fork base exists | yes: wasm-knowledge-chatbot-rs | no minimal one (BionicGPT too heavy) |
| SSE library | leptos_sse (messense) | built-in streaming |
| Virtualized list | leptos_virtual_scroller crate | crates exist |
| IndexedDB pattern | wasm-typst-studio-rs reference | web-sys bindings |
 | Tailwind v4 integration | well documented for 0.8 | works, less community content |
| Cross-platform (desktop + TUI) | web only | web + desktop + TUI from one codebase |
| Ecosystem size | larger, more examples | smaller but growing fast |
| Learning curve | moderate | moderate, larger framework surface |
| Hooks convention | use_signal, use_resource, use_context, custom use_* | similar reactive model |

## Leptos pros

- Fastest Rust frontend in 2026 benchmarks. No virtual DOM, fine-grained
  reactivity updates only touched DOM nodes.
- Fork-ready base exists: `wasm-knowledge-chatbot-rs` (Leptos 0.8, Tailwind,
  chat UI with atoms/molecules architecture, state management). Saves weeks.
- Every gap covered by a library: `leptos_sse`, `leptos_virtual_scroller`,
  `leptos-md`, and IndexedDB patterns from `wasm-typst-studio-rs`.
- `use_*` hook convention maps directly to React mental model. Logic in hooks,
  views as pure projections of signals.
- Tailwind v4 well documented with Leptos 0.8 + Trunk.

## Leptos cons

- WASM bundle weight on first load (mitigated by IndexedDB cache — instant
  paint after first visit).
- Needs a small bridge backend to reach app-server stdio/unix-socket.
- Web only. No native desktop or TUI from this codebase.

## Dioxus pros

- Only option that gives desktop + TUI from one codebase later. If native
  ambition matters, this is the pick.
- Built-in SSE/WebSocket/streaming primitives, less glue.
- LiveView mode is conceptually server-rendered with compiler-checked
  reactivity.
- Active development, fullstack story improving.

## Dioxus cons

- No good minimal chat UI fork base. BionicGPT is a full SaaS platform (196M,
  too heavy). Start from official `dx new` starter means building UI from zero.
- A hair behind Leptos on raw web perf in current benchmarks.
- Smaller community content for our specific patterns (streaming chat,
  virtualization, Tailwind).

## How to decide

Answer one question: do you want this UI to also run as a native desktop app
or TUI from the same codebase, eventually?

- **No, web is enough** -> Leptos. Faster, fork base exists, less risk.
- **Yes, cross-platform matters** -> Dioxus. Pay the perf and ecosystem tax
  now for the multi-target payoff later.

The recommended starting choice is Leptos. Revisit Dioxus only if a concrete
native/TUI requirement emerges.
