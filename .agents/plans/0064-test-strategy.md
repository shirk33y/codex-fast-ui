# Test Strategy

Goal: make regressions in conversation behavior cheap to catch while keeping the
suite fast enough to run during normal development. CLI parity work should be
validated mostly through Rust data/state tests, with browser E2E reserved for
user-visible live behavior that unit tests cannot prove.

## Current State

`cargo test -- --list` currently reports 101 tests across:

- app-server protocol mapping and JSON-RPC frame classification
- auto-response policy for no-prompt approval mode
- `thread/read` and transcript item mapping
- session/state grouping
- composer, shell, render, hook, terminal, diff, and perf helpers

`scripts/check.sh` currently runs:

1. Tailwind build
2. dev launcher lock regression test
3. `cargo fmt -- --check`
4. `cargo clippy --all-targets`
5. `cargo test`
6. `scripts/e2e/live-submit-refresh.sh`
7. native smoke test

The live-submit E2E uses a fake app-server and `agent-browser` behind
`scripts/e2e/live-submit-refresh.sh` to verify that submitted
prompts update the visible conversation without a manual page refresh. It also
covers New chat, rapid thread switching, switching plus prompting, long-thread
autoscroll, streaming/polling visibility, many sidebar rows, Show more, and
menu/select popup behavior.
The script keeps detailed browser/server output in artifacts and prints only a
short pass/fail result.

Current protocol reality: this app does not use browser SSE for conversation UI
updates. The app-server transport is WebSocket JSON-RPC, and the visible live
conversation update path is a bounded `thread/read` polling loop after
`turn/start`. Any test that claims to cover streaming must therefore assert
incremental DOM updates from repeated `thread/read` responses today, then move
to push-event reducer tests when WebSocket notification handling replaces the
polling hot path.

## Test Layers

### Rust Core and State Machine

This is the primary target for CLI parity. Keep most behavior here because these
tests are fast, deterministic, and close to the app-server protocol boundary.

Cover:

- JSON-RPC response/request/notification frame classification
- app-server request auto-response policy while no-prompt mode is active
- `thread/list`, `thread/read`, `thread/start`, and `turn/start` parameter and
  response mapping
- preservation of structured user content, hook prompts, MCP details, dynamic
  tool payloads, web-search payloads, and future notices/usage/warnings
- transcript grouping and turn-level work duration
- live snapshot and active item lifecycle reducers once push streaming is added
- pure renderer helpers: labels, summaries, markdown preprocessing, output
  truncation, status derivation, and diff formatting

Avoid:

- testing Dioxus rendering through helper-only assertions when the behavior is
  really DOM structure
- broad golden fixtures that are painful to review

### Component Snapshots

Add `dioxus-ssr` plus `insta` for small RSX snapshots. This is currently the
largest missing layer.

Snapshot stable component surfaces, not full app pages:

- a turn containing user and assistant messages
- command execution states: running, succeeded, failed, output collapsed
- MCP, dynamic tool, and web-search render blocks
- file change summary, resource card, and diff card
- composer control surface
- pending request cards only if prompts are re-enabled

Snapshot rules:

- keep fixtures tiny and named by behavior
- scrub nondeterministic ids, timestamps, and generated attributes
- prefer semantic attributes and visible labels over brittle class-only checks
- update snapshots only when the visible contract intentionally changes

### Hook Tests

Only test hooks with real logic.

Good targets:

- polling and retry decisions
- live update dedupe
- autoscroll state
- terminal output collapse/truncation
- status derivation

Poor targets:

- hooks that only pass state into RSX
- duplicated assertions that are already covered by state reducers or E2E

### Browser E2E

Keep this suite small but mandatory for user-visible live behavior.

Current mandatory smoke:

- submit prompt
- fake app-server records active turn
- UI updates without page refresh
- expected assistant text appears in the DOM

Expanded conversation smoke should stay in `scripts/e2e/live-submit-refresh.sh`
and use `agent-browser`:

- New chat starts with no selected thread and sends `thread/start` followed by
  `turn/start`
- switching between existing chats preserves selection and accepts a prompt in
  the newly selected thread
- long conversation selection lands at the bottom and the scroll button reaches
  the bottom in one click
- streaming/polling displays intermediate and final assistant text without a
  manual browser refresh
- model/project selects focus search and filter; effort select opens as a plain
  popup; all close on Escape/outside click and keep pointer cursors for options
- sidebar thread/project menus expose only implemented actions

Fake app-server notes:

- `turn/start` prompt text comes from `params.input[0].text`, not
  `params.prompt`
- app-server thread timestamps may arrive as seconds or milliseconds; normalize
  before rendering sidebar relative times
- the fake server should return different bodies across repeated `thread/read`
  calls for the active turn, otherwise the E2E cannot detect live update
  regressions

Add E2E only for paths that require the browser boundary:

- submit/live update and streaming visibility
- composer keyboard behavior
- scroll/autoscroll behavior
- popup/menu behavior that depends on DOM focus
- future file/image rendering checks where browser asset loading matters

If the E2E suite grows beyond one shell + `agent-browser` script, split it into
more `scripts/e2e/` entrypoints that share the fake app-server. Playwright is an
optional smoke/debug tool only; its browser cache is not stable enough on this
host to be a required local or pre-commit dependency.

### Native, Mobile, and Blitz

Keep native smoke small until the native renderer is a first-class target.

Mobile is deferred until there is a real mobile shell. When it exists, use Appium
and locate controls by accessibility id, role, label, or stable visible text.

Blitz automation is deferred until WebDriver/BiDi is usable. Until then, use
native smoke and screenshot/golden checks only where they catch real regressions.

## Selector and Accessibility Contract

RSX should expose stable automation semantics as features are touched.

Use:

- `data-testid` for composer, thread, turn, message, tool, request, popup, and
  shell status blocks
- `aria-label` for icon-only controls and compact controls
- `role` and landmark semantics for sidebar navigation, main conversation,
  notices, dialogs/popovers, and status regions
- stable visible text for user-facing commands where text is the natural locator

Immediate gaps to close:

- add a stable selector/role for the conversation scroll container
- add stable selectors for turn rows and item rows
- add semantic labels for sidebar project toggles and thread rows
- add selectors for command/tool/file-change render blocks
- keep `#composer-prompt` because existing E2E depends on it

## Recommended Next Steps

1. Add `dioxus-ssr` and `insta` dev dependencies.
2. Add the first SSR snapshot for a small conversation turn.
3. Add stable selectors/roles to `AppShell`, `Sidebar`, and core render blocks.
4. Convert the live-submit E2E to target stable selectors where practical.
5. Introduce a small reducer/state module for live push events before expanding
   streaming behavior; test it heavily in Rust before wiring UI.
6. Keep `scripts/e2e/live-submit-refresh.sh` in `scripts/check.sh`.

## Non-Goals

- Full Desktop visual parity snapshots before CLI parity is done.
- Large screenshot golden suites for every screen.
- Mobile/Appium work before mobile UI exists.
- Re-enabling approval prompts while the active product decision is no prompts
  and auto-approve.
