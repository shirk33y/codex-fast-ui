# Architecture

## System overview

```
codex app-server (external process, stdio/unix-socket)
    |
    | JSON-RPC 2.0: thread/start, thread/turn, item.started/updated/completed,
    |              approval requests (server-initiated)
    |
[Rust bridge backend]  (Axum, owns app-server subprocess)
    |  - spawns codex app-server
    |  - speaks JSON-RPC over stdio
    |  - exposes /stream (SSE of ThreadItem events)
    |  - exposes POST /command, POST /approve, POST /input
    |
    | SSE + HTTP
    |
[WASM client]  (Leptos or Dioxus, compiled to browser)
    |  - use_event_stream subscribes to /stream
    |  - use_thread_cache hydrates from IndexedDB, invalidates on events
    |  - use_thread_store holds Vec<ThreadItem> (single source of truth)
    |  - components render via fine-grained signals
    |  - shiki Web Worker for markdown highlighting
    |
[Browser DOM]  styled with Tailwind v4
```

## Why a bridge backend

App-server has no browser-friendly transport. Options: stdio (default, JSONL),
unix-socket (websocket-over-it, local), ws:// (explicitly experimental and
unsupported). Browser cannot do stdio/unix-socket, and the ws transport is not
trustworthy. So a thin Rust backend (Axum) owns the subprocess and exposes
standard HTTP/SSE that the browser can consume. This also lets us reuse
`codex-app-server-protocol` as a cargo dep for type-safe types on both sides.

## Data flow: one item update

1. App-server emits `item.updated` with a full `ThreadItem` snapshot (keyed by id).
2. Bridge backend forwards it as an SSE event.
3. Client `use_event_stream` receives it, calls `store.apply(item)`.
4. `use_thread_store` replaces the entry by id, signals change.
5. Only the component for that id re-renders (fine-grained reactivity).
6. `use_thread_cache` persists the new snapshot to IndexedDB (id-keyed).

This is idempotent: replaying an old event leaves the store correct because
it just replaces by id. On reconnect, call `thread/read` to reconcile any
missed events.

## Approval flow (bidirectional)

App-server sends server-initiated JSON-RPC requests (not just notifications)
for approvals and user input. SSE is one-way, so:

1. App-server sends `permissionsRequestApproval` or `requestUserInput`.
2. Bridge forwards as SSE event to client.
3. Client `use_approval_queue` shows modal.
4. User clicks approve/deny -> POST /approve -> bridge sends JSON-RPC response
   back to app-server.

## Caching strategy

- **Store**: `Vec<ThreadItem>` in memory, indexed by id for O(1) lookup/update.
- **Cache**: IndexedDB, one object store per thread, key = item id.
- **Hydrate**: on app load, read last-known items from IndexedDB, paint
  instantly before connecting SSE.
- **Invalidate**: SSE events replace by id. No TTL, no heuristic — pure
  event-driven invalidation.
- **Reconcile**: on reconnect, `thread/read` fetches authoritative state,
  diff-merges into cache.

## Markdown streaming

Highlighting is CPU-heavy. Running it on the main thread per token chunk
causes jank. Pattern (proven by opencode):

1. `use_markdown(raw_signal)` returns `highlighted_signal`.
2. Raw text posted to a Shiki Web Worker.
3. Worker runs highlighting, returns HTML.
4. A coalescing queue drops stale requests when a new chunk arrives before
   the previous finished highlighting.
5. Component renders `div inner_html=highlighted`.

## Component layering

See [component-inventory.md](component-inventory.md) for the full 28-item list.
Layers: infrastructure hooks (6), app shell (5), ThreadItem renderers (17),
overlays/shared (4).

## What we do NOT build

- Markdown rendering engine -> Shiki (worker).
- Diff rendering -> ready-made lib (diff-sitter or similar).
- JSON-RPC protocol types -> `codex-app-server-protocol` crate.
- Virtualization -> leptos_virtual_scroller (Leptos) or equivalent.
  We build the adapter, not the scroller.
