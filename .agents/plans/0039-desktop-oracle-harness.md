# Desktop Oracle Harness

## Goal

Make Codex Fast UI parity deterministic by treating Codex Desktop/codex-web as the
oracle for transcript normalization and rendering decisions.

The renderer should not infer visibility, labels, grouping, or indentation from
raw JSONL alone. It should first normalize sessions into the same display-item
model used by Codex Desktop, then render those display items with Tailwind v4.

## Sources Of Truth

- Codex Desktop extracted bundle: `extracted/`
- Indexed CMM project: `var-home-shirk3y-work-codex-fast-ui-extracted`
- Codex source: `~/stuff/codex`
- Indexed CMM project: `var-home-shirk3y-stuff-codex`
- codex-web live DOM: `http://127.0.0.1:8214/`

Important extracted anchors:

- Desktop display item mapper:
  `extracted/app-asar/webview/assets/app-initial~app-main~remote-conversation-page~new-thread-panel-page~projects-index-page~app~iy8s9c2d-BUvvfhQQ.js`
  function `xJ`.
- Desktop event visibility table:
  `extracted/app-asar/webview/assets/app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js`
  variable `pk`.
- Desktop streaming reducer:
  `extracted/app-asar/webview/assets/remote-conversation-page-CSJXivxd.js`
  function `zi`.

Important Codex source anchors:

- `codex-rs/app-server-protocol/src/protocol/thread_history.rs`
  `build_turns_from_rollout_items`.
- `codex-rs/app-server-protocol/src/protocol/thread_history.rs`
  `ThreadHistoryBuilder::handle_rollout_item`.
- `codex-rs/app-server-protocol/src/protocol/thread_history.rs`
  `ThreadHistoryBuilder::handle_event`.
- `codex-rs/rollout/src/policy.rs`
  `should_persist_event_msg`.

## Schema Finding

Local `~/.codex/sessions/**/*.jsonl` rollout files and app-server transport
messages are related, but they are not the same schema.

App-server is JSON-RPC over stdio JSONL, WebSocket, or Unix socket. Its messages
use `method`, `params`, and optional `id`. Official docs say schemas can be
generated per installed Codex version:

```sh
codex app-server generate-ts --out ./schemas
codex app-server generate-json-schema --out ./schemas
```

Local session JSONL is a persisted rollout stream. It contains records like
`session_meta`, `turn_context`, `response_item`, and `event_msg`.

Codex bridges the two by reading rollout history and materializing app-server
turns/items:

```rust
build_turns_from_rollout_items(items: &[RolloutItem]) -> Vec<Turn>
```

That function feeds every persisted `RolloutItem` into `ThreadHistoryBuilder`.
The builder handles:

- `RolloutItem::EventMsg(event)` via `handle_event`
- `RolloutItem::ResponseItem(item)` via `handle_response_item`
- compacted/session/world/inter-agent records as special cases or no-ops

Conclusion: Fast UI should support local JSONL fixtures by applying an
app-server-compatible history materialization step, then applying the desktop
display-item mapper. Do not render raw JSONL records directly.

## Harness Shape

### 1. Rollout To App-Server History Oracle

Use Codex source behavior as the first oracle:

- input: local rollout JSONL fixture
- output: app-server-like `Turn[]` / item history JSON

Best version:

- Add a small Rust helper/test binary that depends on the same Codex crates or
  invokes Codex-generated schema-compatible code.

Fallback version:

- Port the `ThreadHistoryBuilder` rules we need into a JS/Rust script, with line
  anchors to Codex source for every rule.

### 2. App-Server History To Desktop Display Items Oracle

Use extracted Desktop logic as the second oracle:

- input: app-server-like turn history
- output: compact display item list

The display item list should contain only visible semantic facts:

- `type`
- primary text/content
- tool display name
- status
- file paths and change summaries
- buttons/actions
- collapsed state
- nesting/indent level

Avoid full HTML or full CSS in this layer.

### 3. Fast UI Normalizer

Fast UI should produce the same compact display item list before rendering.
Tests compare this list against the oracle.

This catches:

- visible raw events like `task_started`
- system/developer prompt leakage
- empty reasoning blocks
- wrong tool display labels
- wrong file-change grouping
- wrong item order
- missing app-server item types

### 4. DOM Skeleton Diff

After item parity passes, compare rendered DOM skeletons:

- item type sequence
- visible text snippets
- button labels/icons
- collapsed state
- nesting depth
- data attributes

Ignore generated Dioxus ids and unstable class order.

### 5. Style Token Diff

Only compare stable visual facts:

- left indent
- vertical spacing bucket
- font size
- line height
- text color bucket
- background bucket
- border presence
- radius
- overflow behavior

Full computed-style diffs are too noisy for this project.

## Rust Test Strategy

Keep default tests fast and local:

```sh
cargo test --features web
```

Gate oracle tests behind a feature:

```sh
cargo test --features "web oracle-tests"
```

Oracle tests may call Node or Codex helper binaries with `std::process::Command`.
They should use committed small fixtures, not live user sessions.

Suggested assertions:

- raw lifecycle events hidden
- steering/system/developer messages hidden
- empty reasoning hidden
- `commandExecution` becomes `exec`
- `fileChange` becomes `patch`
- `mcpToolCall` becomes `mcp-tool-call`
- `dynamicToolCall` follows desktop visibility rules
- `webSearch` follows desktop visibility rules
- final display item sequence matches desktop oracle

## Implementation Order

1. Generate app-server JSON Schema for current local Codex into `.agents/artifacts/`.
2. Add small fixture set under `fixtures/` or `public/fixtures/`.
3. Write `.agents/scripts/0040-rollout-to-history-oracle.*`.
4. Write `.agents/scripts/0041-history-to-display-oracle.*`.
5. Add Rust `DisplayItem` model matching desktop item names.
6. Add Rust tests that compare Fast UI normalization with oracle JSON.
7. Only then tune Tailwind rendering.

## Non-Goals

- Do not link extracted/minified Desktop code into production.
- Do not make normal `cargo test` require a browser.
- Do not compare full CSS dumps as the main oracle.
- Do not treat local rollout JSONL as if it were app-server JSON-RPC.
