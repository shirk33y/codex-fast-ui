# Virtual list and tool-block sizing

## Goal

Build a conversation renderer that stays visually stable while long threads,
streaming updates, measured markdown responses, and tool-like blocks change
size.

The user-visible target is zero screen jump: the current visual anchor should
not move when blocks are measured, cached heights arrive, a live block streams,
or a width bucket changes. Internal `scrollTop` correction is allowed when it
preserves what the user sees.

This plan refines `.agents/todos/0124-conversation-block-height-cache-virtual-list.md`.

## Block policy

There are two rendering families.

### Assistant responses

- Responses are unlimited by default.
- They are virtual-list rows with measured variable height.
- They are not preview-capped by the tool-block size classes.
- Their measured heights can be cached and refined lazily.

### Tool-like blocks

Tool-like blocks include:

- terminal / command output
- diffs / file changes
- thinking / reasoning

Thinking is visually treated as a tool-like block, not as an assistant response.

Tool-like blocks use fixed classes:

- **Class 1:** one row summary.
  Examples: `Edited tailwind.rs +434 -12`, `Thinking`, `Ran cargo test`.
- **Class 2:** title row plus 3 content rows. Live content tails should follow
  while running.
- **Class 3:** manual per-block expansion, 12 content rows by default, with
  internal scrolling.

Class 4 is intentionally deferred. Tool-like blocks should not expand into
unbounded page height for now; use internal scrolling instead.

Class 1 must still be informative:

- running/completed status
- duration where available
- file or command label
- diff counts
- output/error counts when useful

Class 2 and class 3 previews are type-specific:

- terminal: last output rows
- thinking: last reasoning summary rows
- diff: always grouped per file, never one mixed global tail

## Composer toggles

Add compact icon toggles in the composer row for:

- terminal
- diff
- thinking

Rules:

- All tool-like types default to class 1.
- If a type toggle is enabled, newly created blocks of that type start at
  class 2.
- Toggle changes affect future blocks only.
- Toggle changes do not retroactively expand or collapse historical blocks.
- Toggle changes do not mutate blocks that already exist.
- Class 3 is manual, per block only.
- Manual class 3 state wins over automatic class 1/class 2 policy.
- Toggles are icon-only in the compact row, with active/inactive styling and
  tooltips.
- No counters in the composer toggles for v1. Any live counts belong inside
  the block row.

State:

- Toggle state is per thread.
- A new thread starts from the last-used config.
- Toggle state persists across app reloads.

Rationale:

- Future-only toggles avoid surprising retroactive layout changes.
- Per-thread state matches conversation-specific display preferences.
- Last-used defaults keep new-thread behavior ergonomic.

## Width buckets

Use four discrete width buckets instead of continuous responsive measurement:

- mobile
- middle-1
- middle-2
- thread-max

`thread-max` is the current maximum conversation content width. The two middle
buckets should be spaced linearly between mobile and thread-max unless profiling
or real layout breakpoints show a better split.

When the app window resizes, the virtual list switches buckets. It should not
try to smoothly interpolate all cached heights.

## Height model

The virtual list should maintain stable keyed rows:

```text
block_key = stable conversation render-block id
content_revision = hash/version for the rendered content shape
width_bucket = one of the four discrete buckets
render_version = version for CSS/markdown/layout rules
```

Tool-like class 1/2/3 heights are deterministic CSS/layout constants and do
not need persisted exact row measurements.

Assistant responses and other non-deterministic rows are measured with
`ResizeObserver` after mount. Measurement updates must be batched so the scroll
path does not force layout repeatedly.

## Scroll invariants

- Preserve the first visible anchor when measured heights above the viewport
  change.
- Preserve bottom pinning only when the user is already near bottom.
- If the user has scrolled away from bottom, streaming append/growth must not
  force-scroll.
- Internal scroll correction should be immediate enough to avoid visible jump,
  but writes must be guarded so programmatic scroll is not treated as user
  scroll.
- Nested scroll regions inside tool-like blocks must not pause parent thread
  autoscroll.
- Browser scroll anchoring should be explicitly controlled; do not rely on it as
  the only stabilizer.

Expansion rule:

- Class 3 expansion uses the minimum scroll adjustment needed to reveal useful
  content.
- Top-align only when the expanded block is taller than the viewport.

## IndexedDB persistence

Use IndexedDB only. Do not build OPFS, SQLite, or worker storage for this
feature.

In-memory state is always the source of truth for rendering. IndexedDB is a
delayed cache.

Rules:

- No synchronous storage access in render, scroll, measurement, or resize paths.
- No `localStorage` for height cache.
- IndexedDB reads happen after mount and fill cache lazily.
- IndexedDB writes are debounced, idle, and batched.
- Storage failure or cache loss must not be user-visible.
- Cache loss falls back to estimates or parent aggregate heights.

