# Research: fork candidates and libraries

Searched GitHub, docs, issues, Reddit threads, and case-study style posts for
Leptos, Dioxus, Tauri mobile, chat UI starters, virtualization, IndexedDB, and
component libraries. Promising repositories were cloned to `~/stuff` and
indexed with CMM.

## Best Dioxus fork/reference base

### kalosm-chat

- Repo: `github.com/floneum/kalosm-chat`
- Path: `~/stuff/kalosm-chat`
- CMM project: `var-home-shirk3y-stuff-kalosm-chat`
- Size: 32M repo, 24 Rust files, 263 CMM nodes
- Author: Evan Almloff / floneum (Dioxus core developer)
- Current enough: pushed June 2026

What it has:

- Dioxus 0.7.
- `web` and `desktop` features.
- Real chat UI structure.
- `Message` component and streaming message state.
- `render_markdown` using `comrak` + `syntect`.
- Local shadcn-style components: button, card, input, textarea, tooltip,
  scroll_area, skeleton, progress, avatar, form, label.
- Uses `dioxus-primitives` directly.

What to strip:

- kalosm / fusor model integration.
- local LLM-specific state.
- any model download/inference paths.

Verdict: use as a fork/reference base. It is small enough to reshape and
modern enough to trust.

## Official component base

### DioxusLabs/components

- Repo: `github.com/DioxusLabs/dioxus-components`
- Path: `~/stuff/components-dioxus`
- CMM project: `var-home-shirk3y-stuff-components-dioxus`
- 318 stars, active in June 2026
- CMM: 4455 nodes

What it has:

- `dioxus-primitives`: official accessible unstyled primitives.
- shadcn-style component generation via `dx components add <name>`.
- `VirtualList` with `count`, `buffer`, `estimate_size`, and `render_item`.
- `ScrollArea`, `Collapsible`, `Dialog`, `Toast`, `Tooltip`, `Tabs`,
  `Toolbar`, `DropdownMenu`, `Popover`, `Select`, `Switch`, `Checkbox`,
  `Progress`, `Avatar`, `Separator`, and more.

Verdict: primary UI primitive source. Use official primitives before custom
building any shared interaction component.

## Dioxus libraries to use

| Need | Solution | Notes |
|---|---|---|
| Server bridge | Dioxus Fullstack server functions | Axum-backed, keeps bridge in app |
| Streaming | Dioxus Fullstack streams | Good fit for ThreadItem events |
| Virtualization | `dioxus-primitives::VirtualList` | Official, adaptive measurements |
| UI primitives | `dioxus-primitives` / `dx components add` | shadcn-style copy-in |
| IndexedDB | `dioxus-client-storage` or web-sys | Unified storage crate exists |
| Markdown | `comrak` first, worker later | kalosm-chat already proves pattern |
| Syntax highlighting | syntect or Shiki worker | Move off main thread if janky |
| Tailwind | built-in Dioxus Tailwind | Dioxus 0.7 has automatic Tailwind |

## Leptos references still useful

### wasm-knowledge-chatbot-rs

- Repo: `github.com/automataIA/wasm-knowledge-chatbot-rs`
- Path: `~/stuff/wasm-knowledge-chatbot-rs`
- CMM project: `var-home-shirk3y-stuff-wasm-knowledge-chatbot-rs`

Useful as design reference only:

- Chat UI decomposition.
- Sidebar / input / message patterns.
- Tailwind styling ideas.

Not the fork base anymore because mobile + desktop changed the framework
decision.

### wasm-typst-studio-rs

- Repo: `github.com/automataIA/wasm-typst-studio-rs`
- Path: `~/stuff/wasm-typst-studio-rs`
- CMM project: `var-home-shirk3y-stuff-wasm-typst-studio-rs`

Useful as IndexedDB reference if `dioxus-client-storage` is not enough.

## Rejected candidates

### BionicGPT

- Dioxus-based, but a full SaaS platform.
- Too large to fork for a focused Codex renderer.
- Would take longer to strip than to build from `kalosm-chat`.

### lucianopinochet/chat-app

- Small Dioxus chat app.
- Last pushed 2023.
- Too old for Dioxus 0.7 patterns.

### adui-dioxus

- Ant Design style Dioxus component library.
- Interesting, but too opinionated visually for a Codex-native UI.
- Keep as reference for message/notification patterns only.

## Current recommendation

Start from `kalosm-chat` plus official `dioxus-primitives`. Do not fork Codex.
Use Codex as an external app-server dependency and render from protocol events.
