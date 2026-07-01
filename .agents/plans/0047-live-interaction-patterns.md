# Live Interaction Patterns: Tool Calling, Terminal, Scrolling, Diff Streaming

## Sources Analyzed (5 repos)

1. **opencode** (`~/stuff/opencode`) — 58942 nodes indexed. Best reference for auto-scroll hooks, Knight Rider spinner, terminal panel, tool output collapse.
2. **codex-app-server-web** (`~/stuff/codex-app-server-web`) — 10260 nodes. Protocol types, terminal output sanitization, approval modals.
3. **simple-codex-client** (`~/stuff/simple-codex-client`) — 1723 nodes. Run status derivation, scroll anchor restoration, SSE parsing.
4. **pocket-codex** (`~/stuff/pocket-codex`) — 4650 nodes. Rollout parsing, ANSI strip.
5. **paseo** (`~/stuff/paseo`) — 33362 nodes. Not relevant for this extraction (React Native platform-specific).

## Core Live Interaction Requirements (from user)

1. **Tool calling:** Live status line "Running: bash -c ..." → "Ran: bash -c ..." (or similar for tools, MCP, etc.)
2. **Live terminal output:** Grow to max 10 rows, auto-scroll to bottom, collapse after command is done
3. **Thinking status line:** "Thinking" → "Thought for 4.2s" (same pattern for tools, MCP, etc.)
4. **Moving glow effect on text as spinner:** Knight Rider scanner animation
5. **Streaming colored diff:** When file is updated, streaming terminal-like diff with color
6. **Thread scroll behavior:**
   - Auto-scroll to bottom when thread opens
   - Continue scrolling when agent is running
   - After sending prompt, scroll so user prompt bubble is on top of view (leave room for generated content)
   - When user scrolls manually, disable auto-scroll
   - Show "scroll to bottom" button above prompt box when auto-scroll is disabled
   - User clicking "scroll to bottom" resumes auto-scroll

## Best Single Solution (extracted from all repos)

### 1. Auto-Scroll Hook (opencode — `createAutoScroll`)

**Location:** `~/stuff/opencode/packages/ui/src/hooks/create-auto-scroll.tsx` (238 lines, production-grade)

**Why it's best:**
- Handles scroll/don't-scroll state with `userScrolled` flag
- Distinguishes between user scroll and programmatic scroll via `markAuto`/`isAuto` (time-based guard, 1500ms window)
- Ignores scroll events in nested scrollable regions (`[data-scrollable]`) — critical for tool outputs, code blocks
- Uses `overflowAnchor: none` when auto-scrolling, `overflowAnchor: auto` when user scrolls
- `ResizeObserver` + `MutationObserver` to catch layout changes and re-lock bottom
- `working()` callback to determine when agent is running (external signal)
- `onUserInteracted()` callback when user scrolls up
- Returns `pause()`, `resume()`, `scrollToBottom()`, `forceScrollToBottom()`, `userScrolled()`

**Porting to Dioxus:**
- Convert SolidJS store → Dioxus signal (`use_signal`)
- Convert `createEventListener` → `window.add_event_listener` / `element.on()`
- Convert `ResizeObserver`/`MutationObserver` → use `web_sys::ResizeObserver`/`MutationObserver` via `wasm-bindgen`
- Keep `markAuto`/`isAuto` logic (time-based guard) to distinguish user vs programmatic scroll
- Keep nested scrollable region check (`data-scrollable` attribute)

**Key API:**
```rust
use_auto_scroll(working: Signal<bool>) -> AutoScrollHandle {
    AutoScrollHandle {
        scroll_ref: (el: ElementRef) -> ...,
        content_ref: (el: ElementRef) -> ...,
        pause: () -> ...,
        resume: () -> ...,
        scroll_to_bottom: () -> ...,
        force_scroll_to_bottom: () -> ...,
        user_scrolled: () -> bool,
    }
}
```

### 2. Terminal Output Collapse (opencode — `collapseToolOutput`)

**Location:** `~/stuff/opencode/packages/tui/src/util/collapse-tool-output.ts` (20 lines)

**Behavior:**
- Truncates output to `maxLines` AND `maxChars` (whichever hits first)
- Returns `{output, overflow: boolean}` for "Show more" affordance
- Adds ellipsis (`…`) at truncation point

