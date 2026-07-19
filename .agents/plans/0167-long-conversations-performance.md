# Long conversations performance

## Goal

Make long conversations feel stable and fast without changing protocol truth or
surprising the user with layout jumps.

Primary user-visible target: the current visual anchor should not move when
rows are measured, live content streams, cached heights arrive, or the window
switches between width buckets. Programmatic `scrollTop` correction is allowed
when it preserves what the user sees.

This supersedes:

- `.agents/plans/0065-conversation-ui-cli-parity-and-long-thread-performance.md`
- `.agents/plans/0166-virtual-list-tool-block-policy.md`

## Current Decisions

- The current conversation view is a static DOM list, not a virtual list.
  Do not add a Fenwick tree or estimated-height virtualization to fix a visual
  scrollbar jump before a measured scale problem requires it.
- Historical turns must not use `content-visibility: auto` with an intrinsic
  height: that makes the browser report placeholder scroll height while the
  scrollbar is dragged, then jump when rows become visible.
- Keep historical turn heights visually static. The only allowed intentional
  height change is an explicit user expansion/collapse of a tool-like block.
- Active terminal, diff, and markdown-code previews are six lines high and
  internally follow new output. Their bottom fade has a 32px hover hit-area;
  clicking it toggles the preview between six and sixteen lines.
- `localStorage` is limited to bounded, non-content UI metadata such as the
  explicit thread-to-project assignment. Do not use it for render or height
  caches.
- No OPFS, SQLite, or worker storage for this slice.
- Future render/height persistence, when needed, is IndexedDB only.
- In-memory render state remains the source of truth.
- Assistant responses are unlimited by default and measured as variable-height
  rows.
- Tool-like blocks use deterministic size classes.
- Thinking is visually treated as a tool-like block.
- Class 4 unlimited tool-block expansion is deferred.
- Virtualization must be paired with in-app thread search because browser
  Ctrl+F cannot find unmounted rows.

## Regression Evidence (2026-07-16)

- `.agents/scripts/0138-thread-switch-perf-repro.py` builds an isolated web
  bundle with WASM debug symbols and names, then profiles synthetic thread
  switches with `agent-browser`.
- Before the syntax budget, the 180-turn fixture produced a 1.51s main-thread
  task and six tasks above 500ms; symbols resolved the hotspot to
  `syntect`/`comrak` syntax highlighting plus DOM replacement.
- Long code fences now skip syntax highlighting once their combined code length
  exceeds the 16-line expanded preview. The same fixture completed three
  switches in 324-376ms, with no task above 500ms (longest 255ms).
- This is intentionally not a virtualizer: historical DOM remains static and
  its geometry is not replaced with estimated heights.

## Rendering Families

### Assistant responses

- Unlimited by default.
- Static DOM rows with measured variable height.
- Not capped by tool-block size classes.
- Do not defer their rendering or replace them with intrinsic-size placeholders.

### Tool-like blocks

Tool-like blocks include:

- terminal / command output
- diffs / file changes
- thinking / reasoning

Classes:

- **Class 1:** one informative summary row.
- **Class 2:** title row plus 3 content rows.
- **Class 3:** manual per-block expansion, 16 content rows by default, with
  internal scrolling.

Class 1 must still show useful state: running/completed status, duration when
available, file or command label, diff counts, and output/error counts where
useful.

Class 2 and 3 previews are type-specific:

- terminal: last output rows
- thinking: last reasoning summary rows
- diff: grouped per file, never one mixed global tail

Tool-like class heights should be pure CSS/layout constants. If content changes
their outer height, the virtual list loses predictability.

## Composer Expansion Toggles

Add compact icon toggles in the composer row for:

- terminal
- diff
- thinking

Rules:

- All tool-like types default to class 1.
- If a type toggle is enabled, newly created blocks of that type start at class
  2.
- Toggle changes affect future blocks only.
- Toggle changes do not retroactively expand or collapse historical blocks.
- Toggle changes do not mutate blocks that already exist.
- Class 3 is manual, per block only.
- Manual class 3 state wins over automatic class 1/class 2 policy.
- Toggles are icon-only, with active/inactive styling and tooltips.
- No counters in composer toggles for v1.

State:

- Toggle state is per thread in memory for the current implementation.
- A new thread may seed from the last-used in-memory config while the app is
  running.
- Cross-reload persistence is deferred until the IndexedDB phase.

## Deferred Virtualization Design

The following sections are retained only as a future design if profiling proves
that a static DOM list is the bottleneck. They are not an implementation plan
for the current scrollbar-jump fix. Any future virtualizer must preserve the
same static visual anchor invariant before replacing the current renderer.

