# Usage Debug Trail Port

## Source
- `/var/home/shirk3y/stuff/opencodex/src/usage-debug.ts`
- Key functions: `usageDebugPath`, `isUsageDebugEnabled`, `appendUsageDebug`, `trimRollingFile`

## Goal
Port OpenCodex-style usage diagnostics into fast-ui Rust code so malformed, missing, or dropped usage events are observable without polluting the normal usage summary.

## Scope
- Add an opt-in debug trail for raw usage-related events and normalization decisions.
- Keep debug records separate from normalized usage records.
- Preserve unknown vs zero token-count distinctions in debug output.
- Bound the debug file size with rolling trim behavior.
- Avoid writing to the live user Codex DB.

## Acceptance
- Rust tests cover debug disabled/enabled behavior.
- Rust tests cover rolling trim limits.
- Rust tests cover malformed usage payloads being logged for diagnosis while normal summaries remain valid.
