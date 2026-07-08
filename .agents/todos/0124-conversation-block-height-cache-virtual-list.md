# Conversation block height cache and virtual list

## Goal

Make very long conversations usable by rendering only the visible window while
preserving stable scroll position, bottom anchoring, and desktop-like
conversation behavior.

Detailed design decisions now live in
`.agents/plans/0166-virtual-list-tool-block-policy.md`. This todo
tracks the long-conversation performance goal; the plan is the current source
for tool-block sizing, composer toggles, width buckets, IndexedDB persistence,
and the multilevel height cache.

## Current scale estimate

Measured from the current long Codex rollout for this thread:

- `response_item`: 13,213
- `event_msg`: 5,033+
- message payloads: 2,262
- assistant messages/deltas: 1,983
- function calls: 4,041
- function outputs: 4,039
- reasoning items: 2,001
- patch/file-change events: 372
- context compact markers: 56
- rough visible block count under current policy: about 10,700
- rough visible block count under richer parity/stress policy: about 12,700

Estimated total scroll height:

- 10,700 blocks * 120 px: about 1.28M px
- 10,700 blocks * 180 px: about 1.92M px
- 10,700 blocks * 240 px: about 2.57M px
- 12,700 blocks * 240 px: about 3.05M px
- 12,700 blocks * 360 px: about 4.58M px

This is large enough that keeping every block mounted and measuring all blocks
on every resize/scroll is not viable.

## Tracker scope

This todo tracks the long-conversation performance work. Keep exact design
rules in `.agents/plans/0166-virtual-list-tool-block-policy.md` so
this file stays a stable task tracker instead of a second source of truth.

High-level direction:

- render only the visible conversation window plus overscan
- use stable keyed render blocks
- maintain prefix sums with a Fenwick tree / binary indexed tree
- preserve visual scroll anchors while measured heights refine
- keep responses as unlimited measured rows
- keep terminal, diff, and thinking blocks on fixed class 1/2/3 policies
- persist height cache lazily through IndexedDB only
- use a multilevel height cache so detailed row eviction can fall back to
  chunk totals and thread totals

## Research notes

- TanStack Virtual recommends `estimateSize` and dynamic measurement for
  unknown item sizes:
  https://tanstack.com/virtual/latest/docs/api/virtualizer
- TanStack's 2026 performance writeup describes replacing hot-path structures
  with a Fenwick-tree-based approach for large dynamic lists:
  https://tanstack.com/blog/tanstack-virtual-perf-and-ios
- Existing virtualized list systems use measurement caches plus just-in-time
  measuring for dynamic rows, e.g. React Virtualized `CellMeasurerCache`.

## Milestones

1. Add the pure Rust virtual-height core and tests described in the plan.
2. Add response-vs-tool-like display policy.
3. Add per-thread composer toggle state for terminal, diff, and thinking.
4. Add IndexedDB-only persistence with L0/L1/L2 height cache.
5. Integrate virtual range rendering in the conversation body.
6. Add row measurement and scroll correction.
7. Add long-thread regression fixture and performance instrumentation:
   - mounted block count
   - measured block count
   - total virtual height
   - scroll range compute time
   - resize update count
