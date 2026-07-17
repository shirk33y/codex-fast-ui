# Thread UI regression repro

## Target behavior

- Active code, diff, and terminal output opens automatically, shows six lines,
  follows new output, then collapses after completion. The 32px bottom fade
  toggles to sixteen lines.
- Autoscroll follows live output only while the reader is at the bottom; the
  scroll-down control is shown above the composer otherwise. Browser coverage
  verifies the control becomes visible after a manual scroll, returns to the
  bottom on click, and remains at bottom during partial streaming.
- Thread history is static DOM. Removing intrinsic `content-visibility` fixes
  drag-scrollbar jumps without a virtual list.
- Local prompt images are converted to bounded `data:` URLs before rendering.
- Turn work is grouped above the final answer as open `Working for ...` and
  collapsible `Worked for ...`, using `task_complete.duration_ms`.
- Diff cards use a dark, pastel add/remove palette with line gutters; raw
  created/deleted file content is normalized to `+`/`-` lines first. Cards are
  separated, each has a 150ms darker hover fade; terminal cards use the same
  compact/fade treatment without gutters.
- Mobile drawer, header actions, model/effort selects, rename, logo confirm,
  upload/drop, and project drag targets are browser-covered. Long unbroken
  prompt text is checked at 390px so its bubble cannot enlarge or clip the
  conversation viewport; interactive mobile controls and selector options are
  verified by viewport bounds plus hit-testing.
- Hook prompt fragments render as Markdown, rather than as a literal `pre`
  block. Expandable work/tool summaries use a pointer cursor.
- Sidebar thread menus render above the conversation pane. The sidebar
  background owns the stacking isolation, not the sidebar container, so the
  menu can receive clicks past the sidebar edge.
- Project moves accept either a project header or an insertion line above a
  target thread. Assignment is persisted as a bounded, non-content browser
  preference (`thread → cwd`), because the app-server protocol exposes no
  persistent project-assignment operation (Desktop uses a host-side store).

## Performance repro

Use a fresh artifact directory on every run:

```bash
scripts/stop-stale-dioxus.sh
CODEX_FAST_UI_PERF_ARTIFACT_DIR=.agents/artifacts/NNNN-thread-load-profile \
  CODEX_FAST_UI_PERF_DX_PROFILE='' \
  CODEX_FAST_UI_PERF_KEEP_WASM_NAMES=1 \
  CODEX_FAST_UI_PERF_SWITCHES=3 \
  .agents/scripts/0138-thread-switch-perf-repro.py
jq '{outcome, timing: .switchResult.durations, long_tasks: .switchResult.longTasks}' \
  .agents/artifacts/NNNN-thread-load-profile/summary.json
```

The script creates a synthetic pair of 180-turn threads, builds an isolated
WASM bundle with symbols/names, switches between them, and records trace,
browser, fake-server, and bundle logs.

Evidence:

- `0187-thread-load-full-profile`: before the syntax budget, first switch
  2057ms; 36 long tasks; max 1506ms. Samples resolve to
  `syntect`/`comrak` and Dioxus DOM writes.
- `0190-thread-load-syntax-budget-profile`: after the change, three switches
  376ms / 357ms / 324ms; no task above 500ms; max 255ms.
- `0186-thread-load-baseline-bundle-fixed`: one-turn baseline, 70ms and no
  long tasks. Earlier `0178` and `0184` attempts are retained failures that
  proved the old `dx serve` harness could time out before WASM mount.

## Full regression suite

```bash
cargo test
cargo xtask e2e --build-only
cargo xtask e2e --no-build
scripts/check-visual-snapshots.sh
```

`cargo xtask e2e` fingerprints inputs and reuses the default development bundle
when unchanged. Use `--release` only for production-like performance checks.
The visual scenario overwrites 33 flat committed candidates:
`screenshots/<scenario>-{desktop,tablet,mobile}.png` for 11 scenarios. The
check script intentionally fails until changed candidates are inspected and
staged; pre-commit runs it through `scripts/check.sh`.

## Live autoscroll regression

Reproduce after one explicit bundle build:

```bash
cargo xtask e2e --build-only
cargo xtask e2e e2e_thread_switching_and_autoscroll --no-build
cargo xtask e2e e2e_switch_during_generation --no-build
cargo xtask e2e e2e_live_partial_before_final --no-build
for i in 1 2 3 4 5 6 7 8 9 10; do
  cargo xtask e2e e2e_live_terminal_autoscroll --no-build || exit $?
done
```

The terminal case requires the final streamed terminal line before the final
assistant message, then checks its compact six-line auto-follow state and the
conversation bottom after completion. On failure it writes a DOM timing trace
next to the normal E2E artifacts.

Historical audit: `eb7c3b4` introduced incremental-live-turn gating. The
`item/started` snapshot did not mark its enclosing turn active, so following
terminal and agent deltas were classified as closed and discarded. The fake
app-server sent terminal deltas at 0.8s and 2.0s; the DOM trace confirmed those
frames arrived but left the local snapshot unchanged until completion. Marking
`item/started`/`item/updated` active fixes that path. `5200dcf` batches scroll
mutations in a frame and remains relevant to scroll-button performance, but
does not explain missing live terminal DOM.

Current focused result: 414 Rust tests green; all 12 Chromiumoxide scenarios
green; 33 visual candidates generated twice without baseline drift. Visual
capture injects static motion CSS before interactions so animated spinners
cannot create timing-only diffs.

The E2E suite covers composer attachments, streaming/switching/autoscroll,
scroll-down visibility and click recovery, sidebar menu edge hit-testing,
mobile navigation/menu/model/effort/rename/logo confirmation, mobile popup and
long-bubble geometry, both project drop targets, compact file-diff geometry,
and desktop/tablet/mobile visual snapshots. Every browser assertion first
checks `public/js-errors.js`; it catches uncaught errors plus rejections, and
the autoscroll test invokes the WASM-facing public helpers to prevent hidden
`ReferenceError`s. It also requires a genuinely overflowing alpha history to
land at bottom after thread switch, and exercises hamburger close/reopen plus
code/diff/terminal compact 6-line, expanded 16-line, and bottom-scroll states.
