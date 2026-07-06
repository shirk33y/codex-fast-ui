# Conversation block height cache and virtual list

## Goal

Make very long conversations usable by rendering only the visible window while
preserving stable scroll position, bottom anchoring, and desktop-like
conversation behavior.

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

## Proposed design

Use a variable-height virtual list with a persistent measurement cache.

- Treat each conversation render block as a stable keyed row.
- Cache measured height by `(block_key, width_bucket, collapsed_state,
  content_revision)`.
- Use a small number of predefined width buckets instead of smooth continuous
  width transitions. Example buckets: `narrow`, `medium`, `wide`, `full`.
- When viewport width crosses a bucket boundary, invalidate only the active
  bucket view and reuse estimates until measured.
- Maintain prefix sums with a Fenwick tree / binary indexed tree, not a plain
  vector scan. This gives:
  - `O(log n)` height updates after measurement
  - `O(log n)` scroll offset -> block index lookup
  - `O(1)` total height read if tracked separately
- Keep per-kind fallback estimates for unmeasured blocks:
  - user prompt
  - assistant markdown
  - code block
  - terminal command
  - diff/file-change block
  - compact/status separator
  - attachment preview
  - subagent/collaboration row
- Render visible range plus overscan above/below.
- Preserve bottom anchoring while streaming. If user is near bottom, append and
  keep pinned; if user scrolled away, do not force-scroll.
- Preserve scroll position when blocks above viewport are measured or collapse
  state changes by applying accumulated delta to `scrollTop`.
- Store expanded/collapsed state separately from measurement cache, then derive
  measurement revision from that state.

## Research notes

- TanStack Virtual recommends `estimateSize` and dynamic measurement for
  unknown item sizes:
  https://tanstack.com/virtual/latest/docs/api/virtualizer
- TanStack's 2026 performance writeup describes replacing hot-path structures
  with a Fenwick-tree-based approach for large dynamic lists:
  https://tanstack.com/blog/tanstack-virtual-perf-and-ios
- Existing virtualized list systems use measurement caches plus just-in-time
  measuring for dynamic rows, e.g. React Virtualized `CellMeasurerCache`.

## Implementation sketch

1. Add a pure Rust `VirtualBlockHeights` module with:
   - width bucket selection
   - block estimate lookup
   - measured height cache
   - Fenwick tree prefix sums
   - offset-to-index lookup
2. Add Rust tests for:
   - stable total height from estimates
   - measured height update changes only expected prefix ranges
   - offset lookup returns correct visible start
   - width bucket switch uses separate cached measurements
   - collapsed block measurement does not corrupt expanded measurement
   - streaming append near bottom keeps bottom anchored
   - streaming append away from bottom preserves user scroll
3. Integrate with Dioxus thread rendering:
   - compute virtual range from scroll container height and scroll offset
   - render top spacer, visible blocks, bottom spacer
   - measure rows with `ResizeObserver`
   - update cache without remounting the whole thread
4. Add regression fixture based on a generated 10k-15k block conversation.
5. Add performance instrumentation:
   - mounted block count
   - measured block count
   - total virtual height
   - scroll range compute time
   - resize update count

## Open decisions

- Decide exact width buckets from current thread/prompt layout breakpoints.
- Decide whether to persist height cache across page reloads in localStorage or
  keep it memory-only at first.
- Decide if hidden/low-value rows should be represented in the virtual index or
  filtered before virtualization.
