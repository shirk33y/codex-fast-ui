# Production Live Streaming Plan

Goal: replace bounded whole-thread polling with a production-grade live update path that survives reconnects, page refreshes, and partial failures.

## Current state

- Control traffic already uses WebSocket JSON-RPC.
- Visible live updates still come from repeated `thread/read` polling after `turn/start`.
- The app needs an actual event stream for incremental turn/item updates, not full-thread refreshes.

## Recommended shape

- Keep WebSocket for commands, approvals, interrupts, and steering.
- Add a resumable event stream for assistant-side state updates.
- Use monotonic event ids or cursors so clients can resume after disconnect.
- Persist the latest cursor on the client and request replay from that point after refresh.
- Keep bounded polling only as fallback when the stream is unavailable.

## Data model

- Each live update event should carry:
  - `event_id`
  - `thread_id`
  - `turn_id` when relevant
  - event kind
  - payload
- The server should be able to replay events from a cursor.
- The client reducer should be idempotent and dedupe by event id.

## Client flow

1. Submit turn over WS.
2. Open or attach to live event stream for that thread.
3. Apply incremental events into active turn/item state.
4. Persist cursor as events arrive.
5. On refresh/reconnect, restore cursor and replay missed events.
6. If stream stalls, fall back to bounded polling until live events resume.

## Server flow

- Keep command RPC separate from update delivery.
- Emit turn/item deltas as stream events.
- Emit completion, interruption, and error terminal events.
- Make replay safe for duplicate delivery and out-of-order reconnects.

## Tests

- Resume after page refresh from last cursor.
- Duplicate event delivery does not duplicate UI rows.
- Stream disconnect falls back to polling.
- Replayed events and live events produce the same final thread state.
- Interrupt and steer still work while the live stream is active.

## Rollout order

1. Define event schema and cursor format.
2. Add server-side event buffer/replay.
3. Add client reducer for incremental live updates.
4. Wire cursor persistence and resume on refresh.
5. Keep polling fallback behind a clear branch.
6. Convert tests and E2E coverage to assert live incremental updates.
