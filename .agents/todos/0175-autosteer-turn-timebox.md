# Autosteer Turn Timebox

Track an "autosteer" mode for long assistant turns: the user should not have to
wait until the current turn fully completes before the agent can decide the next
useful action.

## Goal

- After a new steer/prompt arrives during an active turn, wait only for a short
  grace window, initially about 2 seconds.
- After the grace window, let the agent/controller choose one of:
  - interrupt the active turn and submit the steer as the next turn;
  - keep the active turn running and start useful background work in parallel;
  - defer submission when the active turn is clearly about to finish.
- Keep user-visible state explicit: pending steer, active turn, background task,
  interrupted turn, and submitted follow-up must be distinguishable in the UI.

## Investigation

- Check whether Codex app-server already exposes a safe primitive for this:
  active-turn interruption, queued steering, parallel/background task execution,
  or subagent-style work that does not require ending the current turn first.
- Verify the real protocol shape before designing UI state. The app-server can
  broadcast to multiple websocket clients, but prior transport notes say the
  session model still appears to have one active assistant turn per thread.
- Compare against TUI/Desktop behavior for steering while a turn is running.

## Acceptance

- Add a small state machine for pending autosteer decisions with the 2s default
  timeout configurable in one place.
- Cover the race cases in regression tests:
  - active turn completes before the timeout;
  - timeout fires and the app interrupts/submits;
  - timeout fires and the app keeps the turn while marking background work;
  - archived/closed thread rejects autosteer cleanly.
- Browser-visible UI must show what happened without requiring refresh.
