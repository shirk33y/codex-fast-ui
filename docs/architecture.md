# Architecture

## System overview

```
codex app-server (managed local process, WebSocket JSON-RPC)
    |
    | thread/list, thread/read, thread/start, turn/start, model/list
    |
[Dioxus fullstack server functions]
    |  - speak JSON-RPC over ws://127.0.0.1:4500 by default
    |  - expose typed commands to the UI
    |  - return user-visible app-server failure messages
    |
[Dioxus client]
    |  - Dioxus signals hold selected thread, model, composer, and refresh state
    |  - prompt submission starts a bounded live refresh loop
    |  - markdown, terminal output, and dynamic tool rows render from ThreadItem
    |
[DOM / WebView / future Dioxus Native] styled with Tailwind
```

## Why Dioxus fullstack

App-server exposes stdio, unix-socket, and experimental WebSocket transports.
The current web dev path uses the local WebSocket endpoint through Dioxus server
functions, which keeps browser code simple and centralizes app-server failure
handling.

Direct push streaming remains the next protocol step. The app-server bridge
currently speaks WebSocket JSON-RPC, not browser SSE. The UI-visible live update
path is polling-based: prompt submission uses server functions, then refreshes
`thread/read` during the active turn. The likely next target is a WebSocket owner
that can receive `item/agentMessage/delta`, `item/commandExecution/outputDelta`,
`turn/completed`, and app-server approval requests on the same connection that
starts the turn.

## Runtime targets

- **Web**: Dioxus web target, useful for fast iteration and browser testing.
- **Desktop**: Dioxus desktop target, initial native-shell target.
- **Mobile**: Dioxus iOS/Android targets, initial webview-backed shipping path.
- **Future native**: Dioxus Native / Blitz can be tested later once the HTML
  renderer is mature enough for our component set.

## Data flow: one item update

1. User submits a prompt from the composer.
2. A server function sends `turn/start` for the selected thread, or
   `thread/start` followed by `turn/start` when no thread is selected.
3. The client immediately refreshes `thread/read`, then continues a bounded
   refresh loop while the turn is expected to be active.
4. Dioxus reactivity replaces the visible `Turn` list from the authoritative
   app-server history.
5. Terminal and tool renderers cap nested output and auto-scroll their own
   scrollable regions.

The refresh loop is intentionally replaceable: direct push notifications should
merge by item id and reconcile with `thread/read` after reconnect.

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
- **Invalidate**: push stream events replace cached items by id. No TTL.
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
