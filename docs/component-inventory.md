# Component inventory

~28 components organized in 4 layers. Count is by responsibility, not file.
The 18 ThreadItem variants collapse to 17 render components (EnteredReviewMode
and ExitedReviewMode share one).

## Layer 1 — Infrastructure hooks (6)

Not visual, but the core of the system. Where real complexity lives.

1. **use_thread_store** — central signal store: Vec of ThreadItem keyed by id.
   Fed by SSE, single source of truth. apply(item) replaces by id.
2. **use_thread_cache** — IndexedDB-backed cache. Hydrates store on load,
   persists on change. Aggressive cache, invalidated only by events.
3. **use_event_stream** — SSE/WS subscription. Dispatches item.started/
   updated/completed into store. Handles reconnect + thread/read reconcile.
4. **use_markdown** — shiki-worker hook. Takes Signal of raw text, returns
   Signal of highlighted HTML. Coalesces fast streams.
5. **use_approval_queue** — pending server-initiated approval requests.
   Resolves via POST back.
6. **use_thread_command** — sends thread/turn, interrupts to app-server.

## Layer 2 — App shell (5)

7. **App** — root, provides contexts (store, cache, stream, approval queue).
8. **ThreadList** — virtualized scroll over the store. Perf-critical.
   Uses leptos_virtual_scroller adapter.
9. **Composer** — input box, attachment/image handling, submit.
10. **Sidebar** — thread list, session switcher.
11. **Header** — model, status, connection indicator.

## Layer 3 — ThreadItem renderers (17)

### Messages (streaming hot path)
12. **UserMessageView** — user prompt bubble.
13. **AgentMessageView** — markdown via use_markdown. The streaming hot path.
14. **ReasoningView** — collapsible. Summary always shown, full expands.
15. **PlanView** — proposed plan text.

### Tool calls (collapsible, status-driven)
16. **CommandExecView** — command + output + exit code.
17. **FileChangeView** — per-file diff list. Wraps diff lib, iterates changes.
18. **McpToolCallView** — MCP tool name, server, JSON args.
19. **DynamicToolCallView** — namespace tool call.
20. **WebSearchView** — query + action.
21. **SleepView** — duration timer.
22. **CollabAgentToolCallView** — sub-agent spawn/fork status.
23. **SubAgentActivityView** — sub-agent activity feed.

### Media
24. **ImageViewView** — inline image display.
25. **ImageGenerationView** — generated image + revised prompt.

### Lifecycle and notices
26. **ContextCompactionView** — compaction notice.
27. **HookPromptView** — hook prompt fragments.
28. **ReviewModeView** — handles EnteredReviewMode + ExitedReviewMode
   (one component, status-driven).

## Layer 4 — Overlays and shared (4)

29. **ApprovalModal** — renders pending approval from use_approval_queue.
   POSTs decision back.
30. **StatusDot** — shared status indicator (running/ok/fail/declined).
   Reused across all tool views.
31. **CollapseToggle** — shared expand/collapse control. Reused by all
   collapsible tool views.
32. **SessionHeader** — thread/session metadata header.

## Effort distribution

Most components are thin shells (StatusDot + CollapseToggle + label). The
five that need real design effort:

- AgentMessageView (markdown + worker + streaming)
- ReasoningView (collapse + summary/content split)
- CommandExecView (output streaming + truncation)
- FileChangeView (diff lib integration)
- ApprovalModal (bidirectional flow + all approval types)

The other ~12 tool/lifecycle renderers are status-diff shells, mostly the
same pattern. Budget 1-2h each.