**Porting to Dioxus:**
- Direct port, pure Rust function
- Use in terminal component: if `overflow`, show "Show more" expander
- After command completes, collapse to preview (max 10 lines)

**Signature:**
```rust
fn collapse_tool_output(output: String, max_lines: usize, max_chars: usize) -> (String, bool)
```

### 3. Knight Rider Spinner (opencode — `createFrames` + `createColors`)

**Location:** `~/stuff/opencode/packages/tui/src/ui/spinner.ts` (369 lines)

**Why it's best:**
- Generates frame strings for scanner animation with color gradient
- `deriveTrailColors(brightColor, steps)` creates alpha-based falloff trail
- `createColors({color, trailSteps, inactiveFactor})` returns frame-by-frame color generator
- Supports bidirectional scan (forward → hold → backward → hold)
- Configurable hold frames at start/end
- Background-independent via alpha dimming

**Porting to Dioxus:**
- Use JS generation or port to Rust
- For Dioxus, easiest path: generate frame strings in build script or at runtime via JS
- Animate by cycling through frames every ~50ms
- Apply colors via CSS text-shadow or span wrapping per character

**Key API:**
```rust
// Build-time or runtime generation
fn create_knight_rider_frames(width: usize, color: &str, steps: usize) -> Vec<String>

// Runtime: cycle frames with useEffect/dioxus_hooks
use_knight_rider_spinner() -> (current_frame: String, is_active: bool)
```

### 4. Run Status Derivation (simple-codex-client — `deriveRunStatus`)

**Location:** `~/stuff/simple-codex-client/frontend/derive-run-status.ts` (224 lines)

**Why it's best:**
- Maps `CodexTurnState` → `RunStatusViewModel` with dynamic labels
- Detects `running` → `tool-running` → `waiting-approval` → `completed` → `failed` → `interrupted`
- Extracts running tool description: `getToolDescription` (first line of command args or tool name)
- Extracts running plan step: `getRunningPlanStep` (finds `[>]` marker in plan text)
- Returns `kind`, `label`, `description`, `severity`, `active` for UI rendering

**Porting to Dioxus:**
- Port state machine logic to Rust
- Map fast-ui's `Item` enum to `RunStatusKind`
- Extract tool command from tool calls (first line of `arguments.command`)

**Status labels (per user spec):**
- Tool running: `format!("Running: {}", tool_command)` → `format!("Ran: {}", tool_command)` when done
- Thinking: `"Thinking"` → `format!("Thought for {}s", elapsed_secs)` when done
- MCP/tools: similar pattern with tool name

**Signature:**
```rust
#[derive(Debug, Clone, PartialEq)]
enum RunStatusKind {
    Running,
    ToolRunning,
    Thinking,
    WaitingApproval,
    DiffReady,
    Finalizing,
    Completed,
    Failed,
    Interrupted,
}

#[derive(Debug, Clone)]
struct RunStatusViewModel {
    kind: RunStatusKind,
    label: String,
    description: Option<String>,
    severity: Severity,
    active: bool,
}

fn derive_run_status(turn_state: &TurnState, elapsed_ms: u64) -> RunStatusViewModel
```

### 5. Scroll Anchor Restoration (simple-codex-client — `restoreThreadHistoryScrollAnchor`)

**Location:** `~/stuff/simple-codex-client/components/assistant-ui/thread-history-scroll-anchor.ts` (186 lines)

**Why it's best:**
- Captures scroll position before content prepend (e.g., history loading above)
- Restores anchor message position after prepend via `ResizeObserver` + `MutationObserver`
- Uses `scrollBehavior: "auto"` during restoration, restores original after
- Times out after 5 seconds (`MAX_KEEPER_DURATION_MS`)
- Requires 3 stable frames (`REQUIRED_STABLE_FRAMES`) with quiet period (`QUIET_PERIOD_MS`)

**Porting to Dioxus:**
- Convert to `use_scroll_anchor` hook
- Use `web_sys::ResizeObserver`/`MutationObserver`
- Capture anchor message ID and `relativeTop` before prepend
- After prepend, monitor layout changes and adjust `scrollTop` to keep anchor in place

**Key API:**
```rust
use_scroll_anchor(viewport: ElementRef, message_group: ElementRef) -> ScrollAnchorHandle {
    ScrollAnchorHandle {
        capture_before_prepend: () -> ...,
        restore_after_prepend: () -> ...,
        cleanup: () -> ...,
    }
}
```

