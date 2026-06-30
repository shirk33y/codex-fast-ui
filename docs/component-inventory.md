# Component inventory

Estimated scope: about 34 responsibilities. The visual component count is not
the scary part; most renderers are thin status shells around `ThreadItem`
variants. The hard parts are streaming state, cache correctness, variable
height virtualization, approvals, and mobile input/scroll behavior.

## Layer 1 - State modules / hooks (6)

1. `use_thread_store` - central Dioxus signal store keyed by item id.
2. `use_thread_cache` - IndexedDB hydrate/persist/reconcile.
3. `use_event_stream` - Dioxus stream subscription, reconnect, replay.
4. `use_thread_command` - prompt submit, interrupt, retry, thread read.
5. `use_approval_queue` - permission/user-input requests and responses.
6. `use_markdown` - markdown render pipeline; worker-backed if needed.

Keep complex logic here. Views should read signals and emit events, React-hook
style, without running protocol logic inline.

## Layer 2 - App shell (6)

7. `App` - root providers and route shell.
8. `MainLayout` - sidebar + thread + composer responsive layout.
9. `Sidebar` - sessions, search/filter later.
10. `Header` - model/session/status controls.
11. `ThreadList` - official Dioxus `VirtualList` adapter.
12. `Composer` - prompt input, submit, attachments later.

## Layer 3 - ThreadItem renderers (17)

Messages:

13. `UserMessageView` - user prompt.
14. `AgentMessageView` - streaming markdown hot path.
15. `ReasoningView` - collapsible summary/content.
16. `PlanView` - plan text/status.

Tool calls:

17. `CommandExecView` - command, stdout/stderr, exit code, status.
18. `FileChangeView` - diff library wrapper.
19. `McpToolCallView` - MCP tool name, server, args/result.
20. `DynamicToolCallView` - namespace tool call.
21. `WebSearchView` - query/action/result summary.
22. `SleepView` - duration/timer status.
23. `CollabAgentToolCallView` - sub-agent spawn/fork status.
24. `SubAgentActivityView` - sub-agent activity feed.

Media:

25. `ImageViewView` - inline image display.
26. `ImageGenerationView` - generated image + prompt metadata.

Lifecycle and notices:

27. `ContextCompactionView` - compaction notice.
28. `HookPromptView` - hook prompt fragments.
29. `ReviewModeView` - entered/exited review mode.

## Layer 4 - Shared primitives / overlays (5)

30. `ApprovalDialog` - wraps Dioxus Dialog primitive.
31. `StatusDot` - running/ok/fail/declined/pending.
32. `CollapseToggle` - wraps Collapsible trigger.
33. `ToolHeader` - shared title/status/actions row for tool renderers.
34. `CodeBlock` - shared code block chrome around markdown/diff output.

## Dioxus primitive mapping

| Need | Dioxus primitive |
|---|---|
| Long thread rendering | `VirtualList` |
| Tool collapse | `Collapsible` |
| Approval modal | `Dialog` / `AlertDialog` |
| Thread viewport | `ScrollArea` |
| Composer tooltip/actions | `Tooltip`, `Toolbar` |
| Status/progress | `Progress`, `Toast` |
| Mode tabs later | `Tabs` |
| Options menus later | `DropdownMenu`, `Popover` |

## High-effort components

- `ThreadList`: variable-height virtualization and scroll anchoring.
- `AgentMessageView`: streaming markdown, code blocks, worker handoff.
- `CommandExecView`: live output, truncation, copy/open affordances.
- `FileChangeView`: diff renderer integration.
- `ApprovalDialog`: request-id routing and multiple approval types.
- `Composer`: mobile keyboard, multiline sizing, submit ergonomics.

## Low-effort renderers

Most tool/lifecycle renderers are the same pattern:

- shared `ToolHeader`
- status indicator
- optional collapse body
- structured metadata
- markdown/diff/code output delegated to library components

Once `CommandExecView` and `FileChangeView` set the pattern, the remaining
tool renderers should be 1-2 hours each.
