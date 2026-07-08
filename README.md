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
- After submission the UI runs a bounded live refresh loop against
  `thread/read`, so new turns, status changes, and command output become visible
  while a response is active.
- Direct browser-side push notifications (`item/agentMessage/delta`,
  `item/commandExecution/outputDelta`, `turn/completed`, etc.) are still the next
  protocol step. They should replace the refresh loop once the WebSocket owner
  and cleanup path are implemented safely.

## Design

- Dark mode default, ChatGPT-neutral palette (#212121/#ececec)
- All border-radius ≤ 4px
- Minimal, ultra-fast, no decorative chrome
- Virtualized thread rendering (future: dioxus-primitives VirtualList)
- Aggressive browser caching with push-event invalidation (future)


## Name alternatives

- ubercodex
- codey