### 6. Terminal Output Sanitization (codex-app-server-web — `sanitizeTerminalOutput` + pocket-codex — `stripAnsi`)

**Locations:**
- `~/stuff/codex-app-server-web/src/lib/codex-runtime/terminal-output.ts` (simple regex-based)
- `~/stuff/pocket-codex/crates/pocket-codex-codex/src/rollout.rs` (char-wise, regex-free, line 843)

**Why pocket-codex's `stripAnsi` is better:**
- Char-wise parsing, no regex dependency
- Handles CSI (`ESC [ … final-byte`) and OSC (`ESC ] … BEL/ST`) sequences
- Works on invalid UTF-8 gracefully
- Pure Rust, no JS interop

**Porting to Dioxus:**
- Direct port of `stripAnsi` function
- Use in terminal component before rendering output

**Signature:**
```rust
fn strip_ansi(input: &str) -> String
```

### 7. Streaming Colored Diff (opencode — `DiffViewerFileTree` + `resolveFileDiff`)

**Locations:**
- `~/stuff/opencode/packages/session-ui/src/components/session-diff.ts` (`resolveFileDiff`)
- `~/stuff/opencode/packages/tui/src/feature-plugins/system/diff-viewer-file-tree.tsx`

**Why it's best:**
- Diff rendering with line-by-line color (additions green, deletions red)
- File tree navigation for multi-file diffs
- Streaming updates via `update` callback

**Porting to Dioxus:**
- Use `similar` crate or `diff` crate for diffing
- Render lines with color classes (`bg-green-500/10 text-green-600`, `bg-red-500/10 text-red-600`)
- For streaming, diff in chunks or use incremental diff if available

**Signature:**
```rust
fn render_colored_diff(old_content: &str, new_content: &str) -> Vec<DiffLine> {
    // Use similar crate or similar
}

struct DiffLine {
    kind: DiffKind, // Add, Remove, Context
    line_number_old: Option<usize>,
    line_number_new: Option<usize>,
    content: String,
}
```

## Edge Cases from Unit Tests

### Terminal Output Tests (codex-app-server-web)

**File:** `tests/unit/terminal-output.test.ts`

**Cases:**
- Removes ANSI escape sequences and control characters (`\u001b[?25l`, `\r\n`, `\0007`)
- Preserves readable text: `$ ls\nfolder  file.txt`

