<!-- project-index-summary: A fast, native Dioxus-based UI for Codex conversations. -->

# Codex Fast UI

A fast, native Dioxus-based UI for Codex conversations.

## Architecture

- **Framework**: Dioxus 0.8 alpha with Blitz native rendering for desktop
- **Styling**: Tailwind CSS v4 (ChatGPT-neutral dark palette)
- **Markdown**: comrak with GFM-style HTML output
- **Native rendering**: GPU-backed via Blitz/Vello on top of wgpu/winit
- **Native caveats**: clipboard and drag-and-drop are handled through app-level
  adapters so the renderer can switch between Blitz and webview cleanly.
- **Stylesheet**: generated Tailwind CSS in `public/tailwind.generated.css`,
  rebuilt by `scripts/build-tailwind.sh` before dev and checks.

## Project Structure

```
src/
  main.rs          — App entry point and root component
  types.rs         — ThreadItem enum (matches Codex protocol v2)
  state.rs         — Session loading, turn grouping, record parsing
  render/
    mod.rs         — ThreadItem dispatcher
    message.rs     — User/agent message renderers + markdown
    reasoning.rs   — Thinking/plan blocks
    tool.rs        — Tool call/output renderers
    lifecycle.rs   — Lifecycle event renderers
  components/
    mod.rs         — Component exports
    composer.rs    — prompt input, model selector, context usage
    shell.rs       — AppShell layout and TurnView
    sidebar.rs     — Conversation list sidebar
```

## ThreadItem Variants (18)

| Variant | Component | Status |
|---|---|---|
| UserMessage | `UserMessageView` | ✅ |
| AgentMessage | `AgentMessageView` | ✅ |
| Reasoning | `ReasoningView` | ✅ |
| Plan | `PlanView` | ✅ |
| CommandExecution | `CommandExecView` | ✅ |
| FileChange | `FileChangeView` | ✅ |
| McpToolCall | `McpToolCallView` | ✅ |
| DynamicToolCall | `DynamicToolCallView` | ✅ |
| WebSearch | `WebSearchView` | ✅ |
| Sleep | `SleepView` | ✅ |
| ImageView | `ImageView` | ✅ |
| ImageGeneration | `ImageGenerationView` | ✅ |
| CollabAgentToolCall | `CollabAgentView` | ✅ |
| SubAgentActivity | `SubAgentActivityView` | ✅ |
| ContextCompaction | `ContextCompactionView` | ✅ |
| EnteredReviewMode | `ReviewModeView` | ✅ |
| ExitedReviewMode | `ReviewModeView` | ✅ |
| Raw | `RawFallbackView` | ✅ |

## Running

### Web dev

```sh
scripts/dev.sh
```

`scripts/dev.sh` starts the web Dioxus dev server on
`http://127.0.0.1:10000/`, ensures a local Codex app-server is healthy on
`ws://127.0.0.1:4500`, and keeps the app-server and UI process alive for the dev
session. If the UI process crashes, the launcher logs the crash on stdout,
restarts it with backoff, and keeps retrying by default so a failed Rust build
does not end the dev session. Set `CODEX_FAST_UI_WATCHDOG_MAX_FAST_RESTARTS` to
a positive number to restore a circuit breaker.
The launcher is singleton-guarded with `.tmp/dev.lock`; starting it twice exits
quickly instead of letting two Dioxus launchers fight over `dx serve` and the
local app-server.

### Blitz dev

```sh
scripts/dev.sh blitz
```

Blitz opens a native window at `1280x800`. Treat it as the secondary renderer
until layout and performance match the web path.

## Verification

```sh
scripts/check.sh
scripts/install-hooks.sh
cargo test perf_report_many_metrics -- --nocapture
```

`scripts/check.sh` runs the dev-launcher stability test, Rust formatting
checks, clippy, unit tests, and the native smoke check. Browser layout
regressions should be reproduced as Rust unit tests around renderer state and
protocol mapping first; browser coverage now lives in the chromiumoxide Rust
suite. The pre-commit hook installed by `scripts/install-hooks.sh` runs the
same command.

Run browser E2E through `xtask`:

```sh
cargo xtask e2e
cargo xtask e2e e2e_live_partial_before_final -- --nocapture
cargo xtask e2e --build-only
cargo xtask e2e --no-build
```

`cargo xtask e2e` builds the Dioxus bundle once, then runs the Chromiumoxide
Rust E2E suite. Logs stay under
`target/dx-test/chromiumoxide-live-submit/logs/`, and the optional filter before
`--` selects a single test case.

### Visual baselines

Visual E2E writes a flat 11 × 3 matrix to `screenshots/`: desktop (1440×900),
tablet (834×1112), and mobile (390×844). Regenerate candidates with:

```sh
cargo xtask e2e e2e_visual_baselines --no-build
scripts/check-visual-snapshots.sh
```

For a changed candidate, run `scripts/visual-diff.py BASELINE CANDIDATE --out
screenshots/<case>` first. Its deterministic report distinguishes identical,
likely color-only, and geometry/content changes; inspect the image only when
the report requires it. Delete temporary `-diff` and `-mask` files before
staging them unless they are intentional documentation.

