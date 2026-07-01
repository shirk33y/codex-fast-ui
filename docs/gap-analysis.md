# Codex Fast UI — Gap Analysis vs Codex Desktop

Analysis date: 2026-07-01
Source: extracted Codex desktop app bundle (app-asar) + CDP scroll dump of real conversation

## Theme Tokens

Codex desktop uses CSS custom properties extensively. Our app hardcodes hex values.

| Token | Real Codex (dark) | Our app | Status |
|---|---|---|---|
| `--color-token-foreground` | main text color | `#ececec` | ✅ matched |
| `--color-token-text-secondary` | secondary text | `#b4b4b4` | ✅ matched |
| `--color-token-description-foreground` | description/faint | `#8b8b8b` | ✅ matched |
| `--color-token-dropdown-background` | tool block surface | `#262626` | ✅ matched |
| `--color-token-input-background` | composer surface | `#303030` | ❌ hardcoded, should be token |
| `--color-token-text-code-block-background` | code block bg | `#171717` | ✅ matched |
| `--color-token-list-hover-background` | hover state | `rgba(255,255,255,0.05)` | ❌ missing |
| `--color-token-button-tertiary-foreground` | tertiary button text | — | ❌ missing |
| `--color-token-focus-border` | focus ring | — | ❌ missing |
| `--color-token-main-surface-primary` | main bg | `#212121` | ✅ matched |
| `--color-token-bg-fog` | fog bg | — | ❌ missing |
| `--color-token-bg-subtle` | subtle bg | — | ❌ missing |
| `--color-token-text-link-foreground` | link color | — | ❌ missing |
| `--thread-content-max-width` | conversation width | — | ❌ missing |
| `--inline-mention-color` | file ref color | — | ❌ missing |
| `--turn-diff-row-padding-y` | diff padding | — | ❌ missing |
| `--thread-resource-card-row-padding-x` | card padding | — | ❌ missing |

## Structural Gaps

### 1. Developer/system messages (FIXED ✓)
- **Before**: 11 developer role messages appeared as conversation turns, showing system AGENTS.md instructions
- **Fix**: `role == "developer" || role == "system"` now skips these in `map_payload_to_item`

### 2. User message styling
| Aspect | Real Codex | Our app |
|---|---|---|
| Background | `bg-token-foreground/5` (5% opacity white) | `bg-[#303030]` |
| Border radius | `rounded-2xl` (16px) | `rounded-lg` (8px) |
| Max width | `max-w-[77%]` | `max-w-[78%]` |
| Padding | `px-3 py-2` | `px-4 py-3` |
| Alignment | right-aligned | right-aligned ✅ |

### 3. Tool blocks
| Aspect | Real Codex | Our app |
|---|---|---|
| Container | `bg-token-dropdown-background/50 rounded-lg` | `bg-[#262626]` on open |
| Header | flex with status dot + title + buttons | details/summary with dot + title |
| Duration | separate line "Worked for Xm Xs" below header | inline in header |
| Collapse behavior | animated ChevronRight → ChevronDown | SVG caret rotate |
| Action buttons | Copy, Expand, more | none |
| Code in tool output | highlighted with hljs classes | plain `<pre>` text |

### 4. Code blocks
| Aspect | Real Codex | Our app |
|---|---|---|
| Background | `bg-token-text-code-block-background` | `bg-[#171717]` |
| Border | `rounded-lg border` | `rounded` |
| Syntax highlighting | hljs class-based (60+ language bundles) | none (comrak without syntect) |
| Copy button | `icon-xs` copy icon in header | none |
| Language label | displayed in toolbar | none |

### 5. Diffs
- **Missing entirely.** Real Codex has `thread-diff-virtualized` with expandable per-file headers.
- Each diff row has: filename, status, hunks, line numbers, +/- highlighting.
- Collapse state is per-file with `[&_.turn-diff-default-subtitle]:hidden` patterns.

### 6. Composer
| Aspect | Real Codex | Our app |
|---|---|---|
| Surface | `bg-token-input-background/90 backdrop-blur-lg` | `bg-[#262626] border` |
| Textarea | multiline contenteditable/textarea | static `<div>` |
| Attachment button | + icon button | ✅ exists but non-functional |
| Model selector | dropdown with model name | missing |
| Reasoning effort | dropdown/segmented control | missing |
| Context usage | pie chart showing token usage | missing |
| Send button | arrow up icon on bg-token-foreground | send icon disabled |
| Files/drag-drop | `_multilineSurface_1u8sk_2` | missing |

### 7. Inline file references
- Currently not rendered as clickable links.
- Real Codex uses `group/inline-mention` with icon + `inline-mention-brand-aware` text.
- Shows code icon + filename as a styled badge with hover underline.

### 8. Turn spacing and virtualized layout
| Aspect | Real Codex | Our app |
|---|---|---|
| Container | `mx-auto max-w-(--thread-content-max-width) px-toolbar` | `mx-auto max-w-3xl px-4` |
| Turn separator | virtualized turn container with `scroll-mt-4` | flat `div.py-2` |
| Virtualization | `thread-virtualizer` with `data-virtualized-turn-content` | none |
| Scroll anchoring | `useElementInView` + scroll-to-bottom button | none |

### 9. Thinking/Reasoning blocks
| Aspect | Real Codex | Our app |
|---|---|---|
| Header | "Thought about Xs" with duration | "Thinking" with caret |
| Animation | `_pulse_` animation for in-progress | static |
| Content | styled with prose, same as agent message | `border-l-2` with gray border |
| Transitions | smooth expand/collapse via radix | native `<details>` |

### 10. Approval dialogs
- **Missing entirely.** Real Codex shows permission requests (file access, command execution) as inline dialogs within the thread.

## Implementation Priority

### Phase A — Quick wins (1-2 hours each)
1. ✅ Hide developer/system messages
2. Tailwind CSS variables → semantic `@theme` tokens (fixes all colors at once)
3. Match user message radius (rounded-2xl) and bg (5% opacity)
4. Add proper tool block structure (header with duration row + copy button)

### Phase B — Medium effort (2-4 hours each)
5. Composer — multiline textarea + model selector + reasoning effort + send
6. Code blocks — syntax highlighting (hook into comrak syntect adapter)
7. Inline file references — clickable mention badges
8. Turn spacing — match thread-content-max-width, proper separators

### Phase C — Hard (4-8 hours each)
9. Diff blocks — per-file expandable diff rendering
10. Virtualized thread — replace flat rendering with VirtualList
11. Scroll anchoring — scroll-to-bottom, auto-scroll on new content
12. Approval dialogs — permission requests, user input dialogs

## Implementation Notes

- **Markdown rendering**: comrak works but needs syntect for code highlighting.
  The extracted app uses highlight.js (60+ language bundles loaded async).
  For Dioxus, we could either: (a) use syntect on the Rust side, or (b) defer to
  a highlight.js web worker.

- **Diff rendering**: Codex uses a custom diff component that maps to
  `thread-diff-virtualized`. Options:
  (a) Port the diff component from extracted JS
  (b) Use `similar` crate + custom renderer in Dioxus
  (c) Use a JS diff library via web-sys interop

- **Thread virtualization**: The real Codex uses
  `react-virtuoso` / `@tanstack/react-virtual`. In Dioxus we have
  `dioxus-primitives::VirtualList`.

- **Composer**: The real composer is a complex component with plugins for
  attachments, model selection, usage display, and drag-drop. v1 should focus on
  text input + send button, then add features incrementally.
