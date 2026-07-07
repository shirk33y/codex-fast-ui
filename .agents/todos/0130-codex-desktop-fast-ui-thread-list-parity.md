# Codex Desktop / Fast UI thread list parity

## Finding

Fast UI currently builds `thread/list` params in `src/app_server.rs` without
`useStateDbOnly`. On this host, that default app-server path returns only a
partial interactive thread list:

- `thread/list` with Fast UI-like params: 24 threads.
- same request with `useStateDbOnly: true`: 89 threads.
- read-only SQLite state DB: 147 active threads total, 89 active interactive
  threads (`cli` + `vscode`), 58 active subagent threads.
- `session_index.jsonl` is stale/incomplete relative to `state_5.sqlite`.

Upstream app-server supports `use_state_db_only` in `ThreadListParams`.
Without it, `thread/list` may use the rollout/log scan path and filters by the
current model provider plus default interactive source kinds. On this machine
that path is incomplete, while the state DB has the complete interactive list.

The `/api/thread5235237923759395` style value is not evidence of a thread id.
Treat it as a Desktop webview/API bridge path token or nonce. The missing list
items are explained by app-server list parameters and backing store choice, not
by SQLite containing the nonce as a thread key.

## Proposed fix

1. [x] Add `"useStateDbOnly": true` to Fast UI `thread_list_params`.
   Upstream protocol reference:
   https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1099-L1103
2. [x] Keep default source behavior for main history. Fast UI intentionally
   omits `sourceKinds` because upstream documents omitted/empty source filters
   as interactive-source defaults:
   https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L1087-L1090
3. [x] Do not include subagent rows in the main sidebar by default. Add a separate
   filter/toggle if subagent threads should become visible.
4. [x] Add a regression test asserting `thread_list_params` includes
   `useStateDbOnly: true` and preserves pagination/search params.
5. [x] Add a diagnostic probe or dev note comparing default `thread/list` vs
   state-DB-only counts, so future regressions are easy to confirm. The finding
   above records the baseline counts from this host; future regressions should
   compare the same `thread/list` request with only `useStateDbOnly` toggled.

## Streaming/concurrency note

Codex Desktop and Fast UI are currently running separate `codex app-server`
processes against the same Codex state DB. SQLite is in WAL mode, so concurrent
read/write access from processes on the same host is expected to work, with a
single writer serialized by SQLite.

Live turn notifications are different: app-server docs describe streaming
events on the active transport connection after `turn/start`, while
`thread/read` only reads stored thread history. A separate Fast UI app-server
cannot automatically attach to Desktop's in-memory active turn stream. Seeing
`Interrupted` in Fast UI while Desktop is streaming is therefore more likely a
runtime/session ownership or persisted status artifact than a SQLite visibility
problem.

## Acceptance checks

- [ ] Fast UI sidebar/history shows the same active interactive thread count as
  `thread/list` with `useStateDbOnly: true`.
- [x] Existing pagination and search still work at the adapter contract level.
- [x] `cargo test app_server_test::thread_list_params` or the nearest scoped test
  covers the new request parameter.
- [x] Fast UI does not claim live concurrent streaming for turns started in another
  app-server unless it connects to the same app-server transport or upstream
  exposes a real event subscription/resume API.