| Scenario | Desktop | Tablet | Mobile |
|---|---|---|---|
| Composer + sidebar | <img src="screenshots/composer-sidebar-desktop.png" width="240" alt="Composer and sidebar desktop"> | <img src="screenshots/composer-sidebar-tablet.png" width="180" alt="Composer and sidebar tablet"> | <img src="screenshots/composer-sidebar-mobile.png" width="120" alt="Composer and sidebar mobile"> |
| Attachments | <img src="screenshots/attachments-desktop.png" width="240" alt="Attachments desktop"> | <img src="screenshots/attachments-tablet.png" width="180" alt="Attachments tablet"> | <img src="screenshots/attachments-mobile.png" width="120" alt="Attachments mobile"> |
| Existing thread | <img src="screenshots/existing-thread-desktop.png" width="240" alt="Existing thread desktop"> | <img src="screenshots/existing-thread-tablet.png" width="180" alt="Existing thread tablet"> | <img src="screenshots/existing-thread-mobile.png" width="120" alt="Existing thread mobile"> |
| New chat | <img src="screenshots/new-chat-desktop.png" width="240" alt="New chat desktop"> | <img src="screenshots/new-chat-tablet.png" width="180" alt="New chat tablet"> | <img src="screenshots/new-chat-mobile.png" width="120" alt="New chat mobile"> |
| Thread autoscroll | <img src="screenshots/thread-autoscroll-desktop.png" width="240" alt="Thread autoscroll desktop"> | <img src="screenshots/thread-autoscroll-tablet.png" width="180" alt="Thread autoscroll tablet"> | <img src="screenshots/thread-autoscroll-mobile.png" width="120" alt="Thread autoscroll mobile"> |
| Switch while generating | <img src="screenshots/switch-during-generation-desktop.png" width="240" alt="Switch while generating desktop"> | <img src="screenshots/switch-during-generation-tablet.png" width="180" alt="Switch while generating tablet"> | <img src="screenshots/switch-during-generation-mobile.png" width="120" alt="Switch while generating mobile"> |
| Partial live output | <img src="screenshots/live-partial-desktop.png" width="240" alt="Partial live output desktop"> | <img src="screenshots/live-partial-tablet.png" width="180" alt="Partial live output tablet"> | <img src="screenshots/live-partial-mobile.png" width="120" alt="Partial live output mobile"> |
| Terminal autoscroll | <img src="screenshots/terminal-autoscroll-desktop.png" width="240" alt="Terminal autoscroll desktop"> | <img src="screenshots/terminal-autoscroll-tablet.png" width="180" alt="Terminal autoscroll tablet"> | <img src="screenshots/terminal-autoscroll-mobile.png" width="120" alt="Terminal autoscroll mobile"> |
| File-change preview | <img src="screenshots/file-change-preview-desktop.png" width="240" alt="File change preview desktop"> | <img src="screenshots/file-change-preview-tablet.png" width="180" alt="File change preview tablet"> | <img src="screenshots/file-change-preview-mobile.png" width="120" alt="File change preview mobile"> |
| Mobile navigation | <img src="screenshots/mobile-navigation-desktop.png" width="240" alt="Mobile navigation desktop"> | <img src="screenshots/mobile-navigation-tablet.png" width="180" alt="Mobile navigation tablet"> | <img src="screenshots/mobile-navigation-mobile.png" width="120" alt="Mobile navigation mobile"> |
| Project drag targets | <img src="screenshots/project-drag-targets-desktop.png" width="240" alt="Project drag targets desktop"> | <img src="screenshots/project-drag-targets-tablet.png" width="180" alt="Project drag targets tablet"> | <img src="screenshots/project-drag-targets-mobile.png" width="120" alt="Project drag targets mobile"> |

Browser and conversation E2E tests must not use the interactive dev port
`10000` by default. They start at `10110` for the UI and `10111` for the fake
app-server unless `CODEX_FAST_UI_TEST_PORT`, `CODEX_FAST_UI_E2E_UI_PORT`,
`CODEX_FAST_UI_E2E_APP_SERVER_PORT`, or `CODEX_FAST_UI_URL` is set. These tests
fail fast when their test port is occupied instead of killing an unrelated
listener.

`cargo test perf_report_many_metrics -- --nocapture` prints the render
baseline, including scroll-window and resize-reflow timings.

## v1: JSON transcript renderer

The app can still load a pre-exported Codex session JSON/JSONL file as a
fallback fixture when app-server is unavailable.

Session file is loaded from `codex-dioxus-ui-session.json` (or `.jsonl`) in the cwd.
Copy a Codex session file:

```sh
cp /path/to/codex/session/rollout-*.jsonl .
```

## Current live path

- `scripts/dev.sh` starts/uses `codex app-server` over local WebSocket.
- The sidebar and selected thread are loaded through Dioxus server functions:
  `thread/list`, `thread/read`, and `model/list`.
- The bottom composer sends prompts with `turn/start`; if no thread is selected
  it creates one with `thread/start` first.
- Live turn updates arrive through app-server WebSocket notifications and the
  `stream_turn_events` server-event bridge. Agent and terminal deltas render
  before `turn/completed`; `thread/read` is a fallback/error recovery path.

## Design

- Dark mode default, ChatGPT-neutral palette (#212121/#ececec)
- All border-radius ≤ 4px
- Minimal, ultra-fast, no decorative chrome
- Virtualized thread rendering (future: dioxus-primitives VirtualList)
- Aggressive browser caching with push-event invalidation (future)


## Name alternatives

- ubercodex
- codey
