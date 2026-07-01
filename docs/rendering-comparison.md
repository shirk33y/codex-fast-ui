# Codex Desktop Rendering — Full Structural Comparison

Analysis date: 2026-07-01
Source: `extracted/app-asar/webview/` (beautified JS) + CDP scroll dump (rendered HTML)
Session: 2550 records, 126 user messages, 319 function_calls, 380 assistant turns

## Structure Inventory (from scroll dump)

| Element | Count | Key Class/Tag |
|---|---|---|
| User message bubbles | 126 | `data-user-message-bubble` |
| Assistant turn markers | 380 | `data-content-search-unit-key` |
| MarkdownContent containers | 388 | `_markdownContent_lzkx4_60` |
| Code blocks | 56 | `_codeBlock_lzkx4_364` |
| Tool blocks | 56 | `bg-token-dropdown-background/50` |
| Diffs | 56 | `thread-diff-virtualized` |
| Inline mentions | 165 | `inline-mention-brand-aware` |
| File references | 142 | `data-file-reference` |
| "Worked for" labels | 47 | span inside button |
| Reasoning occurrences | 75 | in content array |
| Composer surfaces | 26 | `composer-surface-chrome` |
| Turn gap separators | 476 | `--conversation-tool-assistant-gap` |
| Final assistant markers | 121 | `data-local-conversation-final-assistant` |

---

## 1. User Message Bubble