One IndexedDB database should hold separate object stores:

- `thread_prefs`
- `height_l0_thread_totals`
- `height_l1_chunk_totals`
- `height_l2_row_heights`
- `metadata`

## Multilevel height cache

Use a degradable cache so evicting details does not force full remeasurement.

### L0 thread totals

Key:

```text
thread_id + width_bucket + render_version
```

Value:

```text
total_height
block_count
measured_count
exact
updated_at
```

Never delete L0 during normal cache eviction. It is tiny and keeps the scrollbar
range close even when detailed cache is gone.

### L1 chunk totals

Use fixed-size block chunks. Default chunk size: 128 blocks.

Key:

```text
thread_id + width_bucket + render_version + chunk_index
```

Value:

```text
total_height
block_count
measured_count
updated_at
```

Evict L1 only after L2 has been reduced. L1 lets the list fill missing row
heights from a nearby aggregate instead of recalculating the full thread.

### L2 row heights

Key:

```text
thread_id + width_bucket + render_version + block_key + content_revision
```

Value:

```text
height
row_kind
updated_at
```

Evict L2 first with per-thread and global caps. L2 is useful but disposable.

L2 should mainly store non-deterministic measured rows:

- assistant responses
- unusual content/resource rows whose height is not fixed by class CSS

Do not persist deterministic class 1/2/3 tool-like heights.

## Lazy width measurement

Normal use measures only the active width bucket.

Other width buckets can be filled later only when all of these are true:

- thread is stable
- user is idle
- no live turn is streaming
- no scroll is in progress
- current bucket is already settled enough

For an unmeasured width bucket:

- use deterministic class heights for tool-like rows
- scale response heights from the nearest measured width bucket when available
- otherwise use per-kind estimates
- refine lazily near the viewport

## Virtual-list core

Add a pure Rust core before Dioxus/browser integration.

Responsibilities:

- width bucket selection
- stable row metadata
- deterministic class heights for tool-like rows
- per-kind estimates
- L0/L1/L2 cache merge
- Fenwick tree / binary indexed tree prefix sums
- offset to row-index lookup
- row measurement update
- scroll adjustment delta calculation
- virtual range calculation with overscan

Use Fenwick tree prefix sums rather than scanning vectors on scroll.

## Browser integration

Integrate only after the pure core has tests.

Expected browser pieces:

- row DOM keys derived from `block_key`
- top spacer, visible rows, bottom spacer
- `ResizeObserver` for mounted non-deterministic rows
- batched measurement updates
- programmatic-scroll guard
- nested `[data-scrollable]` handling for internal tool scroll areas
- idle/debounced IndexedDB writes
- after-mount IndexedDB reads

Do not run browser E2E until Rust/protocol coverage for this slice is in place.

## Tests

Pure Rust tests first:

- deterministic tool-like class heights
- responses remain measured/unlimited
- class 2 toggle affects newly created blocks only in the policy layer
- class 3 manual state is per block and wins over toggle defaults
- width bucket switch uses independent caches
- nearest-bucket response height scaling fills missing width data
- L2 row heights override L1/L0
- L1 chunk totals fill missing L2 rows
- L0 thread total fills missing L1/L2 rows
- L2 eviction preserves L1/L0 fallback behavior
- Fenwick update changes expected prefix ranges
- offset lookup returns correct visible start
- measurement above viewport produces correct scroll adjustment
- streaming append near bottom stays bottom-pinned
- streaming append away from bottom preserves user anchor

Browser-level tests later:

- mounted row count stays bounded on a 10k-15k block fixture
- toggles persist per thread and seed new threads from last-used config
- toggles do not mutate historical blocks
- terminal/diff/thinking class 2 tails follow while running
- diff previews remain grouped per file
- internal tool scroll does not pause parent autoscroll
- resizing between four width buckets does not visibly jump the anchor

## Implementation order

1. Add pure virtual-height core and tests.
2. Add display policy for response rows vs tool-like rows.
3. Add per-thread composer toggle state model.
4. Add IndexedDB abstraction with no-op/in-memory test implementation.
5. Add L0/L1/L2 cache merge and eviction tests.
6. Integrate virtual range rendering in the conversation body.
7. Add row measurement and scroll correction.
8. Add composer icons and per-block manual class 3 control.
9. Add idle IndexedDB persistence.
10. Add long-thread fixture and bounded-render instrumentation.

## Deferred

- Class 4 unlimited tool-like expansion.
- OPFS / SQLite / worker storage.
- Retroactive toggle-based collapse or expansion of historical blocks.
- Composer toggle counters or badges.
- Full background measurement of all widths while a thread is active.
