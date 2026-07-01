# Extracted rendering notes

Source: `/var/home/shirk3y/work/codex-fast-ui/extracted`

## Conversation layout

- Message stack is dense and compact.
- The conversation feed is wrapped in `vertical-scroll-fade-mask hide-scrollbar`.
- Main feed sizing is `max-h-[min(70vh,40rem)]` in the rail view and `max-h-[30dvh]` for queued-message containers.
- Horizontal spacing is small: `px-3` is common, but inner rows often use `px-2` or less.

## Queued message blocks

- The queued-message list is a dedicated component (`queued-message-list`).
- It uses drag handles, edit/delete/actions, and pause/resume state.
- Each queued item is a compact row with:
  - left drag affordance
  - line-clamped title text
  - ghost action buttons
  - warning icon only when paused

## User-message navigation

- There is a floating user-message rail.
- It is anchored on the left side of the conversation.
- Marker rows are tiny: `h-2.5 w-9`.
- Active/current markers use stronger foreground opacity.
- The rail is portal-mounted and only shown when the target area exists.

## Markdown rendering

- Markdown is not generic browser markdown; it is custom rendering through `workbook-from-markdown`.
- Important primitives exist for:
  - fenced code blocks
  - indented code blocks
  - lists
  - headings
  - tables
  - blockquotes
- Fenced code handling is explicit and preserves:
  - language token
  - meta token
  - fence length
- Syntax highlighting is a separate pipeline via `highlight-code`.
- For more detail, inspect:
  - `workbook-from-markdown-*.js`
  - `highlight-code-*.js`
  - `queued-message-list-*.js`
  - `thread-user-message-navigation-rail-*.js`

## Implications for fast-ui

- Use compact vertical rhythm.
- Treat queued/tool blocks as first-class block types, not generic paragraphs.
- Keep the message list scrollable without visible scrollbar chrome.
- Preserve markdown semantics at the element level, then style with Tailwind tokens.
- Keep the user-message rail and queued-message rows separate from the main transcript renderer.
- When comparing screenshots, focus first on block spacing, radius, and row density before chasing typography.
