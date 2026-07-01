# Codex UI 1:1 Parity: Reference Repo Analysis

## Executive Summary

Four Codex-compatible open-source web UIs were cloned and indexed with codebase-memory-mcp (CMM). This document maps each repo's rendering patterns, protocol handling, and component libraries to the visual/behavioral baseline observed in the Codex Desktop/Web UI (via extracted asar dump and screenshots).

**Top recommendation for Dioxus fast-ui:**
- **`simple-codex-client`** (Bun + React + assistant-ui) is the best single reference. It implements complete Codex app-server JSON-RPC, SSE event normalization, and uses `@assistant-ui/react-markdown` with `remarkGfm` for production-ready markdown rendering including code blocks, tables, and copy-to-clipboard headers.
- **`codex-app-server-web`** (Next.js + TypeScript) offers the most comprehensive protocol coverage (WebSocket + SSE, full schema type definitions, normalizers) and serves as the reference for JSON-RPC method compatibility layers and approval flows.
- **`pocket-codex`** (Rust + Flutter) provides direct rollout JSONL reading logic (`TranscriptItem` → `userMessage`/`agentMessage`/`commandExecution`/`reasoning`) and ANSI strip utilities that could be ported for session export/import.
- **`paseo`** is the least relevant; it's a generic multi-provider agent framework with Codex as one provider. Its React Native message component (3200+ lines) is platform-specific and overengineered for a web-first Dioxus target.

## Feature Table

| Feature | simple-codex-client | codex-app-server-web | pocket-codex | paseo |
|---------|-------------------|---------------------|--------------|-------|
| **Protocol** | JSON-RPC + SSE | WebSocket + SSE | JSON-RPC (stdio/ws) | Generic provider (Codex optional) |
| **Message types** | `text`, `tool`, `reasoning`, `image` | `message`, `tool`, `reasoning`, `system` | `message`, `function_call`+`output`, `reasoning` | `toolCall`, `plan`, `image`, `text` |
| **Markdown** | `@assistant-ui/react-markdown` + `remarkGfm` | Custom renderer in `ChatPanel.tsx` | Plain text (no MD in Flutter UI) | Custom markdown-it renderer |
| **Code blocks** | Syntax highlighting, copy button, header (language) | No public renderer | No (plain text) | HighlightedCodeBlock component (TS) |
| **Tool calls** | Collapsible, expandable, badge style | ToolRequestUserInput modal | Collapsible commands in rollout view | ExpandableBadge with shimmer loading |
| **Diff/patch** | Not visible in snippets | `loadGitDiff`, `formatCodeValue` | Not visible | Not visible |
| **SSE streaming** | `parseCodexSseChunk` (buffer reassembly) | Native browser SSE + WebSocket normalizer | No (JSON-RPC only) | React Native streaming hooks |
| **User bubble** | Right-aligned, ChatGPT-style (via assistant-ui) | `stripIdeContextBlock`, custom | Right-aligned in Flutter | `UserMessage` component (React Native) |
| **Sidebar** | Remote thread list adapter | `Sidebar.tsx` (thread filtering, search) | Flutter sidebar (project/thread lists) | Multi-provider tab layout |
| **Approval flow** | `web-approval-handlers.ts`, `ApprovalEventSink` | `ApprovalService`, `ApprovalRequestState` | Not present (client-side only) | Not generic Codex approval |

## Exact Reference Locations

### simple-codex-client (Markdown & Tool Rendering)

**Markdown renderer (most important):**
```
~/stuff/simple-codex-client/components/assistant-ui/markdown-text.tsx
```
- Uses `@assistant-ui/react-markdown` with `remarkGfm` plugin
- Headers: `h1` (base), `h2` (sm), `h3` (sm), `h4-h6` (sm) — see lines 75-128
- Code blocks: pre + code, inline code has border/background, `CodeHeader` component (language + copy icon) — lines 177-228
- Tables: `border-separate border-spacing-0`, th has `bg-muted`, td has `border-s border-b` — lines 183-194
- Lists: `ms-4 list-disc` / `list-decimal`, `marker:text-muted-foreground`, `[&>li]:mt-1` — lines 147-156
- Blockquotes: `border-muted-foreground/30 border-s-2 ps-3 text-muted-foreground italic` — lines 147-155
- Copy button: `TooltipIconButton` with `CheckIcon`/`CopyIcon` state — lines 35-67

