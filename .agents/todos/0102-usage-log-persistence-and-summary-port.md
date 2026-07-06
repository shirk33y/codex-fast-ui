# Usage Log Persistence And Summary Port

## Source
- `/var/home/shirk3y/stuff/opencodex/src/usage-log.ts`
- `/var/home/shirk3y/stuff/opencodex/src/usage-summary.ts`
- Key functions: `normalizeUsageEntry`, `appendUsageEntry`, `summarizeUsage`, `bumpDayModel`, `buildModels`, `buildProviders`, `buildDayGrid`

## Goal
Add a Rust usage pipeline in fast-ui for request/turn usage monitoring.

## Scope
- Capture request id, thread id, turn id, timestamp, provider, model, resolved model, status, duration, and token counts when app-server exposes them.
- Persist normalized usage entries in an append-only local file or small structured store.
- Add summary logic for date range totals, per-day buckets, per-model stats, and per-provider stats.
- Treat missing token data as unknown instead of zero.

## Acceptance
- Rust tests cover normalization of partial and complete usage records.
- Rust tests cover aggregation by day, model, and provider.
- Failed/cancelled turns are represented without corrupting totals.
- Usage storage never depends on the live user Codex DB.
