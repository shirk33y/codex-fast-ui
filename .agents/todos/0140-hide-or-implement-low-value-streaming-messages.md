# Hide or implement low-value streaming messages

## Problem

The conversation UI still exposes internal/lifecycle rows that read like raw
debug output instead of useful chat state. Screenshot evidence showed visible
messages such as:

- `Streaming response...`
- `thread token usage`
- `thread goal cleared`
- repeated `hook` rows
- ambiguous work/status rows such as `Working for 11s`

These should not appear as generic transcript messages. Each event needs an
explicit UI decision: either render it as meaningful state/card, or suppress it
from the conversation surface.

## Scope

- Audit app-server/CLI event mapping for all low-value lifecycle/status rows
  that can currently reach the visible transcript.
- Compare against Codex Desktop/TUI/app-server semantics before deciding hidden
  vs visible behavior.
- Replace `Streaming response...` with a proper live-state indicator if it is
  still needed, otherwise hide it.
- Keep runtime state small and local to fast-ui; do not import broad upstream
  TUI/core machinery just to classify these rows.
- Add Rust-first reducer/rendering tests for every changed event path.

## Acceptance

- Raw lifecycle/debug labels no longer appear as standalone conversation rows.
- Any visible replacement is actionable and matches upstream semantics.
- `Streaming response...` is gone or replaced by a clear, designed live state.
- Rust tests cover suppress/render decisions for affected events.
- E2E coverage can be added later with the broader parity pass.