**SSE parsing (for streaming):**
```
~/stuff/simple-codex-client/frontend/codex-sse-parser.ts
```
- `parseCodexSseChunk(buffer, chunk)`: splits on `\n\n`, extracts `data:` lines, returns `CodexUiEvent[]` — full file (36 lines)

**Approval handling:**
```
~/stuff/simple-codex-client/codex/approval-events.ts
~/stuff/simple-codex-client/codex/web-approval-handlers.ts
```
- `createApprovalRequestedEvent`, `createResolvedEvent`, `ApprovalRequestedEvent` type definitions

### codex-app-server-web (Protocol & Types)

**ChatEntry / RuntimeState types:**
```
~/stuff/codex-app-server-web/src/lib/codex-runtime/types.ts
```
- `ChatEntry`: `{id, kind, role, content, attachments, createdAt, isStreaming, isCollapsible}` (line 269)
- `ChatEntryKind`: `'message' | 'tool' | 'reasoning' | 'system'` (line 219)
- `ChatEntryRole`: `'user' | 'assistant' | 'commentary' | 'system'` (line 220)
- `RuntimeSnapshot`: includes `chatEntries: ChatEntry[]`, `activeApprovalRequest` (full file 365 lines)

**Protocol compatibility layer:**
```
~/stuff/codex-app-server-web/src/lib/codex-ui-runtime.ts
```
- `requestCompat` with fallbacks, `REQUEST_COMPATIBILITY_MAP`, `updateCapability` — lines 111-143
- `threadService`, `turnService`, `approvalService`, `terminalService`, `fileService` — full file (670 lines)

**Markdown renderer reference:**
```
~/stuff/codex-app-server-web/src/components/codex/panels/ChatPanel.tsx
```
- `loadMarkdownRenderer` (dynamic import of markdown-it + plugins) — line 62
- `shouldRenderChatEntry` (filters hidden entries) — line 256
- `ThreadHeader` (render turn header with status, title) — line 276

**Approval modal:**
```
~/stuff/codex-app-server-web/src/components/codex/approval-details.ts
```
- `ApprovalRequestState` mapping, question rendering, confirm/deny buttons

### pocket-codex (Rollout Parsing & ANSI)

**Rollout → TranscriptItem mapping:**
```
~/stuff/pocket-codex/crates/pocket-codex-codex/src/rollout.rs
```
- `read_transcript(path)` returns `Vec<TranscriptItem>` — line 333
- `TranscriptItem`: `{id, item_type, title, text}` — item_type = `userMessage` / `agentMessage` / `commandExecution` / `reasoning`
- `message_text` extracts `content[].text` from structured or plain content — line 603
- `command_title` extracts shell command or tool name — line 831
- `strip_ansi` removes CSI/OSC sequences (regex-free, char-wise) — line 843
- Full file: 909 lines, heavily tested

**JSON-RPC protocol wrapper:**
```
~/stuff/pocket-codex/crates/pocket-codex-codex/src/protocol.rs
```
- `Message` enum: `Request` / `Response` / `ErrorResponse` / `Notification`
- `RequestId`: String or Number (Codex uses UUID strings)
- `params` and `result` use `serde_json::Value` (schema-free until official types stabilize)

### paseo (Message Components - Use with Caution)

**React Native message component (3200+ lines, platform-specific):**
```
~/stuff/paseo/packages/app/src/components/message.tsx
```
- `UserMessage`: right-aligned, bubble with `borderRadius: 2xl` + `borderTopRightRadius: sm`, `backgroundColor: surface3` — lines 304-400
- `ToolCall` / `ExpandableBadge`: shimmer loading, hover states, inline detail rendering — lines 2850-3205
- **Not recommended for direct porting** — React Native, heavily animated, unistyles theme system

## What to Port to Dioxus Fast-UI

