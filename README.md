# Codex Fast UI

A fast, native Dioxus-based UI for Codex conversations.

## Architecture

- **Framework**: Dioxus 0.8 alpha with Blitz native rendering for desktop
- **Styling**: Tailwind CSS v4 (ChatGPT-neutral dark palette)
- **Markdown**: comrak + syntect for rendering and syntax highlighting
- **UI Primitives**: dioxus-primitives (VirtualList, Collapsible, Dialog, etc.)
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
    shell.rs       — AppShell layout, TurnView, Composer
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

### Desktop

```sh
cargo run
```

The default native window opens at `1280x800`.

### Native dev

```sh
npm run dev
```

`npm run dev` starts the native Blitz renderer and a local Codex app-server
on `ws://127.0.0.1:4500` if one is not already healthy. It keeps both alive
and stops the app-server on exit if the launcher started it. Native dev does
not use the webview bundle or the old stale `dx serve` path.

## Verification

```sh
npm run check
npm run hooks:install
cargo test perf_report_many_metrics -- --nocapture
```

`npm run check` runs Rust formatting checks, clippy, unit tests, and a native
startup smoke test against a freshly started app, plus a browser layout smoke
that compares the current web render against the captured web DOM baseline. The
pre-commit hook installed by `npm run hooks:install` runs the same command.

`cargo test perf_report_many_metrics -- --nocapture` prints the render
baseline, including scroll-window and resize-reflow timings.

## v1: JSON transcript renderer

First version loads a pre-exported Codex session JSON file and renders it.
No live connection to Codex app-server yet.

Session file is loaded from `codex-dioxus-ui-session.json` (or `.jsonl`) in the cwd.
Copy a Codex session file:

```sh
cp ~/.codex/sessions/2026/06/30/rollout-*.jsonl .
```

## Design

- Dark mode default, ChatGPT-neutral palette (#212121/#ececec)
- All border-radius ≤ 4px
- Minimal, ultra-fast, no decorative chrome
- Virtualized thread rendering (future: dioxus-primitives VirtualList)
- Aggressive browser caching with SSE invalidation (future)