```html
<div data-user-message-bubble="true" tabindex="0"
     class="bg-token-foreground/5 max-w-[77%] min-w-0 overflow-hidden
            break-words rounded-2xl px-3 py-2 text-left
            focus-visible:ring-2 focus-visible:ring-token-focus-border
            focus-visible:outline-none">
  <div class="flex flex-col items-end gap-1">
    <div class="text-size-chat relative w-full min-w-0">
      <div class="text-size-chat whitespace-pre-wrap">
        <span>message text</span>
      </div>
    </div>
  </div>
</div>
<!-- action bar -->
<div class="flex flex-row-reverse items-center gap-1">
  <div class="mr-1 ms-1 flex items-center gap-2 ...">
    <span class="text-xs text-token-text-tertiary">2:38 AM</span>
    <div class="flex items-center gap-0.5">
      <button aria-label="Copy message">...</button>
    </div>
  </div>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Background | `--color-token-foreground` at 5% opacity | `bg-[#303030]` (solid) |
| Border radius | `rounded-2xl` (16px) | `rounded-lg` (8px) |
| Max width | `max-w-[77%]` | `max-w-[78%]` |
| Padding | `px-3 py-2` | `px-4 py-3` |
| Font size | `text-size-chat` (variable) | `text-[15px]` |
| Copy button | present, icon-xs | missing |
| Timestamp | present before actions | missing |
| Container | `flex flex-col items-end gap-2` | `flex justify-end` |
| Wrapper | `scroll-mt-4` with data-search-unit-key | plain div |

## 2. Assistant Message (Markdown)

```html
<div class="scroll-mt-4"
     data-content-search-unit-key="019f...:5:assistant">
  <div class="group flex min-w-0 flex-col">
    <div data-selected-text-overlay-target="..."
         class="_markdownContent_lzkx4_60
                [&>*:first-child]:mt-0 [&>*:last-child]:mb-0
                [&>ol:first-child]:mt-0 [&>ul:first-child]:mt-0">
      <!-- markdown rendered HTML -->
      <p class="_markdownText_lzkx4_86 _paragraph_lzkx4_82">...</p>
    </div>
    <!-- action bar -->
    <div class="mt-1.5 flex h-5 items-center justify-start gap-0.5
                opacity-0 group-focus-within:opacity-100
                group-hover:opacity-100">
      <button aria-label="Copy"><svg class="icon-xs">...</svg></button>
    </div>
  </div>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Container | `scroll-mt-4` + `group flex min-w-0 flex-col` | `article.py-3.px-4` |
| Markdown wrapper | CSS module classes | `prose prose-invert` |
| Copy button | icon-xs, hover reveal | missing |
| Phase label | shown inline before content | ✅ has phase |
| Selection overlay | `data-selected-text-overlay-target` | missing |

## 3. Code Block

```html
<div data-markdown-copy="code-block"
     class="relative w-full min-w-0 overflow-clip rounded-lg border
            contain-inline-size bg-token-text-code-block-background
            border-token-input-background dark _codeBlock_lzkx4_364"
     data-theme="dark">
  <!-- header toolbar -->
  <div data-markdown-copy="exclude"
       class="flex items-center py-1 pe-2 ps-2 font-sans text-sm
              text-token-description-foreground select-none rounded-t-lg">
    <div class="min-w-0 flex-1 truncate">rust</div>
    <div class="ml-auto flex shrink-0 items-center">
      <div class="flex items-center gap-px">
        <button aria-label="Copy code" class="...">...</button>
      </div>
    </div>
  </div>
  <!-- code content with syntax highlighting -->
  <pre class="..."><code class="hljs language-rust">
    <span class="hljs-keyword">fn</span> ...
  </code></pre>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Container | `_codeBlock_lzkx4_364` with border | `bg-[#171717] rounded` |
| Header toolbar | language label + copy button | missing |
| Language display | `flex-1 truncate` label | missing |
| Syntax highlighting | hljs classes (60+ languages) | none (plain text) |
| Copy button | icon-xs, present | missing |
| Background | `bg-token-text-code-block-background` | `bg-[#171717]` |

## 4. Tool Block (Command Execution)

```html
<div class="flex max-w-full flex-col overflow-hidden rounded-lg
            bg-token-dropdown-background/50 text-token-foreground
            [--thread-resource-card-row-padding-x:0.75rem]
            extension:border extension:border-token-border
            extension:bg-token-input-background/50
            extension:shadow-sm
            divide-y divide-token-border">
  <!-- Header row (first child) -->
  <div class="group/end-resource relative">
    <button type="button" class="...">[clickable surface]</button>
    <span class="flex min-w-0 items-center gap-2.5 ...">
      <span class="flex size-10 shrink-0 items-center justify-center
                   rounded-lg bg-token-bg-secondary text-token-text-secondary">
        <!-- icon -->
      </span>
      <span class="flex min-w-0 flex-1 flex-col">
        <span class="text-size-chat truncate ...">filename or command</span>
        <span class="text-size-chat-sm truncate ...">subtitle</span>
      </span>
      <!-- open button -->
    </span>
  </div>
</div>
```

Followed by the "Worked for" + collapse pattern:

```html
<div class="text-size-chat text-token-text-secondary">
  <button type="button" class="text-size-chat hover:bg-token-bg-subtle
          inline-flex items-center gap-1 rounded-md border
          border-transparent focus-visible:ring-2
          focus-visible:ring-token-focus-border focus-visible:outline-none"
          aria-expanded="false">
    <span><span class="text-token-foreground/60">Worked for 3m 4s</span></span>
    <svg width="20" height="20" ... class="icon-2xs text-token-foreground/40
         transition-transform duration-200 rotate-0">
      <path d="M7.52925 3.7793..."/>
    </svg>
  </button>
</div>
<!-- separator -->
<div class="text-size-chat pt-1 text-token-text-secondary">
  <div class="w-full border-t border-token-border-light"></div>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Container | `bg-token-dropdown-background/50 rounded-lg` | `#262626` on open |
| Header | clickable resource card with icon + title + subtitle | `ToolHeader` with dot |
| Expand behavior | `<button>` with `aria-expanded`, chevron icon | native `<details>` |
| Duration | "Worked for Xm Xs" below header with collapse toggle | inline in ToolHeader |
| Separator | `border-t border-token-border-light` | none |

## 5. Diff File Change

```html
<div class="thread-diff-virtualized">
  <button class="text-size-chat flex h-9 w-full cursor-interaction
          items-center gap-2 bg-token-main-surface-primary/70
          px-[var(--thread-resource-card-row-padding-x)]
          py-[var(--turn-diff-row-padding-y)]
          text-left hover:bg-token-list-hover-background/60 ...">
    <span class="sr-only">/path/to/file</span>
    <span class="flex min-w-0 flex-1 items-center">
      <span class="min-w-0 truncate text-token-description-foreground">/path/to/</span>
      <span class="max-w-full shrink-0 truncate text-token-foreground">filename</span>
    </span>
    <!-- hunk stats -->
    <span class="inline-flex items-center gap-1 ...">
      <span class="bg-token-text-code-block-background ...">+3/-1</span>
    </span>
  </button>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| File path display | truncation with dir/filename split | missing (entirely) |
| Hunk stats | `+3/-1` badge | missing |
| Expand behavior | per-file button with ChevronRight | missing |
| Container | `thread-diff-virtualized` with full width | missing |

## 6. Inline File Mention

```html
<span data-file-reference="true"
      data-prompt-link-href="/absolute/path"
      data-prompt-link-label="filename"
      role="button" tabindex="0"
      class="group/inline-mention cursor-pointer">
  <span class="break-words whitespace-normal" data-state="closed">
    <span class="px-0.5 inline-mention-brand-aware font-medium
                 text-[color:var(--inline-mention-color)]">
      <span class="relative mr-[3px] inline-block h-[1lh] w-4 align-bottom">
        <svg width="16" height="16" class="icon-xs absolute top-1/2 -translate-y-1/2">
          <!-- code icon -->
        </svg>
      </span>
      <span class="min-w-0 break-words">filename.rs</span>
    </span>
  </span>
</span>
```

| Property | Real Codex | Our app |
|---|---|---|
| Icon | 16px code icon (chevrons) | missing |
| Background | `inline-mention-brand-aware` | missing |
| Color | `--inline-mention-color` (link-like) | missing |
| Hover | underline dashed | missing |
| Click action | `data-prompt-link-href` with role=button | missing |

## 7. Composer

```html
<div class="composer-surface-chrome relative flex flex-col
            bg-token-input-background/90 backdrop-blur-lg
            electron:dark:bg-token-dropdown-background
            _multilineSurface_1u8sk_2">
  <div class="relative z-10 flex min-h-0 flex-1 flex-col">
    <div class="_attachmentsDefault_1u8sk_2"></div>
    <div class="contents">
      <div class="mb-1 flex-grow overflow-y-auto px-3">
        <div class="text-size-chat ...">
          <!-- ProseMirror editor -->
          <div spellcheck="true" translate="no"
               class="ProseMirror" data-codex-composer="true"
               style="font-size: var(--codex-chat-font-size); ...">
            <p>user text here</p>
          </div>
        </div>
      </div>
    </div>
    <!-- footer toolbar -->
    <div class="composer-external-footer ...">...</div>
  </div>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Surface | `bg-token-input-background/90 backdrop-blur-lg` | `bg-[#262626] border` |
| Editor | ProseMirror contenteditable | static `<div>` |
| Attachments area | `_attachmentsDefault_1u8sk_2` | missing |
| Footer | model selector, reasoning, context, send | missing entirely |

## 8. Turn / Gap Structure

```html
<!-- After a tool block, an invisible gap -->
<div aria-hidden="true" class="w-full"
     style="height: var(--conversation-tool-assistant-gap, 8px)"></div>

<!-- Then the next block... -->

<!-- After final assistant message -->
<div data-local-conversation-final-assistant="true">
  <div class="group flex min-w-0 flex-col">...</div>
</div>
```

| Property | Real Codex | Our app |
|---|---|---|
| Turn gap | `--conversation-tool-assistant-gap` (12px) | hardcoded spacing |
| Final marker | `data-local-conversation-final-assistant` | missing |

---

## CSS Variable Mapping (Dark Theme)

The CSS file uses VS Code theme variables as the ultimate source. For our app, we need to resolve these to fixed values for the dark theme that matches Codex.

```css
:root.dark {
  --color-token-foreground: #ececec;            /* main text */
  --color-token-description-foreground: #8b8b8b;/* secondary labels */
  --color-token-dropdown-background: #262626;    /* tool/card surface */
  --color-token-input-background: #303030;       /* composer */
  --color-token-text-code-block-background: #171717; /* code bg */
  --color-token-main-surface-primary: #212121;   /* page bg */
  --color-token-list-hover-background: rgba(255,255,255,0.05);
  --color-token-bg-fog: rgba(255,255,255,0.03);
  --color-token-bg-subtle: rgba(255,255,255,0.04);
  --color-token-border: rgba(255,255,255,0.08);
  --color-token-border-light: rgba(255,255,255,0.05);
  --color-token-text-link-foreground: #69b1ff;  /* links */
  --color-token-focus-border: #69b1ff;           /* focus ring */
  --token-button-composer: 28px;                 /* button size */
  --thread-content-max-width: 48rem;             /* conversation width */
  --conversation-block-gap: 12px;
  --conversation-tool-assistant-gap: 16px;
}
```

## Gap Summary vs Our App

| # | Component | Real Codex | Our App | Effort | Priority |
|---|---|---|---|---|---|
| 1 | User bubble bg | 5% fg opacity | solid #303030 | 5m | P1 |
| 2 | User bubble radius | rounded-2xl | rounded-lg | 1m | P1 |
| 3 | Code block header | lang + copy | missing | 2h | P1 |
| 4 | Syntax highlight | hljs classes | none | 3h | P1 |
| 5 | Tool block surface | dropdown-bg/50 + border | native details | 2h | P1 |
| 6 | Duration label | "Worked for Xm Xs" | inline in header | 30m | P1 |
| 7 | Diff rendering | per-file expandable | missing | 6h | P2 |
| 8 | Inline mentions | icon + color + hover | missing | 2h | P2 |
| 9 | Composer surface | input-bg/90 + blur | static div | 4h | P2 |
| 10 | Copy buttons | icon-xs per block | missing | 1h | P2 |
| 11 | Composer footer | model + context + send | missing | 6h | P3 |
| 12 | Turn virtualization | VirtualList | flat render | 8h | P3 |
| 13 | Scroll anchoring | use-element-in-view | none | 4h | P3 |
| 14 | Approval dialogs | permission requests | missing | 8h | P3 |

## Next Steps Recommendation

1. **Fix user bubble** (5m): change bg to `bg-white/5`, radius to `rounded-2xl`
2. **Add copy buttons** (1h): shared CopyButton component with `icon-xs` SVG
3. **Tool block structure** (2h): replace native `<details>` with proper button + collapsible content, add "Worked for" duration
4. **Code block header** (2h): language label + copy button above syntax-highlighted `<pre>`
5. **Inline mentions** (2h): regex patterns for `\`path/to/file\`` → styled clickable badges
6. **Composer** (4h): textarea with placeholder, model selector, context pie, send button
7. **Diff blocks** (6h): similar crate + expandable per-file renderer
8. **Theming** (1h): convert all hardcoded colors to tailwind `@theme` CSS variables
9. **SEO/data attributes** (30m): add `data-*` attributes matching Codex patterns
