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

### Web dev

```sh
scripts/dev.sh
```

`scripts/dev.sh` starts the web Dioxus dev server on
`http://127.0.0.1:8766/` and starts a local Codex app-server on
`ws://127.0.0.1:4500` if one is not already healthy.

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

`scripts/check.sh` runs Rust formatting checks, clippy, unit tests, and the
current smoke checks, including the desktop-layout smoke that verifies the
sidebar renders at desktop width. The pre-commit hook installed by
`scripts/install-hooks.sh` runs the same command.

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
