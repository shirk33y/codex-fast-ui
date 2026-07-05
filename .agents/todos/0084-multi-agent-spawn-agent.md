# multi-agent spawn-agent parity

## Sources reviewed
- `codex-clients/codex-threads/README.md`
- `codex-clients/codex-threads/AGENTS.md`
- `codex/AGENTS.md`
- `codex/codex-rs/core/src/config/mod.rs`
- `codex/codex-rs/features/src/feature_configs.rs`
- `codex/codex-rs/features/src/lib.rs`
- `codex/codex-rs/app-server/README.md`
- `codex/codex-rs/app-server/tests/suite/v2/turn_start.rs`
- `codex/codex-rs/core/src/agent/control_tests.rs`

## Behavior to port
- Multi-agent mode is now driven by config and turn metadata, not a legacy `multiAgentMode` toggle.
- `MultiAgentV2` carries root/subagent usage hint text, max concurrent threads per session, and optional hide-metadata behavior.
- App-server emits `spawn_agent`-style collab tool activity and can expose parent/child agent role metadata unless hidden.

## App-server events/methods
- `thread/start`
- `thread/resume`
- `turn/start`
- `turn/completed`
- `item/started`
- `item/completed`
- `item/agentMessage/delta`
- collab tool call payloads for `spawn_agent`

## Fast-ui UI/test scope
- Show spawned subagent activity as structured timeline items, not plain assistant text.
- Preserve root vs subagent hints if the model/config surface exposes them.
- Add regression coverage for spawned-agent metadata visibility, streamed agent-message delta batching, and turn completion ordering.

