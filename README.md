# Codex Fast UI

A fast, native Dioxus-based UI for Codex conversations.

## Architecture

- **Framework**: Dioxus 0.8 alpha (web + desktop targets)
- **Styling**: Tailwind CSS v4 (ChatGPT-neutral dark palette)
- **Markdown**: comrak + syntect for rendering and syntax highlighting
- **UI Primitives**: dioxus-primitives (VirtualList, Collapsible, Dialog, etc.)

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
dx serve --platform desktop
```

### Web

```sh
npm run dev
```

`npm run dev` starts one clean localhost Dioxus web server on port 8766 with
hot reload disabled to avoid stale bundle reuse. It also starts a local
Codex app-server on `ws://127.0.0.1:4500` if one is not already healthy, and
stops it on exit if the launcher started it. It first stops stale `dx serve`
processes from this repo so the browser does not keep talking to an old bundle.
Override the bind target with `CODEX_FAST_UI_ADDR` or `CODEX_FAST_UI_PORT`,
and the app-server target with `CODEX_APP_SERVER_ADDR` or
`CODEX_APP_SERVER_PORT`.

## Verification

```sh
npm run check
npm run hooks:install
```

`npm run check` runs Rust formatting checks, clippy, unit tests, and a
Playwright browser smoke test against a freshly started dev server. The
pre-commit hook installed by `npm run hooks:install` runs the same command.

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
