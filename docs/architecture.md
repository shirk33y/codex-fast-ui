# Architecture

## System overview

```
codex app-server (external process, stdio/unix-socket)
    |
    | JSON-RPC 2.0: thread/start, thread/turn, item.started/updated/completed,
    |              approval requests (server-initiated)
    |
[Dioxus fullstack server functions]
    |  - own the app-server subprocess
    |  - speak JSON-RPC over stdio/unix-socket
    |  - expose typed commands to the UI
    |  - stream ThreadItem updates to the client
    |
    | Dioxus fullstack streams + server functions
    |
[Dioxus client]
    |  - Dioxus signals hold the thread store
    |  - Dioxus Primitives provide VirtualList, Dialog, Collapsible, ScrollArea
    |  - dioxus-client-storage / web-sys IndexedDB hydrates instantly
    |  - markdown and diff rendering are delegated to libraries/workers
    |
[DOM / WebView / future Dioxus Native] styled with Tailwind
```

## Why Dioxus fullstack

App-server does not expose a stable browser-friendly transport. It supports
stdio, unix-socket, and experimental websocket transport. A web app still needs
a trusted local process that owns the app-server subprocess and translates its
JSON-RPC stream into UI events.

With Dioxus, that process does not need to be a separate Axum bridge service.
Dioxus Fullstack server functions are Axum-backed and can host the bridge logic
inside the same project. This gives one codebase and one dev workflow across
web, desktop, and mobile.

## Runtime targets

- **Web**: Dioxus web target, useful for fast iteration and browser testing.
- **Desktop**: Dioxus desktop target, initial native-shell target.
- **Mobile**: Dioxus iOS/Android targets, initial webview-backed shipping path.
- **Future native**: Dioxus Native / Blitz can be tested later once the HTML
  renderer is mature enough for our component set.

## Data flow: one item update

1. App-server emits `item.updated` with a full `ThreadItem` snapshot keyed by id.
2. The Dioxus server function stream forwards it to the client.
3. `use_event_stream` receives it and calls `store.apply(item)`.
4. `use_thread_store` replaces the item by id.
5. Dioxus reactivity updates only the affected renderer.
6. `use_thread_cache` persists the snapshot to IndexedDB.

The merge is idempotent: event replay is safe because updates replace by id.
On reconnect, call `thread/read` and reconcile the authoritative state.

## Approval flow

App-server can send server-initiated JSON-RPC requests for permissions and
user input. The UI treats these as queued approval events:

1. App-server sends `permissionsRequestApproval` or `requestUserInput`.
2. Server bridge code forwards the request to the Dioxus client stream.
3. `use_approval_queue` shows a dialog.
4. User chooses an action.
5. A Dioxus server function sends the JSON-RPC response back to app-server.

## Caching strategy

- **Memory**: Dioxus signal store keyed by item id.
- **Browser cache**: IndexedDB, one object store per thread or one store keyed
  by `(thread_id, item_id)`.
- **Hydrate**: read IndexedDB first and paint immediately.
- **Invalidate**: SSE/stream events replace cached items by id. No TTL.
- **Reconcile**: on reconnect, `thread/read` fetches authoritative state and
  merges into memory + IndexedDB.

Aggressive browser cache is a good fit here. Codex thread history is mostly
append/update-by-id, and correctness can be restored through event replay plus
reconcile. This gives instant navigation while keeping the app-server source of
truth.

## Markdown and diffs

We do not build markdown or diff engines.

- Markdown: use a ready library first (`comrak` is already used by
  `kalosm-chat`), then move syntax highlighting to a worker if streaming causes
  jank.
- Diffs: use a ready diff renderer and adapt its output into Codex styling.
- Code blocks: style as HTML, not terminal emulation.

## Component layering

See `component-inventory.md` for the full list. The important layers are:

- infrastructure hooks / state modules
- app shell
- ThreadItem renderers
- shared primitives and overlays

## Reused code

Reusable from Codex:

- protocol types from `codex-app-server-protocol`
- app-server process and JSON-RPC behavior
- event model (`item.started`, `item.updated`, `item.completed`)

Not reusable directly:

- TUI rendering code. Codex CLI history rendering is coupled to ratatui
  (`display_lines(width) -> Vec<Line>` style APIs). HTML rendering should be
  rebuilt from the protocol model, not adapted from terminal spans.
