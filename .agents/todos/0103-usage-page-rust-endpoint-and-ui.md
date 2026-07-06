# Usage Page Rust Endpoint And UI

## Source
- `/var/home/shirk3y/stuff/opencodex/gui/src/pages/Usage.tsx`

## Goal
Expose usage monitoring in fast-ui after the Rust usage summary pipeline exists.

## Scope
- Add a server function for usage summaries.
- Add a minimal usage view or panel with range selector, totals, per-model table, per-provider table, and simple day buckets.
- Keep the UI quiet and operational, matching fast-ui rather than copying OpenCodex React styling.

## Acceptance
- UI handles empty usage data.
- UI handles unknown token/cost fields explicitly.
- Tests cover endpoint summary shape and display fallback labels.
