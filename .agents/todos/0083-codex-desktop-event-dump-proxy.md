# Codex Desktop event dump proxy

## Goal

Find and implement a practical way to dump real Codex Desktop app-server events
so web behavior can be compared against the source-of-truth desktop flow.

## Candidate approach

- Build a local WebSocket JSON-RPC proxy between Codex Desktop webview and its
  app-server.
- Log inbound and outbound frames to `.agents/artifacts/` as newline-delimited
  JSON.
- Verify whether the Desktop app-server/WebSocket URL can be overridden without
  patching Desktop sources.
- If URL override is not feasible, document the least-invasive instrumentation
  point in `~/stuff/codex`.

## References to inspect

- `~/stuff/codex/codex-rs/app-server-transport/src/transport/websocket.rs`
- TUI/app-server session flow in `~/stuff/codex/codex-rs/tui/`

## Constraints

- Do not touch the user's live Desktop state destructively.
- Keep dumps out of git unless they are sanitized fixtures.
- Compare the captured frame order with TUI behavior before changing protocol
  handling.