### 1. Markdown Rendering (Priority 1)
- **Source:** `simple-codex-client/components/assistant-ui/markdown-text.tsx`
- **Port direction:** Extract Tailwind class strings and semantic styling
- **Key patterns:**
  - Headers: `font-semibold`, no `border-bottom`, increasing size (base → sm)
  - Code blocks: `overflow-x-auto rounded-b-lg border border-border/50 bg-muted/30 p-3 text-xs leading-relaxed`
  - Inline code: `rounded-md border border-border/50 bg-muted/50 px-1.5 py-0.5 font-mono text-[0.85em]`
  - Code header: `mt-2.5 flex justify-between rounded-t-lg border border-border/50 border-b-0 bg-muted/50 px-3 py-1.5 text-xs`
  - Tables: `border-separate border-spacing-0`, `border-s border-b`, `bg-muted` for th
  - Lists: `ms-4 list-disc` / `list-decimal`, `marker:text-muted-foreground`, `[&>li]:mt-1`
  - Blockquotes: `border-muted-foreground/30 border-s-2 ps-3 text-muted-foreground italic`
- **Dioxus equivalent:** Use `comrak` (already in fast-ui) and port the Tailwind class patterns into `public/tailwind.css` markdown layer

### 2. ChatEntry Schema (Priority 1)
- **Source:** `codex-app-server-web/src/lib/codex-runtime/types.ts`
- **Port direction:** Adopt `ChatEntry` / `ChatEntryKind` / `ChatEntryRole` as fast-ui canonical types
- **Mapping:**
  - `ChatEntryKind::message` → `UserMessageView` / `AgentMessageView`
  - `ChatEntryKind::tool` → new `ToolCallView` (collapsible, badge style)
  - `ChatEntryKind::reasoning` → new `ReasoningView` (collapsible, muted text)
  - `ChatEntryKind::system` → hide or render as muted system message

### 3. SSE Streaming Buffer Reassembly (Priority 2)
- **Source:** `simple-codex-client/frontend/codex-sse-parser.ts`
- **Port direction:** Port `parseCodexSseChunk` to Rust for Dioxus fullstack server proxy
- **Logic:**
  - Concatenate `buffer + chunk`, split on `\n\n`
  - Extract `data:` lines, trim `data: ` prefix, JSON-parse to `CodexUiEvent`
  - Return `(nextBuffer, events)`

### 4. Tool Call Rendering (Priority 2)
- **Source:** `simple-codex-client` (tool-group) + `codex-app-server-web` (approval modals)
- **Port direction:** Create Dioxus `ToolCallView` component
- **Key patterns:**
  - Badge-style header: tool name + status icon + chevron (expand/collapse)
  - Collapsible detail panel (scrollable, max-height 400px)
  - Error state: red tint, error text visible
  - Loading state: shimmer or spinner

### 5. ANSI Strip Utilities (Priority 3)
- **Source:** `pocket-codex/crates/pocket-codex-codex/src/rollout.rs` (line 843)
- **Port direction:** Port `strip_ansi` to Rust for terminal output display
- **Logic:** Char-wise escape sequence detection (CSI `ESC [ … final-byte`, OSC `ESC ] … BEL/ST`), strip all ANSI codes

### 6. Approval Flow UI (Priority 3)
- **Source:** `codex-app-server-web/src/components/codex/approval-details.ts`
- **Port direction:** Port `ApprovalRequestState` mapping and modal layout
- **Key patterns:**
  - Modal with title, badge, detail text, confirm/deny buttons
  - Questions rendering with text inputs or select options
  - Auth fields handling

## Rendering Patterns Observed in Codex Desktop/Web (extracted/)

From the extracted asar dump (`~/stuff/codex-app-server-web/extracted/`):

- **Compact vertical rhythm:** `py-0.5` between turns, `py-1` between messages
- **Tool blocks:** indented with yellow indicator (remove per user request), human-readable tool name (e.g., "Ran" for `exec_command`), collapsible output
- **Thinking blocks:** collapsible, muted color, summary only
- **Code blocks:** syntax highlighting, copy button, language header, horizontal scrollbar only
- **Tables:** horizontal borders only (inside), no vertical borders
- **Lists:** bullet/disc for unordered, decimal for ordered, proper indentation
- **User bubble:** right-aligned, rounded-md, panel-soft background, 14px base font
- **Agent message:** left-aligned, max-w-3xl, 14px base font, markdown rendered

## Visual Gaps from Screenshots (codex-web vs fast-ui)