**Additional edge cases (from pocket-codex `stripAnsi` tests):**
- OSC sequences terminated by BEL (`\u0007`) or ST (`ESC \`)
- CSI sequences with multiple parameters
- Invalid UTF-8 in output
- Empty input
- Mixed ANSI and plain text

### Scroll Tests (simple-codex-client)

**File:** `components/assistant-ui/thread-history-scroll-anchor.test.ts`

**Cases:**
- Scroll anchor captured correctly when message is in viewport
- Scroll anchor restored correctly after prepend
- Layout changes handled via ResizeObserver
- MutationObserver detects text/content changes
- Timeout after 5 seconds
- Quiet period detection (3 stable frames, 100ms quiet)

### Run Status Tests (simple-codex-client)

**File:** `frontend/derive-run-status.test.ts`

**Cases:**
- `running` → `tool-running` when tool starts
- `tool-running` → `waiting-approval` when approval required
- `waiting-approval` → `tool-running` when approved
- `tool-running` → `completed` when done
- `failed` shows error message
- `interrupted` shows muted status
- `planning` shows current plan step (`[>]` marker)

### SSE Parser Tests (simple-codex-client)

**File:** `frontend/codex-sse-parser.test.ts`

**Cases:**
- Split on `\n\n` correctly
- Extract `data:` lines and trim `data: ` prefix
- Handle partial chunks (buffer carryover)
- Handle multiple events in one chunk
- Handle empty lines

## Implementation Plan for Dioxus Fast-UI

### Phase 1: Core Hooks (Priority 1)

1. **Port `createAutoScroll` to Dioxus**
   - Signal-based `userScrolled` flag
   - `markAuto`/`isAuto` time-based guard (1500ms)
   - `ResizeObserver` + `MutationObserver` via `wasm-bindgen`
   - Nested scrollable region check (`data-scrollable`)
   - `overflowAnchor` toggle

2. **Port `deriveRunStatus` to Rust**
   - Map `Item` enum to `RunStatusKind`
   - Extract tool command from tool calls
   - Track elapsed time for thinking duration
   - Return dynamic labels ("Running:" → "Ran:", "Thinking" → "Thought for Xs")

3. **Port `collapseToolOutput` to Rust**
   - Truncate to 10 lines / 2000 chars
   - Return overflow flag for "Show more"

### Phase 2: Terminal & Diff (Priority 2)

4. **Port `stripAnsi` from pocket-codex**
   - Char-wise ANSI parsing
   - Use before rendering terminal output

5. **Implement Knight Rider spinner**
   - Generate frame strings via JS or Rust
   - Animate via `use_effect` + `set_interval`
   - Apply colors via text-shadow or span wrapping

6. **Implement streaming colored diff**
   - Use `similar` crate for diffing
   - Render with color classes
   - Support streaming updates

### Phase 3: Scroll Behavior (Priority 3)

7. **Implement scroll anchor restoration**
   - Capture anchor before prepend (history load)
   - Restore after prepend via `ResizeObserver` + `MutationObserver`

8. **Implement "scroll to bottom" button**
   - Show when `userScrolled` is true
   - Position above prompt box
   - Click calls `forceScrollToBottom`

9. **Integrate with prompt send**
   - After sending prompt, scroll so user bubble is on top
   - Leave room for generated content

## Exact Reference Locations

### Auto-Scroll (opencode)
- **Hook:** `~/stuff/opencode/packages/ui/src/hooks/create-auto-scroll.tsx`
- **Usage examples:** Search CMM for `createAutoScroll` usage in `packages/app/src/pages/session/`

### Knight Rider Spinner (opencode)
- **Frame generator:** `~/stuff/opencode/packages/tui/src/ui/spinner.ts` (lines 272-329 `createFrames`, 336-368 `createColors`)
- **Trail colors:** lines 199-231 `deriveTrailColors`, 239-244 `deriveInactiveColor`

### Run Status (simple-codex-client)
- **Derivation:** `~/stuff/simple-codex-client/frontend/derive-run-status.ts`
- **Status bar UI:** `~/stuff/simple-codex-client/components/codex-ui/run-status-bar.tsx`
- **Tests:** `~/stuff/simple-codex-client/frontend/derive-run-status.test.ts`

### Terminal Output Collapse (opencode)
- **Utility:** `~/stuff/opencode/packages/tui/src/util/collapse-tool-output.ts`

### ANSI Strip (pocket-codex)
- **Function:** `~/stuff/pocket-codex/crates/pocket-codex-codex/src/rollout.rs` (line 843 `strip_ansi`)
- **Tests:** Search for `strip_ansi` tests in same file

### Scroll Anchor (simple-codex-client)
- **Hook:** `~/stuff/simple-codex-client/components/assistant-ui/thread-history-scroll-anchor.ts`
- **Tests:** `~/stuff/simple-codex-client/components/assistant-ui/thread-history-scroll-anchor.test.ts`

### Terminal Output Sanitization (codex-app-server-web)
- **Function:** `~/stuff/codex-app-server-web/src/lib/codex-runtime/terminal-output.ts` (line 5 `sanitizeTerminalOutput`)
- **Tests:** `~/stuff/codex-app-server-web/tests/unit/terminal-output.test.ts`

### Streaming Diff (opencode)
- **Diff resolver:** `~/stuff/opencode/packages/session-ui/src/components/session-diff.ts` (`resolveFileDiff`)
- **TUI viewer:** `~/stuff/opencode/packages/tui/src/feature-plugins/system/diff-viewer-file-tree.tsx`

## Visual Gaps Addressed

From the filtered list (user confirmed 4 gaps):

1. **Headers too small** — Port header sizes from simple-codex-client markdown renderer (h1=base, h2=sm, h3=sm, no border-bottom)
2. **Insufficient user bubble spacing** — Add `pb-3` to `UserMessageView` (separate from agent content)
3. **Visible system labels** — Filter out `ChatEntryKind::system` or `role="system"` entries
4. **Missing copy button to code blocks** — Port code header from simple-codex-client (language label + copy icon with CheckIcon/CopyIcon state)
