# Research: fork candidates analyzed

Searched GitHub for chat UI / streaming / virtualization projects in Leptos
and Dioxus. Cloned and CMM-indexed the promising ones. Summary below.

## Verified candidates (cloned to ~/stuff, CMM indexed)

### wasm-knowledge-chatbot-rs — BEST LEPTOS FORK BASE

- Repo: github.com/automataIA/wasm-knowledge-chatbot-rs
- Path: ~/stuff/wasm-knowledge-chatbot-rs
- CMM project: var-home-shirk3y-stuff-wasm-knowledge-chatbot-rs
- Size: 3.9M, 1589 nodes, 117 Rust files

What it has (reusable):
- Leptos 0.8 + Tailwind + DaisyUI, CSR via Trunk.
- Chat UI with atoms/molecules architecture: MessageBubble, ChatArea,
  InputArea, Sidebar, StatusBar, theme toggle.
- State management with signals (messages, loading, conversation title).
- ConversationStorage layer, clean state/storage/components/features split.
- Perplexity-inspired design, dark/light theme.

Gaps (must add):
- No streaming/SSE (uses local WebLLM, not server events).
- No IndexedDB (uses localStorage via StorageUtils).
- No virtualized list.
- No markdown highlighting.
- GraphRAG features are dead weight (remove on fork).

Verdict: fork this as the Leptos base. Strip GraphRAG, keep chat UI + atoms.

### wasm-typst-studio-rs — INDEXEDDB PATTERN REFERENCE

- Repo: github.com/automataIA/wasm-typst-studio-rs
- Path: ~/stuff/wasm-typst-studio-rs
- CMM project: var-home-shirk3y-stuff-wasm-typst-studio-rs
- Size: 589 nodes, 47 Rust files

What it has (reusable as pattern, not fork):
- Real IndexedDB via web-sys: ImageStorage (store/get/delete/init).
- Leptos 0.8 + Tauri (desktop + web shared codebase).
- Tailwind 4 CSS-first config.
- @preview package caching in IndexedDB.

Verdict: copy image_storage.rs as the IndexedDB template. Same author, same
conventions as the chatbot — low friction to adapt.

## Rejected candidates

### BionicGPT (Dioxus)

- Repo: github.com/bionic-gpt/bionic-gpt
- Size: 196M, full SaaS platform (agent-runtime, rag-engine, db, deploy-mcp,
  postgres, infra-as-code).
- web-pages crate is Dioxus but buried in a monorepo.
- Verdict: too heavy to fork for UI. Would spend more time stripping than
  building. Deleted the clone.

## Libraries to integrate (not fork)

These cover every gap in the fork base. All verified to exist on crates.io
or GitHub.

| Need | Library | Notes |
|---|---|---|
| SSE server signals | leptos_sse (messense) | server signals synced via SSE |
| Virtualized list | leptos_virtual_scroller | render large lists, viewport-only |
| Markdown rendering | leptos-md or shiki worker | leptos-md is signal-free, Tailwind-styled |
| Tailwind class fusion | tailwind-fuse (gaucho-labs) | shadcn-style variant components |
| Component registry | rust-ui/ui | shadcn-inspired, Leptos + Tailwind, copy-paste |
| Data fetching cache | leptos-fetch | async cache for data fetching |
| IndexedDB | web-sys direct | pattern from wasm-typst-studio-rs |

## Official starters (if starting from scratch)

| Path | Starter |
|---|---|
| Leptos CSR + Trunk | leptos-rs/start-trunk |
| Leptos + Axum SSR | leptos-rs/start-axum |
| Dioxus | dx new (0.7), fullstack template |

## For Dioxus: no good fork base

Honest finding: there is no minimal Dioxus chat UI worth forking. BionicGPT is
the only notable Dioxus chat project and it is a full enterprise platform.
Starting Dioxus means dx new + building all components from zero. This is a
real disadvantage vs the Leptos path and factors into the recommendation.