## Width Buckets

Use four discrete width buckets:

- mobile
- middle-1
- middle-2
- thread-max

`thread-max` is the current maximum conversation content width. The two middle
buckets should be spaced linearly between mobile and thread-max unless real
layout breakpoints prove better values.

When the app window resizes, switch buckets. Do not interpolate cached heights
continuously.

## Height Keys

Stable height identity:

```text
block_key = stable conversation render-block id
content_revision = hash/version for rendered content shape
width_bucket = one of the four discrete buckets
render_version = version for CSS/markdown/layout rules
```

Tool-like class 1/2/3 heights are deterministic and do not need persisted exact
row measurements.

Assistant responses and other non-deterministic rows are measured with
`ResizeObserver` after mount. Measurement updates must be batched so scroll
paths do not repeatedly force layout.

## Scroll Invariants

- Preserve the first visible anchor when measured heights above the viewport
  change.
- Preserve bottom pinning only when the user is already near bottom.
- If the user has scrolled away from bottom, streaming append/growth must not
  force-scroll.
- Guard programmatic scroll writes so they are not treated as user scroll.
- Nested scroll regions inside tool-like blocks must not pause parent thread
  autoscroll.
- Explicitly control browser scroll anchoring; do not rely on it as the only
  stabilizer.

Expansion rule:

- Class 3 expansion uses the minimum scroll adjustment needed to reveal useful
  content.
- Top-align only when the expanded block is taller than the viewport.

## Potential Virtual-list Core

Add a pure Rust core before Dioxus/browser integration.

Responsibilities:

- width bucket selection
- stable row metadata
- deterministic class heights for tool-like rows
- per-kind estimates
- cache merge
- Fenwick tree / binary indexed tree prefix sums
- offset to row-index lookup
- row measurement update
- scroll adjustment delta calculation
- virtual range calculation with overscan

Use Fenwick tree prefix sums rather than scanning vectors on scroll.

## Future IndexedDB Height Cache

IndexedDB is for delayed cache only, not render truth.

Rules:

- No synchronous storage access in render, scroll, measurement, or resize paths.
- Reads happen after mount and fill cache lazily.
- Writes are debounced, idle, and batched.
- Storage failure or cache loss must not be user-visible.
- Cache loss falls back to estimates or parent aggregate heights.

One IndexedDB database can hold:

- `thread_prefs`
- `height_l0_thread_totals`
- `height_l1_chunk_totals`
- `height_l2_row_heights`
- `metadata`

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

Never delete L0 during normal cache eviction.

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

Evict L1 only after L2 has been reduced.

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

Evict L2 first. Do not persist deterministic class 1/2/3 tool-like heights.

## Lazy Width Measurement

Normal use measures only the active width bucket.

For an unmeasured width bucket:

- use deterministic class heights for tool-like rows
- scale response heights from the nearest measured width bucket when available
- otherwise use per-kind estimates
- refine lazily near the viewport

Other width buckets can be filled later only when the user is idle, no live turn
is streaming, no scroll is in progress, and the current bucket is settled.

## Search Prerequisite

Before aggressive virtualization, add in-app thread search. Native browser
Ctrl+F only sees mounted DOM, so it is incomplete once old rows unmount.

Preferred source:

- server-backed `thread/search` when available
- local indexed text only if server search cannot provide the needed UX

## Tests

Pure Rust tests first:

- deterministic tool-like class heights
- responses remain measured/unlimited
- class 2 toggle affects newly created blocks only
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
- toggles do not mutate historical blocks
- terminal/diff/thinking class 2 tails follow while running
- diff previews remain grouped per file
- internal tool scroll does not pause parent autoscroll
- resizing between four width buckets does not visibly jump the anchor

## Implementation Order

1. Add pure virtual-height core and Rust tests.
2. Add display policy for response rows vs tool-like rows.
3. Add per-thread in-memory composer toggle state.
4. Add virtual range rendering in the conversation body.
5. Add row measurement and scroll correction.
6. Add composer icons and per-block manual class 3 control.
7. Add long-thread fixture and bounded-render instrumentation.
8. Add in-app thread search.
9. Add IndexedDB height cache abstraction and no-op/in-memory test
   implementation.
10. Add L0/L1/L2 cache merge and eviction tests.
11. Add idle IndexedDB persistence.

## Deferred

- Full thread body caching.
- Class 4 unlimited tool-like expansion.
- OPFS / SQLite / worker storage.
- Retroactive toggle-based collapse or expansion of historical blocks.
- Composer toggle counters or badges.
- Full background measurement of all widths while a thread is active.