Based on the screenshots provided:
- **Headers too small:** fast-ui h1=1.125rem → should be 1.25rem+ (reference uses base→sm progression)
- **Missing horizontal lines under headers:** per user comment, these should be removed (contradicts earlier request)
- **User bubble spacing:** fast-ui has tight spacing → should increase `pb` to separate from following agent content
- **Missing tool call indicators:** yellow badge, collapsible state, copy button for code blocks
- **Missing thinking/reasoning blocks:** collapsible summary view
- **Markdown issues:**
  - Bullets missing or incorrect
  - Inline code styling weak
  - Table borders wrong (should be horizontal only)
  - Code block scrollbars ugly

## Recommended Action Plan

1. **Adopt ChatEntry schema from codex-app-server-web** as fast-ui canonical
2. **Port markdown Tailwind patterns from simple-codex-client** into `public/tailwind.css`
3. **Implement ToolCallView** (collapsible badge with detail panel) referencing simple-codex-client's tool-group component
4. **Implement ReasoningView** (collapsible muted summary) referencing codex-app-server-web's ChatPanel `ThreadHeader`
5. **Port SSE buffer reassembly** from simple-codex-client to Rust for streaming
6. **Port ANSI strip** from pocket-codex for terminal output
7. **Update spacing:** user bubble `pb-3`, turns `py-0.5`, overall tighter vertical rhythm
8. **Screenshot comparison:** use `0045-compare-threads.sh` for iterative verification

## Repos Indexed

All four repos are indexed with CMM and available for further queries:
- `var-home-shirk3y-stuff-codex-app-server-web` (10260 nodes, 14592 edges)
- `var-home-shirk3y-stuff-simple-codex-client` (1723 nodes, 3258 edges)
- `var-home-shirk3y-stuff-pocket-codex` (4650 nodes, 14728 edges)
- `var-home-shirk3y-stuff-paseo` (33362 nodes, 114719 edges)

## Visual Gaps from Screenshots (codex-web vs fast-ui)

Based on `~/Pictures/Screenshots/Screenshot_20260701_125620.png` (codex-web) vs `Screenshot_20260701_125649.png` (fast-ui):

1. **Tool call yellow indicator visible** — reference shows no yellow badge before tool output; should be removed
2. **Tool blocks over-indented** — reference has subtle indentation, fast-ui has too much
3. **Empty "Thinking" blocks visible** — reference hides empty reasoning or shows summary only
4. **Code blocks have ugly scrollbars** — reference has clean horizontal-only scrollbars, fast-ui shows full chrome
5. **Tables have wrong borders** — reference shows horizontal borders only (inside table), fast-ui has both horizontal and vertical
6. **Bullet lists missing bullets** — reference shows proper disc markers with correct indentation, fast-ui bullets are missing or broken
7. **Inline code styling weak** — reference has clear background/border on inline code, fast-ui styling is barely visible
8. **Headers too small** — reference has larger h1/h2/h3 (approximately 1.25rem, 1.125rem, 1rem)
9. **User bubble spacing insufficient** — reference has more breathing room between user bubble and following agent content
10. **Visible system labels** — "event", "developer", "response_item" labels appear in fast-ui and should be hidden
11. **Code block copy button missing** — reference has copy icon in code header, fast-ui has none
12. **Tool name display** — reference shows human-readable tool name (e.g., "apply_patch" → "Ran apply_patch"), fast-ui shows raw tool name

## Critical Fixes (Ordered by Impact)

### High Priority
1. **Remove yellow indicator from tool blocks** — delete the yellow badge before tool output
2. **Fix table borders** — horizontal-only, remove `border-r` from `td`, keep `border-b`
3. **Fix bullet lists** — ensure `list-style: disc`, proper `ms-4` indentation, markers visible
4. **Add copy button to code blocks** — header with language label + copy icon (CheckIcon/CopyIcon state)
5. **Hide empty Thinking blocks** — filter out reasoning items with no summary or empty content

### Medium Priority
6. **Reduce tool block indentation** — align closer to reference (likely reduce left padding)
7. **Fix inline code styling** — add `rounded-md border border-border/50 bg-muted/50 px-1.5 py-0.5`
8. **Increase user bubble bottom padding** — add `pb-3` to separate from agent content
9. **Increase header font sizes** — h1→1.25rem, h2→1.125rem, h3→1rem (no border-bottom)
10. **Hide system labels** — filter out entries with role="system" or type="event"

### Low Priority
11. **Clean up code block scrollbars** — use `scrollbar-hide` utility or custom CSS
12. **Humanize tool names** — map raw tool names to display names (e.g., "exec_command" → "Ran shell command")
