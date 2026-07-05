# thread control-plane event parity

## Sources reviewed
- `codex-clients/codex-threads/README.md`
- `codex-clients/codex-threads/AGENTS.md`
- `codex-clients/app-codexapp/README.md`
- `codex-clients/app-codexapp/apps/mobile/AGENTS.md`
- `codex-clients/app-codexapp/apps/mobile/src/hooks/useCodexAppServer.ts`
- `codex/codex-rs/app-server/README.md`
- `codex/codex-rs/exec/src/lib.rs`

## Behavior to port
- Thread creation/resume should stay server-driven, with the UI reflecting the currently selected thread and live turn state.
- Live updates must reconcile thread list, selected detail view, and pending request cards from notifications instead of refresh-only polling.
- User input, approvals, and interrupt flows should clear when the server resolves them.

## App-server events/methods
- `thread/start`
- `thread/resume`
- `thread/started`
- `thread/status/changed`
- `turn/start`
- `turn/started`
- `turn/completed`
- `turn/interrupt`
- `item/agentMessage/delta`
- `serverRequest/resolved`
- `tool/requestUserInput`

## Fast-ui UI/test scope
- Add/keep tests for thread list selection, live turn streaming, interrupt, approval, and request-resolution cleanup.
- Verify deltas batch into stable assistant rendering and do not force full-list refreshes.
- Cover branch/resume behavior so the selected thread and timeline stay in sync after `thread/resume`.
